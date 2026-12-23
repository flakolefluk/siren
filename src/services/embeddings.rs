use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::Vector;
use laravel::http::client::{self, Backoff};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::Embeddings;

const DIMENSIONS: usize = 1536;
const BATCH_SIZE: usize = 64;

#[async_trait]
pub trait Embedder: Send + Sync {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vector>>;
}

pub struct LocalEmbedder;

#[async_trait]
impl Embedder for LocalEmbedder {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vector>> {
        Ok(local_embeddings(texts))
    }
}

pub struct OpenCodeGoEmbedder {
    base_url: String,
    model: String,
    api_key: String,
}

#[async_trait]
impl Embedder for OpenCodeGoEmbedder {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vector>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let mut vectors = Vec::with_capacity(texts.len());

        for batch in texts.chunks(BATCH_SIZE) {
            let mut embedded = self.embed_batch(batch).await?;
            vectors.append(&mut embedded);
        }

        Ok(vectors)
    }
}

impl OpenCodeGoEmbedder {
    fn new(section: &Embeddings, api_key: String) -> Self {
        Self {
            base_url: section.base_url.trim_end_matches('/').to_owned(),
            model: section.model.trim().to_owned(),
            api_key,
        }
    }

    async fn embed_batch(&self, texts: &[String]) -> laravel::Result<Vec<Vector>> {
        let response = client::post(format!("{}/embeddings", self.base_url))
            .token(&self.api_key)
            .accept_json()
            .json(EmbeddingRequest {
                model: &self.model,
                input: texts,
                dimensions: DIMENSIONS,
                encoding_format: "float",
            })
            .retry(3, Backoff::exponential(200.milliseconds()))
            .await?;

        let payload: EmbeddingResponse = response.json()?;

        if payload.data.len() != texts.len() {
            return Err(laravel::Error::msg(format!(
                "embedding provider returned {} vectors for {} inputs",
                payload.data.len(),
                texts.len()
            )));
        }

        let mut data = payload.data;
        data.sort_by_key(|item| item.index);

        let mut vectors = Vec::with_capacity(data.len());

        for (position, item) in data.into_iter().enumerate() {
            if item.index != position {
                return Err(laravel::Error::msg(format!(
                    "embedding provider returned index {} at position {position}",
                    item.index
                )));
            }

            if item.embedding.len() != DIMENSIONS {
                return Err(laravel::Error::msg(format!(
                    "embedding provider returned {} dimensions; expected {DIMENSIONS}",
                    item.embedding.len()
                )));
            }

            vectors.push(item.embedding.into());
        }

        Ok(vectors)
    }
}

#[derive(Serialize)]
struct EmbeddingRequest<'a> {
    model: &'a str,
    input: &'a [String],
    dimensions: usize,
    encoding_format: &'static str,
}

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    index: usize,
    embedding: Vec<f32>,
}

pub fn from_config(section: &Embeddings) -> laravel::Result<Arc<dyn Embedder>> {
    match section.provider.trim().to_ascii_lowercase().as_str() {
        "" | "local" => Ok(Arc::new(LocalEmbedder)),
        "opencode-go" => {
            let api_key = section
                .api_key
                .as_deref()
                .map(str::trim)
                .filter(|key| !key.is_empty())
                .ok_or_else(|| laravel::Error::msg("embedding provider `opencode-go` requires OPENCODE_API_KEY"))?;

            Ok(Arc::new(OpenCodeGoEmbedder::new(section, api_key.to_owned())))
        }
        other => Err(laravel::Error::msg(format!(
            "unknown embedding provider `{other}`: set EMBEDDING_PROVIDER=local or opencode-go"
        ))),
    }
}

/// A deterministic local embedder for the Phase 0 spike.
///
/// It hashes lowercased word tokens into a normalized bag-of-words vector. That is enough to
/// exercise the full pgvector/search pipeline without an external provider; swap it for a real
/// embedding model before measuring semantic relevance.
pub fn local_embedding(text: &str) -> Vector {
    let mut values = vec![0.0_f32; DIMENSIONS];

    for token in text
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
    {
        let index = fnv1a(token.to_lowercase().as_bytes()) as usize % DIMENSIONS;
        values[index] += 1.0;
    }

    let norm = values.iter().map(|value| value * value).sum::<f32>().sqrt();

    if norm > 0.0 {
        for value in &mut values {
            *value /= norm;
        }
    }

    values.into()
}

pub fn local_embeddings(texts: Vec<String>) -> Vec<Vector> {
    texts.iter().map(|text| local_embedding(text)).collect()
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;

    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }

    hash
}

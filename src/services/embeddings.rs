use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::Vector;

use crate::config::services::Embeddings;

const DIMENSIONS: usize = 1536;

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

pub fn from_config(section: &Embeddings) -> laravel::Result<Arc<dyn Embedder>> {
    match section.provider.trim().to_ascii_lowercase().as_str() {
        "" | "local" => Ok(Arc::new(LocalEmbedder)),
        other => Err(laravel::Error::msg(format!(
            "unknown embedding provider `{other}`: set EMBEDDING_PROVIDER=local or register a provider in src/app.rs"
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

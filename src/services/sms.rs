use std::sync::{Arc, Mutex};

use laravel::http::client;
use serde_json::json;

use crate::config::services::Sms;

#[derive(Clone)]
pub struct SmsSender {
    backend: Backend,
}

#[derive(Clone)]
enum Backend {
    Log,
    Telnyx { key: String, profile: String, from: String },
    Fake { sent: Arc<Mutex<Vec<(String, String)>>> },
}

impl SmsSender {
    pub fn from_config(section: &Sms) -> Self {
        if section.driver == "telnyx" {
            if let (Some(key), Some(profile), Some(from)) = (
                section.telnyx_key.clone(),
                section.telnyx_profile.clone(),
                section.from.clone(),
            ) {
                return Self {
                    backend: Backend::Telnyx { key, profile, from },
                };
            }
        }

        Self { backend: Backend::Log }
    }

    pub fn fake() -> Self {
        Self {
            backend: Backend::Fake {
                sent: Arc::new(Mutex::new(Vec::new())),
            },
        }
    }

    pub fn sent(&self) -> Vec<(String, String)> {
        match &self.backend {
            Backend::Fake { sent } => sent.lock().map(|sent| sent.clone()).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    pub async fn send(&self, to: &str, body: &str) -> laravel::Result<()> {
        match &self.backend {
            Backend::Log => {
                tracing::info!(to, body, "sms message");

                Ok(())
            }
            Backend::Telnyx { key, profile, from } => {
                client::post("https://api.telnyx.com/v2/messages")
                    .header("authorization", format!("Bearer {key}"))
                    .json(json!({
                        "from": from,
                        "to": to,
                        "text": body,
                        "messaging_profile_id": profile,
                    }))
                    .ensure_successful()
                    .await?;

                Ok(())
            }
            Backend::Fake { sent } => {
                if let Ok(mut sent) = sent.lock() {
                    sent.push((to.to_owned(), body.to_owned()));
                }

                Ok(())
            }
        }
    }
}

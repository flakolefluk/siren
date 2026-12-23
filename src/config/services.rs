use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
    #[env("SENTRY_TRACES_SAMPLE_RATE", default = 0.0)]
    pub traces_sample_rate: f32,
}

#[derive(Debug, Clone, Section)]
pub struct Embeddings {
    /// `local` (default) or `opencode-go`.
    #[env("EMBEDDING_PROVIDER", default = "local")]
    pub provider: String,
    /// OpenAI-compatible embeddings API base URL (includes the version segment).
    #[env("EMBEDDING_BASE_URL", default = "https://opencode.ai/inference/go/openai/v1")]
    pub base_url: String,
    /// Embedding model id; `text-embedding-3-small` returns the 1536 dimensions Siren stores.
    #[env("EMBEDDING_MODEL", default = "text-embedding-3-small")]
    pub model: String,
    /// API key for the configured provider (`OPENCODE_API_KEY` for `opencode-go`).
    #[env("OPENCODE_API_KEY")]
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Audit {
    /// Delete audit events older than this many days when `audit:prune` runs.
    #[env("AUDIT_RETENTION_DAYS", default = 365)]
    pub retention_days: i64,
}

#[derive(Debug, Clone, Section)]
pub struct ReverbClient {
    /// Key the browser uses to open a Reverb connection.
    #[env("REVERB_APP_KEY")]
    pub key: Option<String>,
    #[env("REVERB_HOST", default = "localhost")]
    pub host: String,
    #[env("REVERB_PORT", default = 8080)]
    pub port: u16,
    #[env("REVERB_SCHEME", default = "http")]
    pub scheme: String,
}

#[derive(Debug, Clone, Section)]
pub struct Sms {
    /// `log` (default) or `telnyx`.
    #[env("SMS_SENDER", default = "log")]
    pub driver: String,
    #[env("SMS_FROM")]
    pub from: Option<String>,
    #[env("TELNYX_KEY")]
    pub telnyx_key: Option<String>,
    #[env("TELNYX_MESSAGING_PROFILE_ID")]
    pub telnyx_profile: Option<String>,
}

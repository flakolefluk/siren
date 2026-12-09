use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Audit {
    /// Delete audit events older than this many days when `audit:prune` runs.
    #[env("AUDIT_RETENTION_DAYS", default = 365)]
    pub retention_days: i64,
}

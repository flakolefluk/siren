use laravel::config::mail::Resend;
use laravel::http::client;
use laravel::mail::{Email, SentMessage, Transport};
use serde::Deserialize;
use serde_json::{Map, Value, json};

const IDEMPOTENCY_HEADER: &str = "Idempotency-Key";

pub struct ResendTransport {
    settings: Resend,
}

impl ResendTransport {
    pub fn new(settings: Resend) -> Self {
        Self { settings }
    }
}

impl Transport for ResendTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        if self.settings.key.trim().is_empty() {
            return Err(laravel::Error::msg(
                "the Resend mailer has no API key; set `RESEND_API_KEY`",
            ));
        }

        if !email.attachments().is_empty() {
            return Err(laravel::Error::msg(
                "Siren's Resend transport does not support attachments",
            ));
        }

        let idempotency_key = email
            .headers()
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(IDEMPOTENCY_HEADER))
            .map(|(_, value)| value.as_str())
            .unwrap_or_else(|| email.id());

        let response = client::post(format!("{}/emails", self.settings.endpoint.trim_end_matches('/')))
            .token(&self.settings.key)
            .header(IDEMPOTENCY_HEADER, idempotency_key)
            .json(payload(email))
            .timeout(self.settings.timeout)
            .ensure_successful()
            .await?;

        #[derive(Deserialize)]
        struct Created {
            id: String,
        }

        let created: Created = response.json()?;

        Ok(SentMessage::new(created.id))
    }
}

fn payload(email: &Email) -> Value {
    let addresses =
        |addresses: &[laravel::mail::Address]| addresses.iter().map(ToString::to_string).collect::<Vec<_>>();

    let mut body = json!({
        "from": email.from().to_string(),
        "to": addresses(email.to()),
    });
    let fields = body.as_object_mut().expect("the payload is an object");

    for (field, list) in [("cc", email.cc()), ("bcc", email.bcc()), ("reply_to", email.reply_to())] {
        if !list.is_empty() {
            fields.insert(field.into(), addresses(list).into());
        }
    }

    if !email.subject().is_empty() {
        fields.insert("subject".into(), email.subject().into());
    }

    if let Some(html) = email.html() {
        fields.insert("html".into(), html.into());
    }

    if let Some(text) = email.text() {
        fields.insert("text".into(), text.into());
    }

    let headers: Map<String, Value> = email
        .headers()
        .iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case(IDEMPOTENCY_HEADER))
        .map(|(name, value)| (name.clone(), value.clone().into()))
        .collect();

    if !headers.is_empty() {
        fields.insert("headers".into(), headers.into());
    }

    if !email.tags().is_empty() {
        let tags: Vec<Value> = email
            .tags()
            .iter()
            .map(|(name, value)| json!({ "name": name, "value": value }))
            .collect();
        fields.insert("tags".into(), tags.into());
    }

    body
}

use std::borrow::Cow;
use std::marker::PhantomData;

use serde::Deserialize;

use crate::config::DomainError;

// ANCHOR: sanitize_cow
/// Sanitizes a webhook payload without allocating when it is already clean.
///
/// Control characters (`\r`, `\n`, `\t`) are replaced with spaces, and any
/// `<key>=<value>` segment whose key is listed in `redact_keys` is masked.
///
/// ```
/// use std::borrow::Cow;
/// use audit_core::sanitize_payload;
///
/// let keys = vec!["token".to_string()];
/// let clean = sanitize_payload("user=alice action=login", &keys);
/// assert!(matches!(clean, Cow::Borrowed(_)));
///
/// let dirty = sanitize_payload("user=alice\ttoken=secret_42", &keys);
/// assert!(matches!(dirty, Cow::Owned(_)));
/// assert_eq!(dirty, "user=alice token=[REDACTED]");
/// ```
pub fn sanitize_payload<'a>(raw: &'a str, redact_keys: &[String]) -> Cow<'a, str> {
    let has_ctrl = raw.bytes().any(|b| matches!(b, b'\n' | b'\r' | b'\t'));
    let has_secret = redact_keys.iter().any(|key| {
        let needle = format!("{key}=");
        raw.contains(&needle)
    });

    if !has_ctrl && !has_secret {
        return Cow::Borrowed(raw);
    }

    let mut out = String::with_capacity(raw.len());
    for (idx, part) in raw.split([' ', '\n', '\r', '\t']).enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        if let Some((key, _val)) = part.split_once('=')
            && redact_keys.iter().any(|k| k == key)
        {
            out.push_str(key);
            out.push_str("=[REDACTED]");
            continue;
        }
        out.push_str(part);
    }
    Cow::Owned(out)
}
// ANCHOR_END: sanitize_cow

// ANCHOR: typestate_envelope
pub struct Unverified;
pub struct Verified;
pub struct Sanitized;

#[derive(Deserialize)]
struct RawWebhook<'a> {
    id: &'a str,
    topic: &'a str,
    signature: Option<&'a str>,
    #[serde(borrow)]
    payload: Cow<'a, str>,
    #[serde(default)]
    simulate_ms: u64,
}

pub struct Envelope<'a, State> {
    id: &'a str,
    topic: &'a str,
    signature: Option<&'a str>,
    payload: Cow<'a, str>,
    simulate_ms: u64,
    _state: PhantomData<State>,
}

impl<'a> Envelope<'a, Unverified> {
    pub fn parse(line: &'a str) -> Result<Self, DomainError> {
        let raw: RawWebhook<'a> = serde_json::from_str(line)?;
        if raw.id.trim().is_empty() {
            return Err(DomainError::EmptyEventId);
        }
        Ok(Self {
            id: raw.id,
            topic: raw.topic,
            signature: raw.signature,
            payload: raw.payload,
            simulate_ms: raw.simulate_ms,
            _state: PhantomData,
        })
    }

    pub fn verify(self, required_prefix: &str) -> Result<Envelope<'a, Verified>, DomainError> {
        let valid = self
            .signature
            .and_then(|sig| sig.strip_prefix(required_prefix))
            .is_some_and(|rest| !rest.is_empty());
        if !valid {
            return Err(DomainError::SignatureRejected);
        }
        Ok(Envelope {
            id: self.id,
            topic: self.topic,
            signature: self.signature,
            payload: self.payload,
            simulate_ms: self.simulate_ms,
            _state: PhantomData,
        })
    }
}

impl<'a> Envelope<'a, Verified> {
    pub fn sanitize(self, redact_keys: &[String]) -> Envelope<'a, Sanitized> {
        let payload = match self.payload {
            Cow::Borrowed(slice) => sanitize_payload(slice, redact_keys),
            Cow::Owned(owned) => match sanitize_payload(&owned, redact_keys) {
                Cow::Borrowed(_) => Cow::Owned(owned),
                Cow::Owned(cleaned) => Cow::Owned(cleaned),
            },
        };
        Envelope {
            id: self.id,
            topic: self.topic,
            signature: self.signature,
            payload,
            simulate_ms: self.simulate_ms,
            _state: PhantomData,
        }
    }
}
// ANCHOR_END: typestate_envelope

// ANCHOR: into_owned_record
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub id: String,
    pub topic: String,
    pub payload: String,
    pub simulate_ms: u64,
    pub was_zero_copy: bool,
}

impl<'a> Envelope<'a, Sanitized> {
    pub fn into_record(self) -> AuditRecord {
        let was_zero_copy = matches!(self.payload, Cow::Borrowed(_));
        AuditRecord {
            id: self.id.to_owned(),
            topic: self.topic.to_owned(),
            payload: self.payload.into_owned(),
            simulate_ms: self.simulate_ms,
            was_zero_copy,
        }
    }
}
// ANCHOR_END: into_owned_record

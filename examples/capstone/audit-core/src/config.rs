use std::num::NonZeroUsize;

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ANCHOR: domain_error
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("endpoint must use https:// with a non-empty host: {0}")]
    InvalidEndpoint(String),

    #[error("concurrency limit must be in 1..=64, got {0}")]
    InvalidConcurrency(usize),

    #[error("webhook event id cannot be empty")]
    EmptyEventId,

    #[error("webhook signature missing or prefix mismatch")]
    SignatureRejected,

    #[error("malformed json payload: {0}")]
    MalformedJson(#[from] serde_json::Error),
}
// ANCHOR_END: domain_error

// ANCHOR: guarded_newtypes
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EndpointUrl(String);

fn has_https_host(raw: &str) -> bool {
    raw.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.chars().any(char::is_whitespace))
}

impl TryFrom<String> for EndpointUrl {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if !has_https_host(&value) {
            return Err(DomainError::InvalidEndpoint(value));
        }
        Ok(Self(value))
    }
}

impl From<EndpointUrl> for String {
    fn from(url: EndpointUrl) -> Self {
        url.0
    }
}

impl AsRef<str> for EndpointUrl {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "usize")]
pub struct ConcurrencyLimit(NonZeroUsize);

impl ConcurrencyLimit {
    pub fn get(self) -> usize {
        self.0.get()
    }
}

impl TryFrom<usize> for ConcurrencyLimit {
    type Error = DomainError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        let Some(nz) = NonZeroUsize::new(value).filter(|n| n.get() <= 64) else {
            return Err(DomainError::InvalidConcurrency(value));
        };
        Ok(Self(nz))
    }
}
// ANCHOR_END: guarded_newtypes

// ANCHOR: gateway_config
fn default_timeout_ms() -> u64 {
    120
}

#[derive(Debug, Clone, Deserialize)]
pub struct GatewayConfig {
    pub endpoint: EndpointUrl,
    pub concurrency: ConcurrencyLimit,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub redact_keys: Vec<String>,
}

impl GatewayConfig {
    pub fn from_json_str(raw: &str) -> Result<Self, DomainError> {
        Ok(serde_json::from_str(raw)?)
    }
}
// ANCHOR_END: gateway_config

// ANCHOR: config_unit_tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_https_host_format() {
        assert!(has_https_host("https://hooks.example.com/audit"));
        assert!(!has_https_host("http://hooks.example.com/audit"));
        assert!(!has_https_host("https://"));
        assert!(!has_https_host("https://hooks.example.com/a b"));
    }

    #[test]
    fn rejects_insecure_endpoint_in_json() {
        let raw = r#"{"endpoint":"http://plain.example.com","concurrency":4}"#;
        let err = GatewayConfig::from_json_str(raw).unwrap_err();
        assert!(err.to_string().contains("https://"));
    }

    #[test]
    fn rejects_zero_or_oversized_concurrency() {
        let zero = r#"{"endpoint":"https://hooks.example.com","concurrency":0}"#;
        let big = r#"{"endpoint":"https://hooks.example.com","concurrency":128}"#;
        assert!(GatewayConfig::from_json_str(zero).is_err());
        assert!(GatewayConfig::from_json_str(big).is_err());
    }
}
// ANCHOR_END: config_unit_tests

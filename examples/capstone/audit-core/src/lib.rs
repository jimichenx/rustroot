// ANCHOR: facade_exports
mod config;
mod event;

pub use config::{ConcurrencyLimit, DomainError, EndpointUrl, GatewayConfig};
pub use event::{AuditRecord, Envelope, Sanitized, Unverified, Verified, sanitize_payload};
// ANCHOR_END: facade_exports

// ANCHOR: integration_tests
use audit_core::{DomainError, Envelope};

#[test]
fn clean_webhook_stays_zero_copy_through_pipeline() {
    let line = r#"{"id":"evt_1","topic":"order.paid","signature":"sha256=abc","payload":"order=1001 status=ok"}"#;
    let keys = vec!["token".to_string()];

    let record = Envelope::parse(line)
        .expect("parse should succeed")
        .verify("sha256=")
        .expect("signature should match")
        .sanitize(&keys)
        .into_record();

    assert_eq!(record.id, "evt_1");
    assert_eq!(record.payload, "order=1001 status=ok");
    assert!(record.was_zero_copy);
}

#[test]
fn sensitive_webhook_is_redacted_and_allocated() {
    let line = r#"{"id":"evt_2","topic":"auth.login","signature":"sha256=def","payload":"user=bob token=sk_live_99"}"#;
    let keys = vec!["token".to_string()];

    let record = Envelope::parse(line)
        .unwrap()
        .verify("sha256=")
        .unwrap()
        .sanitize(&keys)
        .into_record();

    assert_eq!(record.payload, "user=bob token=[REDACTED]");
    assert!(!record.was_zero_copy);
}

#[test]
fn missing_signature_is_rejected_before_sanitize() {
    let line = r#"{"id":"evt_3","topic":"ping","payload":"ok"}"#;
    let err = Envelope::parse(line).unwrap().verify("sha256=").err().unwrap();
    assert!(matches!(err, DomainError::SignatureRejected));
}
// ANCHOR_END: integration_tests

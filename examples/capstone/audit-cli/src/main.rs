use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anyhow::{Context, Result};
use audit_core::{AuditRecord, Envelope, GatewayConfig};
use clap::Parser;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc, watch};
use tokio::task::JoinHandle;
use tracing::{Instrument, info, info_span, warn};

const DEFAULT_CONFIG_JSON: &str = r#"{
  "endpoint": "https://audit.example.com/ingest",
  "concurrency": 2,
  "timeout_ms": 40,
  "redact_keys": ["token", "secret"]
}"#;

const DEFAULT_EVENTS_NDJSON: &str = r#"{"id":"evt_01","topic":"order.paid","signature":"sha256=a1b2","payload":"order=1001 status=paid","simulate_ms":10}
{"id":"evt_02","topic":"auth.login","signature":"sha256=c3d4","payload":"user=alice token=sk_live_99 ok","simulate_ms":12}
{"id":"evt_03","topic":"sync.bulk","signature":"sha256=e5f6","payload":"batch=42 items=500","simulate_ms":90}
{"id":"evt_04","topic":"health.ping","payload":"bad_event","simulate_ms":5}"#;

// ANCHOR: cli_and_config
#[derive(Parser, Debug)]
#[command(name = "audit-cli", about = "Webhook audit & async dispatcher")]
struct Cli {
    #[arg(long)]
    config: Option<PathBuf>,

    #[arg(long)]
    input: Option<PathBuf>,

    #[arg(long, default_value = "sha256=")]
    sig_prefix: String,

    #[arg(long, default_value_t = 150)]
    shutdown_after_ms: u64,
}

fn load_config(path: Option<&PathBuf>) -> Result<GatewayConfig> {
    let raw = match path {
        Some(p) => fs::read_to_string(p)
            .with_context(|| format!("failed to read config file {}", p.display()))?,
        None => DEFAULT_CONFIG_JSON.to_owned(),
    };
    GatewayConfig::from_json_str(&raw).context("failed to parse gateway configuration")
}
// ANCHOR_END: cli_and_config

// ANCHOR: app_state_and_worker
struct AppState {
    config: GatewayConfig,
    limiter: Arc<Semaphore>,
    delivered: AtomicUsize,
    timed_out: AtomicUsize,
    zero_copy_hits: AtomicUsize,
}

async fn deliver_record(
    state: Arc<AppState>,
    record: AuditRecord,
    _permit: OwnedSemaphorePermit,
) {
    if record.was_zero_copy {
        state.zero_copy_hits.fetch_add(1, Ordering::Relaxed);
    }

    let timeout = Duration::from_millis(state.config.timeout_ms);
    let outcome = tokio::time::timeout(timeout, async {
        tokio::time::sleep(Duration::from_millis(record.simulate_ms)).await;
    })
    .await;

    match outcome {
        Ok(()) => {
            state.delivered.fetch_add(1, Ordering::Relaxed);
            info!(
                endpoint = %state.config.endpoint.as_ref(),
                zero_copy = record.was_zero_copy,
                payload = %record.payload,
                "delivered"
            );
        }
        Err(_) => {
            state.timed_out.fetch_add(1, Ordering::Relaxed);
            warn!(
                timeout_ms = state.config.timeout_ms,
                "delivery timed out and future was dropped"
            );
        }
    }
}
// ANCHOR_END: app_state_and_worker

// ANCHOR: select_and_drain
async fn run_dispatcher(
    state: Arc<AppState>,
    mut rx: mpsc::Receiver<AuditRecord>,
    mut stop_rx: watch::Receiver<bool>,
) {
    let mut inflight: Vec<JoinHandle<()>> = Vec::new();

    loop {
        tokio::select! {
            maybe_record = rx.recv() => {
                let Some(record) = maybe_record else {
                    break;
                };
                let Ok(permit) = Arc::clone(&state.limiter).acquire_owned().await else {
                    break;
                };
                let span = info_span!("deliver", id = %record.id, topic = %record.topic);
                let worker = Arc::clone(&state);
                inflight.push(tokio::spawn(
                    deliver_record(worker, record, permit).instrument(span),
                ));
            }
            changed = stop_rx.changed() => {
                if changed.is_err() || *stop_rx.borrow() {
                    info!("shutdown signal received: stop accepting new jobs");
                    break;
                }
            }
        }
    }

    for handle in inflight {
        let _ = handle.await;
    }
}
// ANCHOR_END: select_and_drain

async fn run_pipeline(cli: Cli) -> Result<()> {
    let config = load_config(cli.config.as_ref())?;
    let input = match cli.input.as_ref() {
        Some(p) => fs::read_to_string(p)
            .with_context(|| format!("failed to read input events {}", p.display()))?,
        None => DEFAULT_EVENTS_NDJSON.to_owned(),
    };

    let state = Arc::new(AppState {
        limiter: Arc::new(Semaphore::new(config.concurrency.get())),
        config,
        delivered: AtomicUsize::new(0),
        timed_out: AtomicUsize::new(0),
        zero_copy_hits: AtomicUsize::new(0),
    });

    let (tx, rx) = mpsc::channel(32);
    let (stop_tx, stop_rx) = watch::channel(false);
    let dispatcher = tokio::spawn(run_dispatcher(Arc::clone(&state), rx, stop_rx));

    let timer_tx = stop_tx.clone();
    let timer = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(cli.shutdown_after_ms)).await;
        let _ = timer_tx.send(true);
    });

    let mut rejected = 0usize;
    for (idx, line) in input.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed = Envelope::parse(line).and_then(|env| env.verify(&cli.sig_prefix));
        match parsed {
            Ok(verified) => {
                let record = verified.sanitize(&state.config.redact_keys).into_record();
                if tx.send(record).await.is_err() {
                    break;
                }
            }
            Err(err) => {
                rejected += 1;
                warn!(line = idx + 1, error = %err, "event rejected at boundary");
            }
        }
    }

    drop(tx);
    let _ = dispatcher.await;
    timer.abort();

    println!(
        "summary: delivered={}, timed_out={}, rejected={}, zero_copy={}",
        state.delivered.load(Ordering::Relaxed),
        state.timed_out.load(Ordering::Relaxed),
        rejected,
        state.zero_copy_hits.load(Ordering::Relaxed),
    );
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();

    let cli = Cli::parse();
    run_pipeline(cli).await
}

// ANCHOR: cli_unit_tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags() {
        let cli = Cli::try_parse_from([
            "audit-cli",
            "--sig-prefix",
            "hmac=",
            "--shutdown-after-ms",
            "120",
        ])
        .unwrap();
        assert_eq!(cli.sig_prefix, "hmac=");
        assert_eq!(cli.shutdown_after_ms, 120);
        assert!(cli.config.is_none());
    }
}
// ANCHOR_END: cli_unit_tests

//! Structured logging setup.

use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Environment;

/// JSON logs in production, human-readable logs in development.
/// Log level is controlled by `RUST_LOG` (default: `info,lava_up=debug`).
pub fn init(environment: Environment) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,lava_up=debug"));

    let registry = tracing_subscriber::registry().with(filter);

    // Logs go to stderr so stdout stays clean for CLI output (e.g. create-admin).
    let layer = fmt::layer().with_writer(std::io::stderr);
    match environment {
        Environment::Production => registry.with(layer.json()).init(),
        Environment::Development => registry.with(layer).init(),
    }
}

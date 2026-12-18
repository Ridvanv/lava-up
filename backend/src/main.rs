use std::sync::Arc;

use lava_up::{
    app::App,
    cli::{self, Command},
    config::Config,
    telemetry,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // One TLS crypto provider for the whole process (ring, which sqlx and
    // lettre use too); the S3 client's rustls has none of its own.
    rustls::crypto::ring::default_provider()
        .install_default()
        .map_err(|_| anyhow::anyhow!("a TLS crypto provider was already installed"))?;
    let command = Command::parse(std::env::args().skip(1))?;
    if matches!(command, Command::Openapi) {
        // Contract export for the SDK generator: no configuration, no database.
        println!("{}", lava_up::http::openapi_json());
        return Ok(());
    }
    // Fail fast on invalid configuration, before anything starts.
    let config = Arc::new(Config::from_env()?);

    telemetry::init(config.environment);
    tracing::info!(?config, "starting lava-up");

    let app = App::start(config).await?;
    let result = match command {
        Command::Serve => app.serve().await,
        Command::CreateAdmin { email, name } => cli::create_admin(&app.state, email, name).await,
        Command::Openapi => Ok(()),
    };
    app.shutdown().await;
    result
}

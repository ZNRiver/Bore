use std::path::PathBuf;

use anyhow::{ensure, Result};
use bore_cli::server::Server;
use clap::Parser;
use tracing::info;
use uuid::Uuid;

mod config;

#[derive(Parser)]
#[command(
    version,
    about = "Run a self-hosted TCP tunnel server or connect to one"
)]
struct Args {
    /// IP address or hostname of the server.
    #[arg(requires = "secret")]
    host: Option<String>,

    /// Shared authentication secret printed by the server.
    #[arg(requires = "host")]
    secret: Option<String>,

    /// Client tunnel configuration file (defaults to bore.toml).
    #[arg(short, long, requires = "host")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    tracing_subscriber::fmt::init();
    if let (Some(host), Some(secret)) = (args.host, args.secret) {
        ensure!(
            !host.trim_end_matches('.').eq_ignore_ascii_case("bore.pub"),
            "use your own Bore server"
        );
        ensure!(!secret.is_empty(), "the secret must not be empty");
        config::connect(
            &args.config.unwrap_or_else(|| "bore.toml".into()),
            host,
            secret,
        )
        .await
    } else {
        let secret = Uuid::new_v4().simple().to_string();
        let server = Server::new(1024..=u16::MAX, Some(&secret));
        info!("client secret: {secret}");
        server.listen().await
    }
}

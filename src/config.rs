use std::{
    collections::HashSet,
    fs,
    io::{ErrorKind, Write},
    path::Path,
    sync::Arc,
};

use anyhow::{bail, ensure, Context, Result};
use bore_cli::{client::Client, shared::CONTROL_PORT};
use serde::Deserialize;
use tokio::task::JoinSet;
use tracing::{info_span, warn, Instrument};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    tunnels: Vec<Tunnel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tunnel {
    description: String,
    local_port: u16,
    remote_port: u16,
}

impl Config {
    fn validate(&self) -> Result<()> {
        ensure!(!self.tunnels.is_empty(), "configure at least one tunnel");

        let mut remote_ports = HashSet::new();
        for (index, tunnel) in self.tunnels.iter().enumerate() {
            let entry = index + 1;
            ensure!(
                !tunnel.description.trim().is_empty(),
                "tunnel {entry} requires a description"
            );
            ensure!(
                tunnel.local_port != 0,
                "tunnel {entry} local port must be nonzero"
            );
            ensure!(
                tunnel.remote_port >= 1024 && tunnel.remote_port != CONTROL_PORT,
                "tunnel {entry} remote port must be between 1024 and 65535, excluding {CONTROL_PORT}"
            );
            ensure!(
                remote_ports.insert(tunnel.remote_port),
                "remote port {} is configured more than once",
                tunnel.remote_port
            );
        }
        Ok(())
    }
}

fn create_example(path: &Path) -> Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("could not create directory {}", parent.display()))?;
    }

    let mut file = fs::File::create_new(path)
        .with_context(|| format!("could not create {}", path.display()))?;
    if let Err(error) = file.write_all(include_bytes!("../bore.example.toml")) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error).with_context(|| format!("could not write {}", path.display()));
    }
    Ok(())
}

pub async fn connect(path: &Path, host: String, secret: String) -> Result<()> {
    let contents = match fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            create_example(path)?;
            println!(
                "Created {} with example tunnels. Edit the file and run Bore again.",
                path.display()
            );
            return Ok(());
        }
        result => result.with_context(|| format!("could not read {}", path.display()))?,
    };
    let config: Config =
        toml::from_str(&contents).with_context(|| format!("could not parse {}", path.display()))?;
    config
        .validate()
        .with_context(|| format!("invalid configuration in {}", path.display()))?;

    let connection = Arc::new((host, secret));
    let mut tasks = JoinSet::new();
    for tunnel in config.tunnels {
        let connection = Arc::clone(&connection);
        let span = info_span!(
            "tunnel",
            description = %tunnel.description,
            local_port = tunnel.local_port,
            remote_port = tunnel.remote_port
        );
        tasks.spawn(
            async move {
                let (host, secret) = &*connection;
                let result = async {
                    Client::new(
                        "127.0.0.1",
                        tunnel.local_port,
                        host,
                        tunnel.remote_port,
                        Some(secret),
                    )
                    .await?
                    .listen()
                    .await
                }
                .await;
                match result {
                    Ok(()) => warn!("tunnel disconnected"),
                    Err(err) => warn!(error = %format_args!("{err:#}"), "tunnel failed"),
                }
            }
            .instrument(span),
        );
    }

    while let Some(result) = tasks.join_next().await {
        if let Err(err) = result {
            warn!(%err, "tunnel task failed");
        }
    }
    bail!("no tunnels are running");
}

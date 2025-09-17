use crate::args::SubcommandProvision;
use anyhow::Result;
use config::ProvisionConfig;
use thiserror::Error;

mod config;
mod node_keys;

// pub async fn provision_keys(keys: &HashMap<String, ProvisionKeys>) {
//     todo!()
// }

#[derive(Error, Debug)]
pub enum ProvisionClusterError {
    #[error("failed to read config file")]
    Read(#[from] tokio::io::Error),

    #[error("failed to parse config")]
    Parse(#[from] toml::de::Error),
}

#[tracing::instrument()]
pub async fn provision_cluster(cmd: SubcommandProvision) -> Result<(), ProvisionClusterError> {
    let config_str = tokio::fs::read_to_string(&cmd.config).await?;
    let config = toml::from_str::<ProvisionConfig>(&config_str)?;

    tracing::info!(?config, "provisioning cluster with config");

    // TODO verify garage is v2

    if config.master {
        tracing::info!("this node is not the master, skipping provisioning");
    }

    Ok(())
}

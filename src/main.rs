use anyhow::Result;

mod args;
mod garage_api;
mod provision;

use args::{Args, Subcommand};


#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();
    let args: Args = argh::from_env();

    match args.nested {
        Subcommand::Provision(cmd) => provision::provision_cluster(cmd).await?,
    }

    Ok(())
}

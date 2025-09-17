use argh::FromArgs;
use std::path::PathBuf;

#[derive(FromArgs, PartialEq, Debug)]
/// Declarative Garage provisionining tool.
///
/// This is alpha software, USE AT YOUR OWN RISK!
///
/// You aknowledge that we are not responsible for
/// any perment or temporary data loss or downtime,
/// directly or indirectly caused by this software.
pub struct Args {
    #[argh(subcommand)]
    pub nested: Subcommand,
}

#[derive(FromArgs, PartialEq, Debug)]
#[argh(subcommand)]
pub enum Subcommand {
    Provision(SubcommandProvision),
}

#[derive(FromArgs, PartialEq, Debug)]
/// Provision a Garage cluster based on a declarative configuration file.
#[argh(subcommand, name = "provision")]
pub struct SubcommandProvision {
    /// path to toml configuration file
    #[argh(option, short = 'c')]
    pub config: PathBuf,
}

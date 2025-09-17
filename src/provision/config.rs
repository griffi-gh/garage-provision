use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf};

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionLayoutNode {
    pub tags: Vec<String>,
    pub zone: String,
    pub capacity: Option<u64>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionLayout {
    pub nodes: HashMap<String, ProvisionLayoutNode>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionBucketQuotas {
    pub max_objects: u64,
    pub max_size: u64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionWebsiteAccess {
    pub index_document: String,
    pub error_document: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionBucket {
    pub aliases: Vec<String>,
    pub quotas: Option<ProvisionBucketQuotas>,
    pub website_access: Option<ProvisionWebsiteAccess>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionPermissions {
    pub owner: bool,
    pub read: bool,
    pub write: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionKeys {
    /// Public key ID
    ///
    /// To generate, use:
    /// ```bash
    /// echo GK$(openssl rand -hex 12)
    /// ```
    pub key_id: String,

    /// Key secret
    ///
    /// To generate, use:
    /// ```bash
    /// openssl rand -hex 32
    /// ```
    pub secret: String,

    /// Map of primary bucket alias to permissions
    pub permissions: HashMap<String, ProvisionPermissions>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionNode {
    /// Path to the private ed25519 key
    pub private_key_path: PathBuf,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ProvisionConfig {
    /// Only set this on one of the nodes
    ///
    /// It will act as the provisioning node, updating the buckets, keys and layout
    pub master: bool, // TODO: store the id here instead

    /// Node keys and permissions
    pub node: ProvisionNode,

    /// List of buckets
    pub buckets: HashMap<String, ProvisionBucket>,

    /// List of access keys
    pub keys: HashMap<String, ProvisionKeys>,

    /// Layout
    pub layout: ProvisionLayout,
}

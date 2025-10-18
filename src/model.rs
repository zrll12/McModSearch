use std::collections::HashMap;
use std::panic::PanicHookInfo;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForgeModInfo {
    // #[serde(rename = "modLoader")]
    // pub mod_loader: String,

    #[serde(rename = "loaderVersion")]
    pub loader_version: String,

    pub license: String,

    #[serde(rename = "issueTrackerURL", default)]
    pub issue_tracker_url: Option<String>,

    #[serde(default)]
    pub mods: Vec<ForgeModEntry>,

    #[serde(default)]
    pub dependencies: HashMap<String, Vec<ForgeDependency>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForgeModEntry {
    #[serde(rename = "modId")]
    pub mod_id: String,

    pub version: String,

    #[serde(rename = "displayName", default)]
    pub display_name: Option<String>,

    #[serde(rename = "displayURL", default)]
    pub display_url: Option<String>,

    #[serde(rename = "logoFile", default)]
    pub logo_file: Option<String>,

    #[serde(default)]
    pub credits: Option<String>,

    #[serde(default)]
    pub authors: Option<String>,

    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForgeDependency {
    #[serde(rename = "modId")]
    pub mod_id: String,

    pub mandatory: bool,

    #[serde(rename = "versionRange")]
    pub version_range: String,

    // #[serde(default)]
    // pub ordering: Option<String>,

    pub side: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ModDetailPage {
    pub mod_id: u32,
    pub mod_name: String,
    pub tags: Vec<String>,
    pub need_server: bool,
    pub need_client: bool,
}
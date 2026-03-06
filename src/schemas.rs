use chrono::{DateTime, Utc};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct StorageLocation {
    pub id: String,
    pub name: String,
}

impl StorageLocation {
    pub const LOCATION_ID_CENTRAL_EUROPE: &str = "3eb9t1559lkv";
    pub const LOCATION_ID_WESTERN_US: &str = "95542dt0et21";
    pub const LOCATION_ID_EASTERN_US: &str = "12brteedoy0f";
}

#[derive(Deserialize, Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct ItemInformation {
    pub id: String,
    pub name: String,
    pub is_directory: bool,
    pub location_id: Option<String>,
    pub size: Option<u64>,
    pub expiry: Option<DateTime<Utc>>,
    pub views: u64,
    pub downloads: u64,
    pub sha1: Option<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize, Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct FileInformation {
    pub id: String,
    pub name: String,
    pub location_id: String,
    pub size: u64,
    pub parent_id: Option<String>,
    pub expiry: Option<DateTime<Utc>>,
    pub views: u64,
    pub downloads: u64,
    pub sha1: String,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize, Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryInformation {
    pub id: String,
    pub name: String,
    //pub location_id: Option<String>,
    pub parent_id: Option<String>,
    pub views: u64,
    pub downloads: u64,
    //pub sha1: Option<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub children: Vec<ItemInformation>,
}

#[derive(Deserialize, Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct AccountInformation {
    pub created_at: DateTime<Utc>,
    pub id: String,
    pub locations: Vec<StorageLocation>,
    pub searchable: bool,
    // TODO: template
}

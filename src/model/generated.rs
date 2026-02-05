use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use url::Url;

/// Top-level JSON-stat 2.0 structure
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)] // Dispatches based on the "class" field effectively
pub enum JsonStat {
    Dataset(Dataset),
    Dimension(DimensionObject),
    Collection(Collection),
}

// --- $defs Implementation ---

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Version {
    #[serde(rename = "2.0")]
    V2,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Updated {
    DateTime(DateTime<Utc>),
    Date(String), // Fallback for the custom YYYY-MM-DD regex
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValueVariant {
    Scalar(f64),
    String(String),
    Null,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValueData {
    Array(Vec<ValueVariant>),
    Object(HashMap<String, ValueVariant>),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StatusData {
    Text(String),
    Array(Vec<Option<String>>),
    Object(HashMap<String, String>),
}

// --- Core Structural Components ---

#[derive(Debug, Serialize, Deserialize)]
pub struct Category {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<IndexVariant>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<HashMap<String, Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<HashMap<String, Unit>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<HashMap<String, (f64, f64)>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child: Option<HashMap<String, Vec<String>>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IndexVariant {
    Array(Vec<String>),
    Object(HashMap<String, f64>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Unit {
    pub label: Option<String>,
    pub decimals: Option<i32>,
    pub position: Option<UnitPosition>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitPosition {
    Start,
    End,
}

// --- The Classes ---

#[derive(Debug, Serialize, Deserialize)]
pub struct Dataset {
    pub version: Version,
    pub r#class: String, // Value: "dataset"
    pub id: Vec<String>,
    pub size: Vec<i64>,
    pub dimension: HashMap<String, DimensionDetails>,
    pub value: ValueData,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<StatusData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<Updated>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DimensionObject {
    pub version: Version,
    pub r#class: String, // Value: "dimension"
    pub category: Category,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Collection {
    pub version: Version,
    pub r#class: String, // Value: "collection"
    pub link: CollectionLink,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<Updated>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CollectionLink {
    pub item: Vec<Dataset>, // Collection items reuse Dataset/Dimension properties
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DimensionDetails {
    pub category: Category,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<Url>,
}

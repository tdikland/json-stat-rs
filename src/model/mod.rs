use std::collections::HashMap;

use serde::{Deserialize, Serialize};

mod collection;
mod dataset;
mod dimension;
pub mod generated;

/// Top-level JSON-Stat structure that can be a Dataset, Collection, or Dimension
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "class", rename_all = "lowercase")]
pub enum JsonStatModel {
    Dataset(DatasetModel),
    Collection(CollectionModel),
    Dimension(DimensionModel),
}

/// A JSON-Stat Dataset
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct DatasetModel {
    pub version: Version,
    pub label: Option<String>,
    pub id: Vec<String>,
    pub size: Vec<u64>,
    pub role: Option<Role>,
    pub value: Value,
    pub status: Option<Status>,
    pub dimension: HashMap<String, Dimension>,
    pub updated: Option<String>,
    pub source: Option<String>,
    pub extension: Option<serde_json::Value>,
    pub href: Option<String>,
    pub note: Option<Vec<String>>,
    pub link: Option<Link>,
}

/// A JSON-Stat Collection
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct CollectionModel {
    pub version: Version,
    pub label: Option<String>,
    pub updated: Option<String>,
    pub href: Option<String>,
    pub link: Option<Link>,
    pub extension: Option<serde_json::Value>,
}

/// A JSON-Stat Dimension
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct DimensionModel {
    pub version: Version,
    pub label: Option<String>,
    pub category: Category,
    pub href: Option<String>,
    pub extension: Option<serde_json::Value>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum Version {
    #[serde(rename = "2.0")]
    V2_0,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Dataset,
    Dimension,
    Collection,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Role {
    pub time: Option<Vec<String>>,
    pub geo: Option<Vec<String>>,
    pub metric: Option<Vec<String>>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Item {
    Number(f64),
    String(String),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Dense(Vec<Option<Item>>),
    Sparse(HashMap<String, Option<Item>>),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Status {
    Dense(Vec<String>),
    Constant(String),
    Sparse(HashMap<String, String>),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Dimension {
    pub category: Category,
    pub label: Option<String>,
    pub class: Option<Class>,
    pub link: Option<Link>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub index: Option<CategoryIndex>,
    pub label: Option<HashMap<String, String>>,
    pub child: Option<HashMap<String, Vec<String>>>,
    pub coordinates: Option<HashMap<String, Vec<f64>>>,
    pub unit: Option<HashMap<String, Unit>>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CategoryIndex {
    Ordered(Vec<String>),
    PositionMap(HashMap<String, u64>),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    decimals: u64,
    label: Option<String>,
    symbol: Option<String>,
    position: Option<Position>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Start,
    End,
}

/// Link types for JSON-Stat objects
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Link {
    /// Collection items - references or embedded datasets/dimensions/collections
    Items { item: Vec<LinkItem> },
    /// Alternate representations - other formats (CSV, HTML, etc.)
    Alternate { alternate: Vec<AlternateLink> },
}

/// A link item that can reference or embed a dataset/dimension/collection
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkItem {
    pub class: Option<String>,
    pub href: Option<String>,
    pub label: Option<String>,
    /// Embedded dataset fields (when item contains full dataset)
    pub id: Option<Vec<String>>,
    pub size: Option<Vec<u64>>,
    pub dimension: Option<HashMap<String, Dimension>>,
    pub value: Option<Value>,
    pub status: Option<Status>,
    pub role: Option<Role>,
    pub note: Option<Vec<String>>,
    pub source: Option<String>,
    pub updated: Option<String>,
    pub extension: Option<serde_json::Value>,
}

/// An alternate representation link (CSV, HTML, etc.)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct AlternateLink {
    #[serde(rename = "type")]
    pub link_type: String,
    pub href: String,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn serde() {
        let json_stat = r#"{
	"version" : "2.0",
	"class" : "dataset",
	"href" : "https://json-stat.org/samples/order.json",
	"label"  : "Demo of value ordering: what does not change, first",
	"id" : ["A","B","C"],
	"size" : [3,2,4],
	"dimension" : {
		"A" : {
			"label" : "A: 3-categories dimension",
			"category" : {
				"index" : ["1", "2", "3"]
			}
		},
		"B" : {
			"label" : "B: 2-categories dimension",
			"category" : {
				"index" : ["1", "2"]
			}
		} ,
		"C" : {
			"label" : "C: 4-categories dimension",
			"category" : {
				"index" : ["1", "2", "3", "4"]
			}
		}
	},
	"value" : [    
		"A1B1C1","A1B1C2","A1B1C3","A1B1C4",
		"A1B2C1","A1B2C2","A1B2C3","A1B2C4",
		"A2B1C1","A2B1C2","A2B1C3","A1B1C4",
		"A2B2C1","A2B2C2","A2B2C3","A2B2C4",
		"A3B1C1","A3B1C2","A3B1C3","A3B1C4",
		"A3B2C1","A3B2C2","A3B2C3","A3B2C4"
	]
}"#;

        let json_stat: JsonStatModel = serde_json::from_str(json_stat).unwrap();

        match json_stat {
            JsonStatModel::Dataset(dataset) => {
                assert_eq!(dataset.version, Version::V2_0);
                assert_eq!(
                    dataset.label,
                    Some("Demo of value ordering: what does not change, first".to_string())
                );
                assert_eq!(dataset.source, None);
                assert_eq!(dataset.updated, None);
                assert_eq!(dataset.id, vec!["A", "B", "C"]);
                assert_eq!(dataset.size, vec![3, 2, 4]);
            }
            _ => panic!("Expected Dataset variant"),
        }
    }
}

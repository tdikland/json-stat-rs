use std::{
    collections::HashMap,
    fmt::{Display, Formatter},
    io::Read,
};

use chrono::{DateTime, Utc};

pub mod model;

#[derive(Debug)]
pub struct JsonStatError;

impl Display for JsonStatError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "JsonStatError")
    }
}

impl std::error::Error for JsonStatError {}

pub fn from_reader<R: Read>(reader: R) -> Result<JsonStat, JsonStatError> {
    let raw_json_stats: model::JsonStatModel = serde_json::from_reader(reader).unwrap();
    Ok(JsonStat {
        inner: raw_json_stats,
    })
}

pub struct Dataset {
    pub label: Option<String>,
    pub source: Option<String>,
    pub updated: Option<DateTime<Utc>>,
    pub dimensions: HashMap<String, Dimension>,
}

pub struct Dimension {
    id: String,
    label: Option<String>,
    role: Option<Role>,
    categories: Vec<Category>,
    size: u64,
}

#[derive(Debug, Clone, Copy)]
pub enum Role {
    Time,
    Geo,
    Metric,
}

impl Dimension {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub fn role(&self) -> Option<Role> {
        self.role.clone()
    }

    pub fn size(&self) -> usize {
        self.categories().len()
    }

    pub fn categories(&self) -> &[Category] {
        &self.categories
    }
}

/// Extract ordered category IDs from a Category
fn get_category_ids(c: &model::Category) -> Vec<String> {
    match (&c.index, &c.label) {
        (None, None) => panic!("Category must have either index or label"),
        (None, Some(label_map)) => {
            // No index, but we have labels - use the keys from the label map
            // If there's only one, that's the single category
            label_map.keys().cloned().collect()
        }
        (Some(index), _) => match index {
            model::CategoryIndex::Ordered(items) => items.clone(),
            model::CategoryIndex::PositionMap(map) => {
                // Convert position map to ordered list
                let mut items: Vec<(String, u64)> =
                    map.iter().map(|(k, v)| (k.clone(), *v)).collect();
                items.sort_by_key(|(_, pos)| *pos);
                items.into_iter().map(|(k, _)| k).collect()
            }
        },
    }
}

/// Extract Category objects from a model::Category
fn extract_categories(c: &model::Category) -> Vec<Category> {
    let ids = get_category_ids(c);

    ids.into_iter()
        .map(|id| {
            let label = c.label.as_ref().and_then(|labels| labels.get(&id).cloned());
            Category {
                index: Some(id),
                label,
                unit: None,
            }
        })
        .collect()
}

// Dimension values
pub struct Category {
    pub index: Option<String>,
    pub label: Option<String>,
    pub unit: Option<()>,
}

pub struct JsonStat {
    inner: model::JsonStatModel,
}

impl JsonStat {
    /// Returns true if this is a Dataset
    pub fn is_dataset(&self) -> bool {
        matches!(self.inner, model::JsonStatModel::Dataset(_))
    }

    /// Returns true if this is a Collection
    pub fn is_collection(&self) -> bool {
        matches!(self.inner, model::JsonStatModel::Collection(_))
    }

    /// Returns true if this is a Dimension
    pub fn is_dimension(&self) -> bool {
        matches!(self.inner, model::JsonStatModel::Dimension(_))
    }

    /// Returns the label if present
    pub fn label(&self) -> Option<&str> {
        match &self.inner {
            model::JsonStatModel::Dataset(d) => d.label.as_deref(),
            model::JsonStatModel::Collection(c) => c.label.as_deref(),
            model::JsonStatModel::Dimension(d) => d.label.as_deref(),
        }
    }

    /// Returns the version
    pub fn version(&self) -> &model::Version {
        match &self.inner {
            model::JsonStatModel::Dataset(d) => &d.version,
            model::JsonStatModel::Collection(c) => &c.version,
            model::JsonStatModel::Dimension(d) => &d.version,
        }
    }

    /// Returns a reference to the underlying model
    pub fn as_dataset(&self) -> Option<&model::DatasetModel> {
        match &self.inner {
            model::JsonStatModel::Dataset(d) => Some(d),
            _ => None,
        }
    }

    /// Returns a reference to the underlying collection model
    pub fn as_collection(&self) -> Option<&model::CollectionModel> {
        match &self.inner {
            model::JsonStatModel::Collection(c) => Some(c),
            _ => None,
        }
    }

    /// Returns a reference to the underlying dimension model
    pub fn as_dimension(&self) -> Option<&model::DimensionModel> {
        match &self.inner {
            model::JsonStatModel::Dimension(d) => Some(d),
            _ => None,
        }
    }

    pub fn into_dataset(self) -> Option<Dataset> {
        match self.inner {
            model::JsonStatModel::Dataset(dataset_model) => {
                let label = dataset_model.label.clone();
                let source = dataset_model.source.clone();
                let updated = dataset_model.updated.as_ref().and_then(|s| {
                    DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.fZ")
                        .ok()
                        .or_else(|| DateTime::parse_from_str(s, "%Y-%m-%d").ok())
                        .map(|dt| dt.into())
                });

                // Build role mapping: dimension_id -> role
                let mut role_map: HashMap<String, Role> = HashMap::new();
                if let Some(role) = &dataset_model.role {
                    if let Some(time_dims) = &role.time {
                        for dim_id in time_dims {
                            role_map.insert(dim_id.clone(), Role::Time);
                        }
                    }
                    if let Some(geo_dims) = &role.geo {
                        for dim_id in geo_dims {
                            role_map.insert(dim_id.clone(), Role::Geo);
                        }
                    }
                    if let Some(metric_dims) = &role.metric {
                        for dim_id in metric_dims {
                            role_map.insert(dim_id.clone(), Role::Metric);
                        }
                    }
                }

                let mut dimensions = HashMap::new();
                for (idx, dim_id) in dataset_model.id.iter().enumerate() {
                    let dimension_data = &dataset_model.dimension[dim_id];
                    let categories = extract_categories(&dimension_data.category);

                    let dimension = Dimension {
                        id: dim_id.clone(),
                        label: dimension_data.label.clone(),
                        role: role_map.get(dim_id).copied(),
                        categories,
                        size: dataset_model.size[idx],
                    };

                    dimensions.insert(dim_id.clone(), dimension);
                }

                Some(Dataset {
                    label,
                    source,
                    updated,
                    dimensions,
                })
            }
            _ => None,
        }
    }

    pub fn metadata(&self) -> Metadata {
        todo!()
    }

    pub fn to_json_rows(&self) -> Vec<JsonRow> {
        // Only Dataset can be converted to rows
        let dataset = match &self.inner {
            model::JsonStatModel::Dataset(d) => d,
            _ => return Vec::new(),
        };

        let mut rows = Vec::new();
        let total_rows: usize = dataset.size.iter().map(|&s| s as usize).product();

        // Pre-compute strides for each dimension
        let mut strides = vec![1; dataset.size.len()];
        for i in (0..dataset.size.len()).rev() {
            if i < dataset.size.len() - 1 {
                strides[i] = strides[i + 1] * dataset.size[i + 1] as usize;
            }
        }

        // Get ordered category IDs for each dimension
        let dimension_categories: Vec<Vec<String>> = dataset
            .id
            .iter()
            .map(|dim_id| {
                let dim = &dataset.dimension[dim_id];
                get_category_ids(&dim.category)
            })
            .collect();

        for position in 0..total_rows {
            let mut dimension_values = HashMap::new();

            // Calculate the index for each dimension
            for (dim_idx, dim_id) in dataset.id.iter().enumerate() {
                let size = dataset.size[dim_idx] as usize;
                let stride = strides[dim_idx];
                let category_index = (position / stride) % size;

                // Get the category ID at this index
                let category_id = &dimension_categories[dim_idx][category_index];
                dimension_values.insert(dim_id.clone(), category_id.clone());
            }

            // Extract value
            let value =
                match &dataset.value {
                    model::Value::Dense(values) => values
                        .get(position)
                        .and_then(|v| v.as_ref())
                        .map(|item| match item {
                            model::Item::Number(n) => n.to_string(),
                            model::Item::String(s) => s.clone(),
                        }),
                    model::Value::Sparse(values) => values
                        .get(&position.to_string())
                        .and_then(|v| v.as_ref())
                        .map(|item| match item {
                            model::Item::Number(n) => n.to_string(),
                            model::Item::String(s) => s.clone(),
                        }),
                };

            // Extract status
            let status = dataset
                .status
                .as_ref()
                .and_then(|status_data| match status_data {
                    model::Status::Dense(statuses) => statuses.get(position).cloned(),
                    model::Status::Constant(s) => Some(s.clone()),
                    model::Status::Sparse(statuses) => statuses.get(&position.to_string()).cloned(),
                });

            rows.push(JsonRow {
                dimensions: dimension_values,
                value,
                status,
            });
        }

        rows
    }
}

pub struct Metadata {
    pub version: model::Version,
}

impl Metadata {
    pub fn dimensions(&self) -> Vec<String> {
        todo!()
    }
}

pub struct JsonRow {
    pub dimensions: HashMap<String, String>,
    pub value: Option<String>,
    pub status: Option<String>,
}

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize, Serializer};

#[derive(Serialize, Deserialize)]
pub struct JStop {
    pub id: u32,
    pub passenger: bool,
    pub name: String,
    pub vehicle: String,
    pub arrival: String,
    pub departure: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_track: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct JTrain {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    pub origin: String,
    pub destination: String,
    pub category: String,
    pub stops: Vec<JStop>,
}

#[derive(Serialize, Deserialize)]
pub struct JResponse {
    #[serde(flatten, serialize_with = "ordered_map")]
    pub output: HashMap<String, JTrain>,
}

fn ordered_map<S, K: Ord + Serialize, V: Serialize>(
    value: &HashMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let ordered: BTreeMap<_, _> = value.iter().collect();
    ordered.serialize(serializer)
}

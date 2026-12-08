use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Train {
    pub id: String,
    pub category: String,
    pub comm: String,
    pub number: String,
    pub name: Option<String>,
    pub route_id: i32,
}

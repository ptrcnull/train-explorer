use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Stop {
    pub id: i32,
    pub name: String,
}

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

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DetailedTrain {
    pub id: String,
    pub date: String,
    pub category: String,
    pub comm: String,
    pub number: String,
    pub name: Option<String>,
    pub stops: Vec<DetailedTrainStop>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DetailedTrainStop {
    pub id: i32,
    pub passenger: bool,
    pub distance: i32,
    pub name: String,
    pub arrival: DetailedTrainStopTime,
    pub departure: DetailedTrainStopTime,
    pub platform: Option<String>,
    pub new_platform: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DetailedTrainStopTime {
    pub time: String,
    pub platform: Option<String>,
    pub track: Option<String>,
}

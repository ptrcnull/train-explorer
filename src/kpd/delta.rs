use serde::Serialize;

use crate::kpd::types::{EventKind, Stop};

pub fn delta_from(route: &[Stop], other: &[Stop]) -> Option<Vec<Delta>> {
    let mut deltas: Vec<Delta> = vec![];

    if route.len() != other.len() {
        return None;
    }

    for ((i, stop1), stop2) in route.iter().enumerate().zip(other.iter()) {
        if stop1.id != stop2.id {
            return None;
        }

        if stop1 != stop2 {
            deltas.append(&mut stop1.get_delta(i, stop2));
        }
    }

    Some(deltas)
}

#[derive(PartialEq, Eq, Debug, Serialize)]
pub enum Delta {
    Time {
        kind: EventKind,
        stop: usize,
        time: chrono::NaiveTime,
    },
    Platform {
        kind: EventKind,
        stop: usize,
        platform: Option<String>,
    },
    Track {
        kind: EventKind,
        stop: usize,
        track: Option<String>,
    },
}

use diesel::prelude::*;

use crate::kpd;

#[derive(Insertable, Hash, PartialEq, Eq, Clone, Copy, Debug)]
#[diesel(table_name = crate::db::schema::stop_times)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewStopTime<'a> {
    pub time: &'a str,
    pub platform: Option<&'a str>,
    pub track: Option<&'a str>,
}

impl<'a> From<&'a StopTime> for NewStopTime<'a> {
    fn from(value: &'a StopTime) -> Self {
        Self {
            time: &value.time,
            platform: value.platform.as_deref(),
            track: value.track.as_deref(),
        }
    }
}

impl<'a> From<&'a kpd::Event> for NewStopTime<'a> {
    fn from(value: &'a kpd::Event) -> Self {
        Self {
            time: &value.time,
            platform: value.platform.as_deref(),
            track: value.track.as_deref(),
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::stop_times)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct StopTime {
    pub id: i32,

    pub time: String,
    pub platform: Option<String>,
    pub track: Option<String>,
}

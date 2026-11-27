use diesel::prelude::*;

#[derive(Insertable, Queryable, Selectable, AsChangeset, Identifiable, Debug)]
#[diesel(table_name = crate::db::schema::stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(treat_none_as_default_value = false)]
pub struct Stop {
    pub id: i32,
    pub epa: i32,
    pub hafas: i32,
    pub kpd_name: String,
    pub plk_name: Option<String>,
}

#[derive(Insertable, AsChangeset, Identifiable, Debug)]
#[diesel(table_name = crate::db::schema::stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewStop {
    pub id: i32,
    pub epa: Option<i32>,
    pub hafas: Option<i32>,
    pub kpd_name: String,
}

/// this is stupid
fn cmp_ids(a: Option<i32>, b: i32) -> bool {
    if let Some(a) = a { a == b } else { b == 0 }
}

impl PartialEq<&Stop> for NewStop {
    fn eq(&self, other: &&Stop) -> bool {
        self.id == other.id
            && cmp_ids(self.epa, other.epa)
            && cmp_ids(self.hafas, other.hafas)
            && self.kpd_name == other.kpd_name
    }
}

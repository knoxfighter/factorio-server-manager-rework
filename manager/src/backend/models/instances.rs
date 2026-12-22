use diesel::{Queryable, Selectable};
use factorio_version::Version;
use crate::backend::schema::instances;

#[derive(Queryable, Selectable, Clone, Debug)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(table_name = instances)]
struct Instance {
    pub id: i32,
    pub name: String,
    pub factorio_version: Version,
}
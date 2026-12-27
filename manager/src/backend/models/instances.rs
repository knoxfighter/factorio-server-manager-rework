use crate::backend::error::BackendError;
use crate::backend::schema::instances;
use crate::backend::DbPool;
use diesel::ExpressionMethods;
use diesel::{QueryDsl, Queryable, QueryableByName, Selectable, SelectableHelper};
use diesel_async::RunQueryDsl;
use factorio_version::VersionTarget;

#[derive(Queryable, Selectable, QueryableByName, Clone, Debug)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(table_name = instances)]
pub struct Instance {
    pub name: String,
    pub factorio_version: VersionTarget,
}

impl Instance {
    pub async fn get_by_name(db: &DbPool, name: impl AsRef<str>) -> Result<Instance, BackendError> {
        let mut conn = db.get().await?;

        Ok(instances::table
            .filter(instances::name.eq(name.as_ref()))
            .select(Self::as_select())
            .first::<Self>(&mut conn)
            .await?)
    }

    pub async fn get_all(db: &DbPool) -> Result<Vec<Instance>, BackendError> {
        let mut conn = db.get().await?;

        Ok(instances::table
            .select(Self::as_select())
            .load::<Self>(&mut conn)
            .await?)
    }

    pub async fn create(
        db: &DbPool,
        name: impl AsRef<str>,
        version: VersionTarget,
    ) -> Result<Self, BackendError> {
        let mut conn = db.get().await?;

        Ok(diesel::insert_into(instances::table)
            .values((
                instances::name.eq(name.as_ref()),
                instances::factorio_version.eq(version),
            ))
            .returning(Self::as_returning())
            .get_result(&mut conn)
            .await?)
    }
}

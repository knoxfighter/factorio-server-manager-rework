use crate::backend::error::BackendError;
use crate::backend::schema::instances;
use crate::backend::DbPool;
use crate::shared::server_data::instance_id::InstanceId;
use diesel::ExpressionMethods;
use diesel::{QueryDsl, Queryable, QueryableByName, Selectable, SelectableHelper};
use diesel_async::RunQueryDsl;
use factorio_version::VersionTarget;

#[derive(Queryable, Selectable, QueryableByName, Clone, Debug)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(table_name = instances)]
pub(super) struct Instance {
    pub(super) id: InstanceId,
    pub(super) name: String,
    pub(super) factorio_version: VersionTarget,
}

impl Instance {
    pub(super) async fn get_by_id(db: &DbPool, id: InstanceId) -> Result<Instance, BackendError> {
        let mut conn = db.get().await?;

        Ok(instances::table
            .filter(instances::id.eq(id))
            .select(Self::as_select())
            .first::<Self>(&mut conn)
            .await?)
    }

    pub(super) async fn get_by_name(
        db: &DbPool,
        name: impl AsRef<str>,
    ) -> Result<Instance, BackendError> {
        let mut conn = db.get().await?;

        Ok(instances::table
            .filter(instances::name.eq(name.as_ref()))
            .select(Self::as_select())
            .first::<Self>(&mut conn)
            .await?)
    }

    pub(super) async fn get_all(db: &DbPool) -> Result<Vec<Instance>, BackendError> {
        let mut conn = db.get().await?;

        Ok(instances::table
            .select(Self::as_select())
            .load::<Self>(&mut conn)
            .await?)
    }

    pub(super) async fn create(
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

    pub(super) async fn delete(db: &DbPool, id: InstanceId) -> Result<(), BackendError> {
        let mut conn = db.get().await?;

        diesel::delete(instances::table.filter(instances::id.eq(id)))
            .execute(&mut conn)
            .await?;

        Ok(())
    }

    pub(super) async fn update_name(
        db: &DbPool,
        id: InstanceId,
        name: impl AsRef<str>,
    ) -> Result<(), BackendError> {
        let mut conn = db.get().await?;

        diesel::update(instances::table.filter(instances::id.eq(id)))
            .set(instances::name.eq(name.as_ref()))
            .execute(&mut conn)
            .await?;

        Ok(())
    }

    pub(super) async fn update_version(
        db: &DbPool,
        id: InstanceId,
        version: VersionTarget,
    ) -> Result<(), BackendError> {
        let mut conn = db.get().await?;

        diesel::update(instances::table.filter(instances::id.eq(id)))
            .set(instances::factorio_version.eq(version))
            .execute(&mut conn)
            .await?;

        Ok(())
    }
}

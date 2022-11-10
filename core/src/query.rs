use ::entity::{admin, wallet};
use sea_orm::*;

pub struct Query;

impl Query {
    pub async fn find_admin_by_username(
        db: &DbConn,
        username: String,
    ) -> Result<Option<admin::Model>, DbErr> {
        admin::Entity::find()
            .filter(admin::Column::Username.contains(&username))
            .one(db)
            .await
    }

    pub async fn find_wallet_by_id(db: &DbConn, id: i64) -> Result<Option<wallet::Model>, DbErr> {
        wallet::Entity::find_by_id(id).one(db).await
    }
}

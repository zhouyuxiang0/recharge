use ::entity::admin;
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
}

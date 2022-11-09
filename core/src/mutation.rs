use ::entity::{merchant, merchant::Entity as Merchant};
use chrono::prelude::*;
use sea_orm::*;

pub struct CreateMerchantDto {
    pub appid: String,
    pub secret: String,
}

pub struct Mutation;

impl Mutation {
    /**
     * 创建商户
     */
    pub async fn create_merchant(
        db: &DbConn,
        form_data: CreateMerchantDto,
    ) -> Result<merchant::ActiveModel, DbErr> {
        merchant::ActiveModel {
            appid: Set(form_data.appid.to_owned()),
            secret: Set(form_data.secret.to_owned()),
            create_time: Set(Local::now().naive_local()),
            ..Default::default()
        }
        .save(db)
        .await
    }
}

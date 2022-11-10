use std::{str::FromStr, vec};

use ::entity::{merchant, merchant::Entity as Merchant, transaction, wallet};
use chrono::prelude::*;
use sea_orm::{prelude::Decimal, *};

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
    ) -> Result<merchant::Model, DbErr> {
        // TODO 创建钱包
        merchant::ActiveModel {
            appid: Set(form_data.appid.to_owned()),
            secret: Set(form_data.secret.to_owned()),
            create_time: Set(Local::now().naive_local()),
            ..Default::default()
        }
        .insert(db)
        .await
    }

    pub async fn wallet_recharge(
        db: &DbConn,
        wallet_id: i64,
        amount: Decimal,
        rate: Decimal,
        discount: Decimal,
        act_amount: Decimal,
        balance: Decimal,
    ) -> Result<(), DbErr> {
        let txn = db.begin().await?;
        transaction::ActiveModel {
            wallet_id: Set(wallet_id),
            amount: Set(amount),
            rate: Set(rate),
            discount: Set(discount),
            act_amount: Set(act_amount),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        txn.execute(Statement::from_sql_and_values(
            DatabaseBackend::MySql,
            "update wallet set balance = balance + $1 where id = $2",
            vec![balance.into(), wallet_id.into()],
        ))
        .await?;
        txn.commit().await?;
        Ok(())
    }
}

use ::entity::{merchant, merchant::Entity as Merchant, transaction, wallet};
use chrono::prelude::*;
use sea_orm::{prelude::Decimal, *};
use std::{str::FromStr, vec};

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
        let txn = db.begin().await?;
        // TODO 创建钱包
        let merchant_model = merchant::ActiveModel {
            appid: Set(form_data.appid.to_owned()),
            secret: Set(form_data.secret.to_owned()),
            create_time: Set(Local::now().naive_local()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        wallet::ActiveModel {
            merchant_id: Set(merchant_model.id),
            create_time: Set(Local::now().naive_local()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        txn.commit().await?;
        Ok(merchant_model)
    }

    pub async fn wallet_recharge(
        db: &DbConn,
        wallet_id: i64,
        amount: Decimal,
        rate: Decimal,
        discount: Decimal,
        act_amount: Decimal,
    ) -> Result<(), DbErr> {
        let txn = db.begin().await?;
        let transaction_model = transaction::ActiveModel {
            wallet_id: Set(wallet_id),
            amount: Set(amount),
            rate: Set(rate),
            discount: Set(discount),
            act_amount: Set(act_amount),
            create_time: Set(Local::now().naive_local()),
            transaction_type: Set(1),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        txn.execute(Statement::from_sql_and_values(
            DatabaseBackend::MySql,
            "update wallet set balance = balance + ? where id = ?",
            vec![transaction_model.act_amount.into(), wallet_id.into()],
        ))
        .await?;
        txn.commit().await?;
        Ok(())
    }

    pub async fn edit_wallet_rate(
        db: &DbConn,
        wallet_id: i64,
        rate: Decimal,
    ) -> Result<wallet::Model, DbErr> {
        wallet::ActiveModel {
            id: Set(wallet_id),
            rate: Set(rate),
            ..Default::default()
        }
        .save(db)
        .await?
        .try_into_model()
    }
}

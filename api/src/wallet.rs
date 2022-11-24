use core::{sea_orm::prelude::Decimal, Mutation, Query};
use std::str::FromStr;

use actix_web::{post, web, Error, HttpResponse, Responder};
use entity::wallet;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    admin_data::{self},
    response_err::ResponseError,
    AppState,
};

#[derive(Debug, Serialize, Deserialize)]
struct RechargeDto {
    // #[serde(rename = "walletId")]
    pub wallet_id: i64,
    pub amount: String,
}

/**
 * 钱包充值
 */
#[post("/wallet/recharge")]
async fn recharge(
    recharge_dto: web::Json<RechargeDto>,
    _admin: admin_data::AdminData,
    data: web::Data<AppState>,
) -> Result<HttpResponse, ResponseError> {
    let db = &data.conn;
    // 查询钱包
    let wallet: Option<wallet::Model> =
        Query::find_wallet_by_id(db, recharge_dto.wallet_id.to_owned())
            .await
            .map_err(|_| ResponseError::InternalError)?;
    match wallet {
        Some(wallet) => {
            let amount = Decimal::from_str(&recharge_dto.amount.as_str()).unwrap();
            let rate = Decimal::from_str("1").unwrap() - wallet.rate;
            let discount = amount * rate;
            let act_amount = amount + discount;
            Mutation::wallet_recharge(db, wallet.id, amount, rate, discount, act_amount)
                .await
                .map_err(|_| ResponseError::InternalError)?;
            // 钱包金额变更
            Ok(HttpResponse::Ok().json(json!({
                "statusCode": 200,
                "message": "充值成功"
            })))
        }
        None => Err(ResponseError::ForbiddenWallet),
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EditRechargeRateDto {
    pub wallet_id: i64,
    pub rate: f64,
}
/**
 * 编辑钱包充值比率
 */
#[post("/wallet/edit-rate")]
pub async fn edit_recharge_rate(
    _user: admin_data::AdminData,
    edit_recharge_rate_dto: web::Json<EditRechargeRateDto>,
    data: web::Data<AppState>,
) -> impl Responder {
    let db = &data.conn;
    let wallet = Mutation::edit_wallet_rate(
        db,
        edit_recharge_rate_dto.wallet_id,
        Decimal::from_f64_retain(edit_recharge_rate_dto.rate).unwrap(),
    )
    .await
    .expect("服务器出错");
    HttpResponse::Ok().json(json!({
        "statusCode": 200,
        "data": wallet,
    }))
}

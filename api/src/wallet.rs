use core::{sea_orm::prelude::Decimal, Mutation, Query};
use std::str::FromStr;

use actix_web::{patch, post, web, Error, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    admin_data::{self},
    AppState,
};

#[derive(Debug, Serialize, Deserialize)]
struct RechargeDto {
    #[serde(rename = "walletId")]
    pub wallet_id: i64,
    pub amount: String,
}

#[post("/wallet/recharge")]
async fn recharge(
    recharge_dto: web::Json<RechargeDto>,
    _admin: admin_data::AdminData,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let db = &data.conn;
    // 查询钱包
    let wallet = Query::find_wallet_by_id(db, recharge_dto.wallet_id.to_owned())
        .await
        .unwrap()
        .expect("服务器出错");
    let amount = Decimal::from_str(&recharge_dto.amount.as_str()).unwrap();
    let rate = Decimal::from_str("1").unwrap() - wallet.rate;
    let discount = amount * rate;
    let act_amount = amount + discount;
    Mutation::wallet_recharge(
        db,
        wallet.id,
        amount,
        rate,
        discount,
        act_amount,
        wallet.balance,
    )
    .await
    .expect("服务器出错");
    // 钱包金额变更
    Ok(HttpResponse::Ok().json(json!({
        "statusCode": 200,
        "message": "充值成功"
    })))
}

#[patch("/wallet/edit-rate")]
pub async fn edit_recharge_rate(_user: admin_data::AdminData) -> impl Responder {
    HttpResponse::Ok().json("value")
}

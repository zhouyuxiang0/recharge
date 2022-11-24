use actix_web::{post, web, HttpResponse};
use serde_json::json;

use crate::{
    api::{Api, LifeChargeParams},
    AppState,
};

/**
 * 生活缴费接口
 */
#[post("/life-recharge")]
pub async fn life_recharge(
    data: web::Data<AppState>,
    // _user: admin_data::AdminData,
) -> Result<HttpResponse, Box<dyn std::error::Error>> {
    let conn = &data.conn;
    let client = &data.http_client;
    let api = Api::new();
    let res = api
        .life_recharge(client, &mut LifeChargeParams::new())
        .await?;
    Ok(HttpResponse::Ok().json(json!({
        "status_code": 200,
        "message": "",
    })))
}

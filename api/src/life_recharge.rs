use actix_web::{post, web, Error, HttpResponse, Responder};
use serde_json::json;

use crate::{
    admin_data,
    api::{Api, LifeChargeParams},
    AppState,
};

#[post("/life-recharge")]
pub async fn life_recharge(
    data: web::Data<AppState>,
    // _user: admin_data::AdminData,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let api = Api::new();
    api.lifeRecharge(LifeChargeParams::new()).await;
    Ok(HttpResponse::Ok().json(json!({
        "status_code": 200,
        "message": "",
    })))
}

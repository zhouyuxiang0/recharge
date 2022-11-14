use actix_web::{error, post, web, Error, HttpResponse, Responder};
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
    let res = api.life_recharge(LifeChargeParams::new()).await;
    match res {
        Ok(_) => Ok(HttpResponse::Ok().json(json!({
            "status_code": 200,
            "message": "",
        }))),
        Err(e) => Err(error::ErrorInternalServerError(json!({
            "statusCode": 500,
            "message": ""
        }))),
    }
}

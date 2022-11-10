use actix_web::{patch, post, Error, HttpResponse, Responder};

use crate::admin_data;

#[post("/wallet/recharge")]
async fn recharge() -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json("value"))
}

#[patch("/wallet/")]
pub async fn edit_recharge_rate(_user: admin_data::AdminData) -> impl Responder {
    HttpResponse::Ok().json("value")
}

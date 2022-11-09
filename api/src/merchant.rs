use crate::AppState;
use actix_web::{error, get, post, web, Error, HttpRequest, HttpResponse};
use core::{sea_orm::prelude::Uuid, CreateMerchantDto, Mutation};
use entity::merchant;
use serde::{Deserialize, Serialize};
use serde_json::json;

use nanoid::nanoid;

#[get("/")]
pub async fn get_merchant(
    req: HttpRequest,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let template = &data.templates;
    let mut ctx = tera::Context::new();
    let body = template
        .render("index.html.tera", &ctx)
        .map_err(|_| error::ErrorInternalServerError("Template error"))?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

#[derive(Debug, Serialize, Deserialize)]
struct CreateMerchantRespDto {
    pub statusCode: i32,
    pub data: merchant::Model,
    pub message: Option<String>,
}
#[post("/")]
pub async fn create_merchant(data: web::Data<AppState>) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let appid = nanoid!(16);
    let secret = nanoid!(16);
    let create_merchant_dto = CreateMerchantDto { appid, secret };
    let data = Mutation::create_merchant(conn, create_merchant_dto)
        .await
        .expect("服务器出错");
    Ok(HttpResponse::Ok().json(CreateMerchantRespDto {
        statusCode: 200,
        data,
        message: Option::None,
    }))
}

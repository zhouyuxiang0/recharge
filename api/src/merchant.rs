use crate::{admin_data, auth, AppState};
use actix_web::{error, get, post, web, Error, HttpRequest, HttpResponse};
use core::{CreateMerchantDto, Mutation};
use entity::merchant;
use serde::{Deserialize, Serialize};

use nanoid::nanoid;

#[derive(Debug, Serialize, Deserialize)]
struct CreateMerchantRespDto {
    #[serde(rename(serialize = "statusCode"))]
    pub status_code: i32,
    pub data: merchant::Model,
    pub message: Option<String>,
}
#[post("/")]
pub async fn create_merchant(
    data: web::Data<AppState>,
    _user: admin_data::AdminData,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let appid = nanoid!(16);
    let secret = nanoid!(16);
    let create_merchant_dto = CreateMerchantDto { appid, secret };
    let data = Mutation::create_merchant(conn, create_merchant_dto)
        .await
        .expect("服务器出错");
    Ok(HttpResponse::Ok().json(CreateMerchantRespDto {
        status_code: 200,
        data,
        message: Option::None,
    }))
}

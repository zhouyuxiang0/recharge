use crate::{admin_data, response_err::ResponseError, AppState};
use actix_web::{post, web, HttpResponse};
use core::{CreateMerchantDto, Mutation};
use serde_json::json;

use nanoid::nanoid;

/**
 * 创建商户
 */
#[post("/")]
pub async fn create_merchant(
    data: web::Data<AppState>,
    _user: admin_data::AdminData,
) -> Result<HttpResponse, ResponseError> {
    let conn = &data.conn;
    let appid = nanoid!(16);
    let secret = nanoid!(16);
    let create_merchant_dto = CreateMerchantDto { appid, secret };
    let data = Mutation::create_merchant(conn, create_merchant_dto)
        .await
        .map_err(|_| ResponseError::InternalError)?;
    Ok(HttpResponse::Ok().json(json!({
        "statusCode": 200,
        "data":data,
    })))
}

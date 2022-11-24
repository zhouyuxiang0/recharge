use core::Query;
use std::borrow::Cow;

use actix_web::{post, web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use validator::Validate;

use crate::{auth, response_err::ResponseError, AppState};

#[derive(Serialize, Deserialize, Validate)]
pub struct LoginDTO {
    #[validate(length(min = 1, max = 10, message = "username长度最小为1，最大为10"))]
    pub username: String,
    #[validate(length(min = 1, max = 10, message = "password长度最小为1，最大为10"))]
    pub password: String,
}

/**
 * 登录
 */
#[post("/admin/login")]
pub async fn login(
    body: web::Json<LoginDTO>,
    data: web::Data<AppState>,
) -> Result<HttpResponse, ResponseError> {
    let validate_result = body.validate();
    if validate_result.is_err() {
        let a = validate_result
            .unwrap_err()
            .field_errors()
            .iter()
            .map(|(_, v)| v[0].message.clone().unwrap() + ";")
            .collect::<Vec<Cow<str>>>()
            .join("");
        return Err(ResponseError::ParamsValidateError(Box::leak(
            a.into_boxed_str(),
        )));
    }
    let conn = &data.conn;
    let admin = Query::find_admin_by_username(conn, body.username.to_owned())
        .await
        .map_err(|_| ResponseError::InternalError)?;
    let value = match admin {
        Some(ad) => {
            if ad.password != body.password {
                json!({
                    "statusCode": 500,
                    "message": "密码错误"
                })
            } else {
                let token = auth::create_jwt(&1, body.username.to_owned());
                json!({
                    "statusCode": 200,
                    "data": {
                        "token": token
                    }
                })
            }
        }
        None => json!({
            "statusCode": 500,
            "message": "找不到用户"
        }),
    };
    Ok(HttpResponse::Ok().json(value))
}

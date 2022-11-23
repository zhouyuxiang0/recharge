use core::Query;

use actix_web::{post, web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{auth, response_err::ResponseError, AppState};

#[derive(Serialize, Deserialize)]
pub struct LoginDTO {
    pub username: String,
    pub password: String,
}

#[post("/admin/login")]
pub async fn login(
    body: web::Json<LoginDTO>,
    data: web::Data<AppState>,
) -> Result<HttpResponse, ResponseError> {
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

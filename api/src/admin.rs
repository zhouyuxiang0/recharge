use core::Query;

use actix_web::{patch, post, web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{admin_data, auth, AppState};

#[derive(Serialize, Deserialize)]
pub struct LoginDTO {
    pub username: String,
    pub password: String,
}

#[post("/admin/login")]
pub async fn login(body: web::Json<LoginDTO>, data: web::Data<AppState>) -> impl Responder {
    let conn = &data.conn;
    let admin = Query::find_admin_by_username(conn, body.username.to_owned())
        .await
        .expect("服务器出错");
    match admin {
        Some(ad) => {
            let value = if ad.password != body.password {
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
            };
            HttpResponse::Ok().json(value)
        }
        None => {
            let value = json!({
                "statusCode": 500,
                "message": "找不到用户"
            });
            HttpResponse::Ok().json(value)
        }
    }
}

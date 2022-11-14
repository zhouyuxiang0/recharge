use crate::auth;
use actix_web::{dev::Payload, error, Error, FromRequest, HttpRequest};
use serde_json::json;
use std::future::{ready, Ready};

#[derive(Debug)]
pub struct AdminData {
    pub id: i32,
}

impl FromRequest for AdminData {
    type Error = Error;

    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready({
            let auth = req.headers().get("Authorization");
            if let Some(val) = auth {
                let token = val
                    .to_str()
                    .unwrap()
                    .split("Bearer ")
                    .collect::<Vec<&str>>()
                    .pop()
                    .unwrap();
                let result = auth::validate_token(token);
                match result {
                    Ok(data) => Ok(AdminData { id: data.claims.id }),
                    Err(_) => Err(error::ErrorBadRequest(json!({
                        "statusCode": 401,
                        "message": "invalid Authorization"
                    }))),
                }
            } else {
                Err(error::ErrorUnauthorized(json!({
                    "statusCode": 401,
                    "message": "Authorization is not found"
                })))
            }
        })
    }
}

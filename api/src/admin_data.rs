use crate::{auth, response_err::ResponseError};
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
                let res =
                    auth::validate_token(token).map_err(|_| ResponseError::InvalidAuthorization);
                match res {
                    Err(e) => Err(error::ErrorUnauthorized(json!({
                        "statusCode": ResponseError::status_code(&e),
                        "message": e.to_string()
                    }))),
                    Ok(data) => Ok(AdminData { id: data.claims.id }),
                }
            } else {
                Err(error::ErrorBadRequest(json!({
                    "statusCode": ResponseError::status_code(&ResponseError::AuthorizationNotFound),
                    "message": ResponseError::AuthorizationNotFound.to_string()
                })))
            }
        })
    }
}

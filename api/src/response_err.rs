use actix_http::StatusCode;
use actix_web::{error, http::header::ContentType, HttpResponse};
use derive_more::{Display, Error};
use serde_json::json;

#[derive(Debug, Display)]
pub enum ResponseError {
    #[display(fmt = "服务器出错")]
    InternalError,
    #[display(fmt = "找不到用户信息")]
    AuthorizationNotFound,
    #[display(fmt = "非法用户")]
    InvalidAuthorization,
    #[display(fmt = "找不到钱包")]
    ForbiddenWallet,
    #[display(fmt = "{_0}")]
    ParamsValidateError(&'static str),
}
impl ResponseError {
    fn match_status_code(&self) -> i64 {
        ResponseError::status_code(self)
    }

    pub fn status_code(err: &ResponseError) -> i64 {
        match err {
            ResponseError::InternalError => 500,
            ResponseError::AuthorizationNotFound => 401,
            ResponseError::InvalidAuthorization => 401,
            ResponseError::ForbiddenWallet => 600,
            ResponseError::ParamsValidateError(_) => 900,
        }
    }
}

impl error::ResponseError for ResponseError {
    fn status_code(&self) -> actix_http::StatusCode {
        match *self {
            _ => StatusCode::OK,
        }
    }

    fn error_response(&self) -> actix_web::HttpResponse<actix_http::body::BoxBody> {
        HttpResponse::build(self.status_code())
            .insert_header(ContentType::json())
            .body(
                json!({
                    "statusCode": self.match_status_code(),
                    "message": self.to_string()
                })
                .to_string(),
            )
    }
}

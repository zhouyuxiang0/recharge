use actix_web::error;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct CommonRespDto {
    #[serde(rename(serialize = "statusCode"))]
    pub status_code: i32,
    pub message: String,
}

impl CommonRespDto {
    fn new(status_code: i32, message: String) -> Self {
        CommonRespDto {
            status_code,
            message,
        }
    }
}

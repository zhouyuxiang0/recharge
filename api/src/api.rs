use chrono::Local;
use crypto::digest::Digest;
use crypto::md5::Md5;
use derive_more::Display;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use tracing::log::{log, Level};

pub struct Api {
    secret: &'static str,
    host: &'static str,
}
#[derive(Debug, Display, Serialize, Deserialize)]
pub enum LifeType {
    #[display(fmt = "electric")]
    Electric,
    #[display(fmt = "gas")]
    Gas,
    #[display(fmt = "water")]
    Water,
}

#[derive(Debug, Display, Serialize, Deserialize)]
pub enum ElectricType {
    #[display(fmt = "gw")]
    Gw,
    #[display(fmt = "electric")]
    Nw,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LifeChargeParams {
    appid: &'static str,
    sign: String,
    time: String,
    out_order_number: String,
    account: String,
    life_type: LifeType,
    r#type: Option<ElectricType>,
    money: i64,
    province: String,
    city: String,
    company: Option<String>,
    id_card: Option<String>,
}

impl LifeChargeParams {
    pub fn new() -> Self {
        LifeChargeParams {
            out_order_number: "".into(),
            account: "".into(),
            life_type: LifeType::Electric,
            r#type: Some(ElectricType::Gw),
            money: 10,
            province: "".into(),
            city: "".into(),
            company: Some("".into()),
            id_card: Some("".into()),
            appid: Api::APP_ID,
            sign: "".into(),
            time: Local::now().timestamp().to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct LifeRechargeResp {
    #[serde(rename = "statusCode")]
    pub code: i64,
    // pub data: LifeRechargeRespData,
}
#[derive(Serialize, Deserialize, Debug)]
pub struct LifeRechargeRespData {
    pub order_number: String,
    pub out_order_number: String,
    pub pay_price: String,
}

impl Api {
    const SECRET: &str = "secret";
    const APP_ID: &str = "appid";
    const HOST: &str = "http://baidu.com";
    pub fn new() -> Self {
        Api {
            secret: Api::SECRET,
            host: Api::HOST,
        }
    }

    pub async fn life_recharge(
        &self,
        client: &Client,
        params: &mut LifeChargeParams,
    ) -> Result<LifeRechargeResp, Box<dyn std::error::Error>> {
        // let a = LifeChargeParams {};
        let url = self.host.to_string() + "/rec/v1/life/rec";
        let life_type = params.life_type.to_string();
        let money = params.money.to_string();
        let mut map = HashMap::new();
        map.insert("appid", params.appid.into());
        map.insert("time", params.time.to_owned());
        map.insert("out_order_number", params.out_order_number.to_owned());
        map.insert("account", params.account.to_owned());
        map.insert("life_type", life_type);
        map.insert("money", money);
        map.insert("province", params.province.to_owned());
        map.insert("city", params.city.to_owned());
        let sign = self.generate_sign(&self.generate_sign_str(map).as_str());
        params.sign = sign.to_owned();
        let resp: LifeRechargeResp = client
            // .post(url)
            .post("http://activ.test.epaynfc.com/psbc-tangshan?token=18395433055")
            .json(params)
            .send()
            .await?
            .json::<LifeRechargeResp>()
            .await?;
        log!(Level::Info, "request: {:?}  response: {:?}", params, resp);
        if resp.code != 1 {
            Err(json!({
                "statusCode": 500,
                "message": "充值失败"
            })
            .to_string()
            .into())
        } else {
            Ok(resp)
        }
    }

    fn generate_sign(&self, sign_str: &str) -> String {
        let mut hasher = Md5::new();
        hasher.input_str(sign_str);
        hasher.result_str().to_uppercase()
    }

    fn generate_sign_str(&self, map: HashMap<&str, String>) -> String {
        let mut sign_str = String::from("");
        let mut keys: Vec<&str> = vec![];
        for (key, _val) in map.iter() {
            keys.push(key)
        }
        keys.sort();
        for ele in keys {
            sign_str = sign_str + ele + "=" + map.get(ele).unwrap() + "&";
        }
        sign_str + "secret=" + self.secret
    }
}

use chrono::Local;
use crypto::digest::Digest;
use crypto::md5::Md5;
use derive_more::Display;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct Api {
    pub appid: &'static str,
    pub secret: &'static str,
    pub sign: String,
    pub time: i64,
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
            out_order_number: "".to_string(),
            account: "".to_string(),
            life_type: LifeType::Electric,
            r#type: Some(ElectricType::Gw),
            money: 10,
            province: "".to_string(),
            city: "".to_string(),
            company: Some("".to_string()),
            id_card: Some("".to_string()),
        }
    }
}

impl Api {
    pub fn new() -> Self {
        Api {
            appid: "",
            secret: "",
            sign: "".to_string(),
            time: Local::now().timestamp(),
            host: "",
        }
    }

    pub fn lifeRecharge(&self, params: LifeChargeParams) {
        // let a = LifeChargeParams {};
        let url = self.host.to_string() + "/rec/v1/life/rec";
        let mut map = HashMap::new();
        let life_type = params.life_type.to_string();
        let money = params.money.to_string();
        map.insert("appid", self.appid);
        let time = format!("{}", self.time);
        map.insert("time", time.as_str());
        map.insert("out_order_number", &params.out_order_number.as_str());
        map.insert("account", &params.account.as_str());
        map.insert("life_type", &life_type.as_str());
        map.insert("money", &money.as_str());
        map.insert("province", &params.province.as_str());
        map.insert("city", &params.city.as_str());
        let mut sign_str = String::from("");
        let mut keys: Vec<&str> = vec![];
        for (key, _val) in map.iter() {
            keys.push(key)
        }
        keys.sort();
        for ele in keys {
            sign_str = sign_str + ele + "=" + map.get(ele).unwrap() + "&";
        }
        // for (key, val) in keys.iter() {
        //     sign_str = sign_str + key + "=" + val + "&";
        // }
        sign_str = sign_str + "secret=" + self.secret;
        let mut hasher = Md5::new();
        hasher.input_str(&sign_str.as_str());
        let sign = hasher.result_str().to_uppercase();
        // assert_eq!(result[..], hex!("5eb63bbbe01eeed093cb22bb8f5acdc3"));
        // let client = reqwest::Client::new();
        // let res = client
        //     .post("http://httpbin.org/post")
        //     .json(&map)
        //     .send()
        //     .await?;
        ()
    }
}

pub fn test() {
    // Api::new().lifeRecharge()
}

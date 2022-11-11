use std::collections::HashMap;

use derive_more::Display;

pub struct Api {
    pub appid: &'static str,
    pub sign: String,
    pub time: i64,
    host: &'static str,
}
#[derive(Debug, Display)]
pub enum LifeType {
    #[display(fmt = "electric")]
    Electric,
    #[display(fmt = "gas")]
    Gas,
    #[display(fmt = "water")]
    Water,
}

#[derive(Debug, Display)]
pub enum ElectricType {
    #[display(fmt = "gw")]
    Gw,
    #[display(fmt = "electric")]
    Nw,
}

impl Api {
    pub fn new() -> Self {
        Api {
            appid: "",
            sign: "".to_string(),
            time: 1,
            host: "",
        }
    }

    pub fn lifeRecharge(
        &self,
        out_order_number: String,
        account: String,
        life_type: LifeType,
        r#type: Option<ElectricType>,
        money: i64,
        province: String,
        city: String,
        company: Option<String>,
        id_card: Option<String>,
    ) {
        let url = self.host.to_string() + "/rec/v1/life/rec";
        let mut map = HashMap::new();
        map.insert("lang", "rust");
        map.insert("body", "json");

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

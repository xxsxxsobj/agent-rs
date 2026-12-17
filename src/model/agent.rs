use reqwest::{
    Client,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue},
};
use serde::{Deserialize, Serialize};
use std::env;

use super::role::Messags;

#[derive(Debug)]
pub struct Agent {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub messages: Vec<Messags>,
}

#[derive(Serialize)]
pub struct RequestData<'a> {
    model: &'a str,
    input: &'a Vec<Messags>,
    stream: bool
}

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct Response {
//     pub id: String,
//     pub object: String,
//     pub created: u64,
//     pub model: String,
//     pub choices: Vec<Choice>,
//     pub usage: Usage,
//     pub system_fingerprint: Option<String>,
// }

impl Agent {
    pub fn init(api_key: Option<String>, base_url: Option<String>, model: Option<String>) -> Self {
        let api_key = api_key
            .or_else(|| env::var("API_KEY").ok())
            .expect("api_key 不存在");

        let base_url = base_url
            .or_else(|| env::var("BASE_URL").ok())
            .unwrap_or_else(|| "https://api.deepseek.com".to_string());

        let model = model
            .or_else(|| env::var("DEFAULT_MODEL").ok())
            .unwrap_or_else(|| "deepseek-flash".to_string());

        Self {
            api_key,
            base_url,
            model,
            messages: vec![],
        }
    }

    pub async fn invoke(&self) {
        let client = Client::new();

        let url = format!("{}/responses", &self.base_url);
        let headers = self.stowage_headers();
        let body = self.stowage_body(None);
        let res = client
            .post(url)
            .headers(headers)
            .body(body)
            .send()
            .await
            .unwrap();

        println!("{}-----", res.text().await.unwrap());
    }

    pub async fn stream(&self) {
        let client = Client::new();

        let url = format!("{}/responses", &self.base_url);
        let headers = self.stowage_headers();
        let body = self.stowage_body(Some(true));
        let res = client
            .post(url)
            .headers(headers)
            .body(body)
            .send()
            .await
            .unwrap();

        println!("{}-----", res.text().await.unwrap());
    }

    pub fn message_append(&mut self, message: Messags) {
        self.messages.push(message);
    }

    fn stowage_body(&self, stream: Option<bool>) -> String {
        let data = RequestData {
            model: &self.model,
            input: &self.messages,
            stream: stream.unwrap_or(false)
        };
        return serde_json::json!(&data).to_string();
    }

    fn stowage_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_str("application/json").unwrap(),
        );
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", &self.api_key)).unwrap(),
        );
        return headers;
    }
}

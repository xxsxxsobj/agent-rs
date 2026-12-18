use reqwest::{
    Client, Error, Response,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, env};

use crate::model::response::AgentResponse;

use super::role::Message;

#[derive(Debug)]
struct AiCompleteHistoryMessage {
    text: String,
    message: AgentResponse,
}

#[derive(Debug)]
pub struct Agent {
    pub retry_num: i8, //失败重试次数
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub messages: Vec<Message>,
    ai_complete_response: Vec<AiCompleteHistoryMessage>, //用于ai返回完整记录缓存
    pub curr_retry_ind: i8,                              //当前错误重试次数
}

#[derive(Serialize)]
pub struct RequestData<'a> {
    model: &'a str,
    input: &'a Vec<Message>,
    stream: bool,
}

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
            retry_num: 5,
            api_key,
            base_url,
            model,
            messages: vec![],
            ai_complete_response: vec![],
            curr_retry_ind: 0,
        }
    }

    pub async fn invoke(&mut self) {
        let client = Client::new();

        let url = format!("{}/responses", &self.base_url);
        let headers = self.stowage_headers();
        let body = self.stowage_body(None);
        let response = client.post(url).headers(headers).body(body).send().await;

        match response {
            Ok(res) => self.handle_response(res).await,
            Err(err) => self.handle_error(err),
        }
    }

    pub async fn handle_response(&mut self, resp: Response) {
        if let Err(err) = resp.error_for_status_ref() {
            let body = resp.text().await; // 不消费原响应，可以读取
            eprintln!("HTTP 错误 {}，响应体: {:?}", err.status().unwrap(), body);
            // 可以把 body 附加到错误中返回，或记录日志
            print!("{}", err);
            return;
        }
        let res_text = resp.text().await.unwrap();
        let agent_res: AgentResponse = serde_json::from_str(&res_text).unwrap();
        self.ai_complete_response.push(AiCompleteHistoryMessage { message: agent_res.clone(), text: res_text.clone()});
        match agent_res.to_ai_message() {
            Some(message) => self.message_append(message),
            None => {
                println!("未找到任何消息， 消息id为{}", agent_res.id.clone());
            }
        }
    }

    pub fn handle_error(&mut self, err: Error) {
        if err.is_timeout() {
            if self.curr_retry_ind >= self.retry_num {
                self.curr_retry_ind = 0;
                return;
            }
            self.curr_retry_ind += 1;
            self.invoke();
        } else {
            // 其他传输错误
        }
    }

    pub fn message_append(&mut self, message: Message) {
        self.messages.push(message);
    }

    fn stowage_body(&self, stream: Option<bool>) -> String {
        let data = RequestData {
            model: &self.model,
            input: &self.messages,
            stream: stream.unwrap_or(false),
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

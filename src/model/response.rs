use serde::{Deserialize, Serialize};

use super::role::{AssistantMessage, Message};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ResponseStatus {
    InProgress,
    Completed, //完成
    Incomplete,
    Failed,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResErrorEnum {
    code: String,
    message: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RtnTypeEnum {
    Message,        //消息
    Reasoning,      //推理
    FunctionCall,   //模型发起的函数工具调用
    CustomToolCall, //自定义工具调用
    WebSearchCall,  //内置网页搜索工具的调用
    ToolSearchCall, //工具搜索
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ContentTypeEnum {
    OutputText,    //输出结果
    ReasoningText, //推理结果
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentType {
    r#type: ContentTypeEnum,
    text: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputType {
    id: String,
    r#type: RtnTypeEnum,
    status: ResponseStatus,
    role: Option<String>,
    content: Vec<ContentType>,
    call_id: Option<String>, //用于 function_call / custom_tool_call / tool_search_call item。将工具结果回传给 API 时使用的标识符。
    name: Option<String>,
    arguments: Option<String>, //用于 function_call item 时为模型生成的调用函数的入参，格式为 JSON。请注意，模型并不总是生成有效的 JSON，且可能会虚构出您的函数模式中未定义的参数。在调用函数之前，请在您的代码中验证这些入参是否有效
}

//输入 token 的细分信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputTokensDetails {
    pub cached_tokens: i64, //命中上下文缓存的输入 token 数
}
//输出 token 的细分信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputTokensDetails {
    pub reasoning_tokens: i64, //模型生成的思维链 token 数
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    input_tokens: i64, //输入token数
    input_tokens_details: InputTokensDetails,
    output_tokens: i64, //输出token数
    output_tokens_details: OutputTokensDetails,
    total_tokens: i64, //该请求token总数
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub id: String,
    pub object: String,
    pub created_at: i64, //创建时间的时间戳，以秒为单位
    pub status: ResponseStatus,
    pub model: String,
    pub error: Option<ResErrorEnum>,
    pub output: Vec<OutputType>,
    pub usage: Usage, //token统计
}

impl AgentResponse {
    pub fn to_ai_message(&self) -> Option<Message> {
        let message = self
            .output
            .iter()
            .find(|el| el.r#type == RtnTypeEnum::Message);
        match message {
            Some(msg) => {
                let msg_content = &msg
                    .content
                    .iter()
                    .find(|el| el.r#type == ContentTypeEnum::OutputText);
                
                match msg_content {
                    Some(content) => Some(Message::Assistant(AssistantMessage::new(
                        &content.text,
                        Some(self.id.to_string()),
                    ))),
                    None => None,
                }
            }
            None => None,
        }
    }
}

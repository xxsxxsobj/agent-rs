use serde::Serialize;

use super::response::{AgentResponse, Usage};

#[derive(Debug)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Serialize, Clone)]
pub struct SystemMessage {
    pub role: String,
    pub content: String,
}
#[derive(Debug, Serialize, Clone)]
pub struct UserMessage {
    pub role: String,
    pub content: String,
}
#[derive(Debug, Serialize, Clone)]
pub struct AssistantMessage {
    id: Option<String>,
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct ToolMessage {
    pub role: String,
    pub content: String,
    pub tool_call_id: String,
}
#[derive(Debug, Serialize, Clone)]
#[serde(untagged)]
pub enum Message {
    System(SystemMessage),
    User(UserMessage),
    Assistant(AssistantMessage),
    Tool(ToolMessage),
}

impl SystemMessage {
    pub fn new(content: &str) -> Self {
        Self {
            role: "system".to_string(),
            content: content.to_string(),
        }
    }
}
impl UserMessage {
    pub fn new(content: &str) -> Self {
        Self {
            role: "user".to_string(),
            content: content.to_string(),
        }
    }
}
impl AssistantMessage {
    pub fn new(content: &str, id: Option<String>) -> Self {
        Self {
            id,
            role: "assistant".to_string(),
            content: content.to_string(),
        }
    }
}
impl ToolMessage {
    pub fn new(content: &str, id: String) -> Self {
        Self {
            tool_call_id: id,
            role: "tool".to_string(),
            content: content.to_string(),
        }
    }
}


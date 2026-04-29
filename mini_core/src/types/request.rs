use serde::Serialize;

use crate::types::message::Message;

#[derive(Debug, Clone, Serialize)]
pub struct CompleteRequest {
    pub model: String,
    pub max_tokens: usize,
    pub messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<serde_json::Value>,
}

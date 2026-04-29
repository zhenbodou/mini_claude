use futures::stream::BoxStream;
use mini_core::types::{
    request::CompleteRequest,
    response::{MessageResponse, StreamEvent},
};
use reqwest::Client;

use crate::LlmProvider;

#[derive(Debug, Clone)]
pub struct AnthropicProvider {
    pub api_key: String,
    pub base_url: String,
    pub client: Client,
}

#[async_trait::async_trait]
impl LlmProvider for AnthropicProvider {
    async fn complete(&self, request: CompleteRequest) -> anyhow::Result<MessageResponse> {
        todo!()
    }

    async fn stream(
        &self,
        request: CompleteRequest,
    ) -> anyhow::Result<BoxStream<'static, anyhow::Result<StreamEvent>>> {
        todo!()
    }
}

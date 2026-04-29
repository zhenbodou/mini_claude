use futures::stream::BoxStream;
use mini_core::types::{
    request::CompleteRequest,
    response::{MessageResponse, StreamEvent},
};

pub mod anthropic;
pub mod openai;

#[async_trait::async_trait]
pub trait LlmProvider: Send + Sync {
    async fn complete(&self, req: CompleteRequest) -> anyhow::Result<MessageResponse>;
    async fn stream(
        &self,
        req: CompleteRequest,
    ) -> anyhow::Result<BoxStream<'static, anyhow::Result<StreamEvent>>>;
}

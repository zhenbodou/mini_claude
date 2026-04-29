use thiserror::Error;

#[derive(Debug, Error)]
pub enum AgentError {
    #[error("LLM API error:{0}")]
    Api(String),
    #[error("Tool:`{name}` failed:{source}")]
    Tool {
        name: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Permission denied:{0}")]
    Permission(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, AgentError>;

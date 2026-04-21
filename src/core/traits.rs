//! Core trait definitions for the CMEF framework
//! Defines the plugin interfaces for exploits, payloads, and listeners

use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;

/// Metadata about a plugin
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PluginMetadata {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub tags: Vec<String>,
}

/// Result type for framework operations
pub type FrameworkResult<T> = Result<T, FrameworkError>;

/// Framework error type
#[derive(Debug, thiserror::Error)]
pub enum FrameworkError {
    #[error("Plugin not found: {0}")]
    PluginNotFound(String),

    #[error("Plugin already registered: {0}")]
    PluginAlreadyRegistered(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),

    #[error("Execution error: {0}")]
    ExecutionError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Channel error: {0}")]
    ChannelError(String),

    #[error("Timeout error")]
    TimeoutError,

    #[error("Unknown error: {0}")]
    Unknown(String),
}

/// Session context shared between components
#[derive(Clone, Debug)]
pub struct SessionContext {
    pub session_id: Uuid,
    pub metadata: HashMap<String, Value>,
}

impl SessionContext {
    pub fn new() -> Self {
        Self {
            session_id: Uuid::new_v4(),
            metadata: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: Value) {
        self.metadata.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.metadata.get(key)
    }
}

/// Exploit trait - represents an exploit module
#[async_trait]
pub trait Exploit: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;

    /// Validate configuration before execution
    fn validate(&self, config: &Value) -> FrameworkResult<()>;

    /// Execute the exploit
    async fn execute(
        &self,
        target: &str,
        config: &Value,
        context: &mut SessionContext,
    ) -> FrameworkResult<ExploitResult>;
}

/// Result from exploit execution
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ExploitResult {
    pub success: bool,
    pub message: String,
    pub data: Option<Value>,
    pub session_token: Option<String>,
}

/// Payload trait - represents shellcode/payload module
#[async_trait]
pub trait Payload: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;

    /// Validate configuration
    fn validate(&self, config: &Value) -> FrameworkResult<()>;

    /// Generate payload with given configuration
    async fn generate(&self, config: &Value, context: &SessionContext) -> FrameworkResult<PayloadData>;

    /// List available options
    fn available_options(&self) -> Vec<PayloadOption>;
}

/// Payload data and metadata
#[derive(Clone, Debug)]
pub struct PayloadData {
    pub data: Vec<u8>,
    pub format: PayloadFormat,
    pub arch: String,
    pub os: String,
}

/// Payload format types
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadFormat {
    Raw,
    Elf,
    Exe,
    Shellcode,
    Python,
    Powershell,
}

/// Description of a configurable payload option
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PayloadOption {
    pub name: String,
    pub description: String,
    pub required: bool,
    pub default: Option<Value>,
    pub value_type: String,
}

/// Listener trait - represents a listener/handler
#[async_trait]
pub trait Listener: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;

    /// Start listening for connections
    async fn start(&mut self, config: &Value, context: &SessionContext) -> FrameworkResult<()>;

    /// Stop listening
    async fn stop(&mut self) -> FrameworkResult<()>;

    /// Handle incoming connection data
    async fn handle_connection(&self, data: &[u8]) -> FrameworkResult<Vec<u8>>;

    /// Get current status
    fn status(&self) -> ListenerStatus;
}

/// Listener status information
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ListenerStatus {
    pub is_running: bool,
    pub connected_sessions: usize,
    pub address: String,
    pub port: u16,
}

/// Agent trait - represents post-exploitation agent
#[async_trait]
pub trait Agent: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;

    /// Execute command on agent
    async fn execute_command(&self, command: &str, context: &SessionContext) -> FrameworkResult<String>;

    /// Get agent information
    async fn get_info(&self, context: &SessionContext) -> FrameworkResult<Value>;
}

/// Plugin types enum for dynamic dispatch
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginType {
    Exploit,
    Payload,
    Listener,
    Agent,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_context_creation() {
        let ctx = SessionContext::new();
        assert!(ctx.session_id.to_string().len() > 0);
        assert!(ctx.metadata.is_empty());
    }

    #[test]
    fn test_session_context_metadata() {
        let mut ctx = SessionContext::new();
        ctx.set("key".to_string(), json!("value"));
        assert_eq!(ctx.get("key").unwrap(), &json!("value"));
    }
}

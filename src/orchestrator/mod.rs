//! Orchestrator - high-level framework orchestration and execution

use crate::core::{
    Agent, Exploit, Listener, Payload, ExploitResult, PayloadData, SessionContext, 
    PluginRegistry, FrameworkResult, FrameworkError,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Framework orchestrator - manages the entire exploitation workflow
pub struct Orchestrator {
    pub registry: Arc<PluginRegistry>,
    sessions: Arc<RwLock<Vec<SessionContext>>>,
}

impl Orchestrator {
    /// Create a new orchestrator
    pub fn new(registry: Arc<PluginRegistry>) -> Self {
        Self {
            registry,
            sessions: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Create a new session
    pub async fn create_session(&self) -> FrameworkResult<SessionContext> {
        let session = SessionContext::new();
        let mut sessions = self.sessions.write().await;
        sessions.push(session.clone());
        Ok(session)
    }

    /// Get session by ID
    pub async fn get_session(&self, session_id: Uuid) -> FrameworkResult<Option<SessionContext>> {
        let sessions = self.sessions.read().await;
        Ok(sessions.iter().find(|s| s.session_id == session_id).cloned())
    }

    /// List all active sessions
    pub async fn list_sessions(&self) -> FrameworkResult<Vec<SessionContext>> {
        let sessions = self.sessions.read().await;
        Ok(sessions.clone())
    }

    /// Execute exploit
    pub async fn run_exploit(
        &self,
        exploit_id: &str,
        target: &str,
        config: &Value,
    ) -> FrameworkResult<(ExploitResult, SessionContext)> {
        let exploit = self.registry.get_exploit(exploit_id)?;
        
        exploit.validate(config)?;

        let mut context = SessionContext::new();
        let result = exploit.execute(target, config, &mut context).await?;

        log::info!(
            "Exploit {} executed against {} - Success: {}",
            exploit_id,
            target,
            result.success
        );

        Ok((result, context))
    }

    /// Generate payload
    pub async fn generate_payload(
        &self,
        payload_id: &str,
        config: &Value,
    ) -> FrameworkResult<PayloadData> {
        let payload = self.registry.get_payload(payload_id)?;
        
        payload.validate(config)?;

        let context = SessionContext::new();
        let payload_data = payload.generate(config, &context).await?;

        log::info!(
            "Payload {} generated - Format: {:?}",
            payload_id,
            payload_data.format
        );

        Ok(payload_data)
    }

    /// Start listener
    pub async fn start_listener(
        &self,
        listener_id: &str,
        config: &Value,
    ) -> FrameworkResult<()> {
        let mut listener = self.registry.get_listener(listener_id)?;
        
        let context = SessionContext::new();
        listener.start(config, &context).await?;

        log::info!("Listener {} started", listener_id);

        Ok(())
    }

    /// Stop listener
    pub async fn stop_listener(&self, listener_id: &str) -> FrameworkResult<()> {
        let mut listener = self.registry.get_listener(listener_id)?;
        listener.stop().await?;

        log::info!("Listener {} stopped", listener_id);

        Ok(())
    }

    /// Execute agent command
    pub async fn execute_agent_command(
        &self,
        agent_id: &str,
        command: &str,
        context: &SessionContext,
    ) -> FrameworkResult<String> {
        let agent = self.registry.get_agent(agent_id)?;
        let output = agent.execute_command(command, context).await?;

        log::info!("Agent {} executed command: {}", agent_id, command);

        Ok(output)
    }

    /// Get agent information
    pub async fn get_agent_info(
        &self,
        agent_id: &str,
        context: &SessionContext,
    ) -> FrameworkResult<Value> {
        let agent = self.registry.get_agent(agent_id)?;
        agent.get_info(context).await
    }

    /// Complete exploitation workflow
    pub async fn run_full_exploitation(
        &self,
        exploit_id: &str,
        payload_id: &str,
        listener_id: &str,
        target: &str,
        exploit_config: &Value,
        payload_config: &Value,
        listener_config: &Value,
    ) -> FrameworkResult<Value> {
        log::info!(
            "Starting full exploitation workflow for target: {}",
            target
        );

        // Step 1: Start listener
        self.start_listener(listener_id, listener_config).await?;
        log::info!("✓ Listener started");

        // Step 2: Generate payload
        let payload = self.generate_payload(payload_id, payload_config).await?;
        log::info!("✓ Payload generated ({} bytes)", payload.data.len());

        // Step 3: Run exploit
        let (exploit_result, _session) = self
            .run_exploit(exploit_id, target, exploit_config)
            .await?;
        log::info!("✓ Exploit executed");

        // Step 4: Wait for connection (simulated)
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        Ok(json!({
            "status": "success",
            "exploit": exploit_id,
            "payload": payload_id,
            "listener": listener_id,
            "target": target,
            "exploit_result": {
                "success": exploit_result.success,
                "message": exploit_result.message,
                "session_token": exploit_result.session_token,
            },
            "payload_info": {
                "format": format!("{:?}", payload.format),
                "arch": payload.arch,
                "size": payload.data.len(),
            }
        }))
    }

    /// Get framework statistics
    pub async fn get_stats(&self) -> FrameworkResult<Value> {
        let sessions = self.sessions.read().await;

        Ok(json!({
            "exploits": self.registry.count_plugins(crate::core::PluginType::Exploit),
            "payloads": self.registry.count_plugins(crate::core::PluginType::Payload),
            "listeners": self.registry.count_plugins(crate::core::PluginType::Listener),
            "agents": self.registry.count_plugins(crate::core::PluginType::Agent),
            "active_sessions": sessions.len(),
        }))
    }
}

/// Builder pattern for easy orchestrator setup
pub struct OrchestratorBuilder {
    registry: Option<Arc<PluginRegistry>>,
}

impl OrchestratorBuilder {
    pub fn new() -> Self {
        Self { registry: None }
    }

    pub fn with_registry(mut self, registry: Arc<PluginRegistry>) -> Self {
        self.registry = Some(registry);
        self
    }

    pub fn build(self) -> FrameworkResult<Orchestrator> {
        let registry = self
            .registry
            .unwrap_or_else(|| Arc::new(PluginRegistry::new()));

        Ok(Orchestrator::new(registry))
    }
}

impl Default for OrchestratorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_orchestrator_creation() {
        let registry = Arc::new(PluginRegistry::new());
        let orchestrator = Orchestrator::new(registry);
        let stats = orchestrator.get_stats().await.unwrap();
        assert_eq!(stats["exploits"], 0);
    }

    #[tokio::test]
    async fn test_session_management() {
        let registry = Arc::new(PluginRegistry::new());
        let orchestrator = Orchestrator::new(registry);

        let session1 = orchestrator.create_session().await.unwrap();
        let session2 = orchestrator.create_session().await.unwrap();

        let sessions = orchestrator.list_sessions().await.unwrap();
        assert_eq!(sessions.len(), 2);
        assert_ne!(session1.session_id, session2.session_id);
    }

    #[tokio::test]
    async fn test_orchestrator_builder() {
        let _orchestrator = OrchestratorBuilder::new()
            .build()
            .unwrap();
    }
}

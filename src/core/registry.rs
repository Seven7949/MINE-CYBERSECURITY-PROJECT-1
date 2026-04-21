//! Plugin registry and management system

use crate::core::traits::{Exploit, Listener, Payload, Agent, PluginMetadata, FrameworkResult, FrameworkError, PluginType};
use dashmap::DashMap;
use std::sync::Arc;

/// Plugin registry for managing loaded plugins
pub struct PluginRegistry {
    exploits: Arc<DashMap<String, Arc<dyn Exploit>>>,
    payloads: Arc<DashMap<String, Arc<dyn Payload>>>,
    listeners: Arc<DashMap<String, Arc<dyn Listener>>>,
    agents: Arc<DashMap<String, Arc<dyn Agent>>>,
}

impl PluginRegistry {
    /// Create a new plugin registry
    pub fn new() -> Self {
        Self {
            exploits: Arc::new(DashMap::new()),
            payloads: Arc::new(DashMap::new()),
            listeners: Arc::new(DashMap::new()),
            agents: Arc::new(DashMap::new()),
        }
    }

    /// Register an exploit plugin
    pub fn register_exploit(
        &self,
        id: String,
        exploit: Arc<dyn Exploit>,
    ) -> FrameworkResult<()> {
        if self.exploits.contains_key(&id) {
            return Err(FrameworkError::PluginAlreadyRegistered(id));
        }
        self.exploits.insert(id, exploit);
        Ok(())
    }

    /// Register a payload plugin
    pub fn register_payload(
        &self,
        id: String,
        payload: Arc<dyn Payload>,
    ) -> FrameworkResult<()> {
        if self.payloads.contains_key(&id) {
            return Err(FrameworkError::PluginAlreadyRegistered(id));
        }
        self.payloads.insert(id, payload);
        Ok(())
    }

    /// Register a listener plugin
    pub fn register_listener(
        &self,
        id: String,
        listener: Arc<dyn Listener>,
    ) -> FrameworkResult<()> {
        if self.listeners.contains_key(&id) {
            return Err(FrameworkError::PluginAlreadyRegistered(id));
        }
        self.listeners.insert(id, listener);
        Ok(())
    }

    /// Register an agent plugin
    pub fn register_agent(
        &self,
        id: String,
        agent: Arc<dyn Agent>,
    ) -> FrameworkResult<()> {
        if self.agents.contains_key(&id) {
            return Err(FrameworkError::PluginAlreadyRegistered(id));
        }
        self.agents.insert(id, agent);
        Ok(())
    }

    /// Get exploit plugin
    pub fn get_exploit(&self, id: &str) -> FrameworkResult<Arc<dyn Exploit>> {
        self.exploits
            .get(id)
            .map(|r| r.clone())
            .ok_or_else(|| FrameworkError::PluginNotFound(id.to_string()))
    }

    /// Get payload plugin
    pub fn get_payload(&self, id: &str) -> FrameworkResult<Arc<dyn Payload>> {
        self.payloads
            .get(id)
            .map(|r| r.clone())
            .ok_or_else(|| FrameworkError::PluginNotFound(id.to_string()))
    }

    /// Get listener plugin
    pub fn get_listener(&self, id: &str) -> FrameworkResult<Arc<dyn Listener>> {
        self.listeners
            .get(id)
            .map(|r| r.clone())
            .ok_or_else(|| FrameworkError::PluginNotFound(id.to_string()))
    }

    /// Get agent plugin
    pub fn get_agent(&self, id: &str) -> FrameworkResult<Arc<dyn Agent>> {
        self.agents
            .get(id)
            .map(|r| r.clone())
            .ok_or_else(|| FrameworkError::PluginNotFound(id.to_string()))
    }

    /// List all registered exploit plugins
    pub fn list_exploits(&self) -> Vec<PluginMetadata> {
        self.exploits
            .iter()
            .map(|entry| entry.value().metadata().clone())
            .collect()
    }

    /// List all registered payload plugins
    pub fn list_payloads(&self) -> Vec<PluginMetadata> {
        self.payloads
            .iter()
            .map(|entry| entry.value().metadata().clone())
            .collect()
    }

    /// List all registered listener plugins
    pub fn list_listeners(&self) -> Vec<PluginMetadata> {
        self.listeners
            .iter()
            .map(|entry| entry.value().metadata().clone())
            .collect()
    }

    /// List all registered agent plugins
    pub fn list_agents(&self) -> Vec<PluginMetadata> {
        self.agents
            .iter()
            .map(|entry| entry.value().metadata().clone())
            .collect()
    }

    /// Unregister plugin by type and ID
    pub fn unregister(&self, plugin_type: PluginType, id: &str) -> FrameworkResult<()> {
        let removed = match plugin_type {
            PluginType::Exploit => self.exploits.remove(id).is_some(),
            PluginType::Payload => self.payloads.remove(id).is_some(),
            PluginType::Listener => self.listeners.remove(id).is_some(),
            PluginType::Agent => self.agents.remove(id).is_some(),
        };

        if removed {
            Ok(())
        } else {
            Err(FrameworkError::PluginNotFound(id.to_string()))
        }
    }

    /// Count plugins by type
    pub fn count_plugins(&self, plugin_type: PluginType) -> usize {
        match plugin_type {
            PluginType::Exploit => self.exploits.len(),
            PluginType::Payload => self.payloads.len(),
            PluginType::Listener => self.listeners.len(),
            PluginType::Agent => self.agents.len(),
        }
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = PluginRegistry::new();
        assert_eq!(registry.count_plugins(PluginType::Exploit), 0);
        assert_eq!(registry.count_plugins(PluginType::Payload), 0);
    }
}

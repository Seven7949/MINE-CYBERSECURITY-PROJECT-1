//! Payload implementations - shellcode generators

use crate::core::{Payload, PluginMetadata, PayloadData, PayloadFormat, PayloadOption, FrameworkResult, SessionContext};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

/// Basic reverse shell payload
pub struct ReverseShellPayload {
    metadata: PluginMetadata,
}

impl ReverseShellPayload {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "payload/reverse_shell".to_string(),
                name: "Reverse Shell Payload".to_string(),
                version: "1.0.0".to_string(),
                author: "CMEF".to_string(),
                description: "Generic reverse shell payload that connects back to attacker".to_string(),
                tags: vec!["reverse_shell".to_string(), "shell".to_string(), "tcp".to_string()],
            },
        })
    }
}

#[async_trait]
impl Payload for ReverseShellPayload {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn validate(&self, config: &Value) -> FrameworkResult<()> {
        let obj = config.as_object().ok_or_else(|| {
            crate::core::FrameworkError::InvalidConfiguration("Config must be an object".to_string())
        })?;

        if !obj.contains_key("lhost") {
            return Err(crate::core::FrameworkError::InvalidConfiguration(
                "Missing required option: lhost".to_string(),
            ));
        }

        if !obj.contains_key("lport") {
            return Err(crate::core::FrameworkError::InvalidConfiguration(
                "Missing required option: lport".to_string(),
            ));
        }

        Ok(())
    }

    async fn generate(&self, config: &Value, _context: &SessionContext) -> FrameworkResult<PayloadData> {
        self.validate(config)?;

        let lhost = config["lhost"]
            .as_str()
            .ok_or_else(|| {
                crate::core::FrameworkError::InvalidConfiguration("lhost must be string".to_string())
            })?;
        let lport = config["lport"]
            .as_u64()
            .ok_or_else(|| {
                crate::core::FrameworkError::InvalidConfiguration("lport must be number".to_string())
            })?;

        // Generate simple shellcode stub (in real implementation, use actual shellcode generation)
        let shellcode = format!(
            "REVERSE_SHELL[{}:{}]",
            lhost, lport
        );

        Ok(PayloadData {
            data: shellcode.into_bytes(),
            format: PayloadFormat::Shellcode,
            arch: "x86_64".to_string(),
            os: "linux".to_string(),
        })
    }

    fn available_options(&self) -> Vec<PayloadOption> {
        vec![
            PayloadOption {
                name: "lhost".to_string(),
                description: "Local host to connect back to".to_string(),
                required: true,
                default: Some(json!("127.0.0.1")),
                value_type: "string".to_string(),
            },
            PayloadOption {
                name: "lport".to_string(),
                description: "Local port to connect back to".to_string(),
                required: true,
                default: Some(json!(4444)),
                value_type: "number".to_string(),
            },
        ]
    }
}

/// Bind shell payload
pub struct BindShellPayload {
    metadata: PluginMetadata,
}

impl BindShellPayload {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "payload/bind_shell".to_string(),
                name: "Bind Shell Payload".to_string(),
                version: "1.0.0".to_string(),
                author: "CMEF".to_string(),
                description: "Shell that binds to a port and waits for incoming connections".to_string(),
                tags: vec!["bind_shell".to_string(), "shell".to_string(), "tcp".to_string()],
            },
        })
    }
}

#[async_trait]
impl Payload for BindShellPayload {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn validate(&self, config: &Value) -> FrameworkResult<()> {
        let obj = config.as_object().ok_or_else(|| {
            crate::core::FrameworkError::InvalidConfiguration("Config must be an object".to_string())
        })?;

        if !obj.contains_key("port") {
            return Err(crate::core::FrameworkError::InvalidConfiguration(
                "Missing required option: port".to_string(),
            ));
        }

        Ok(())
    }

    async fn generate(&self, config: &Value, _context: &SessionContext) -> FrameworkResult<PayloadData> {
        self.validate(config)?;

        let port = config["port"]
            .as_u64()
            .ok_or_else(|| {
                crate::core::FrameworkError::InvalidConfiguration("port must be number".to_string())
            })?;

        let shellcode = format!("BIND_SHELL[port:{}]", port);

        Ok(PayloadData {
            data: shellcode.into_bytes(),
            format: PayloadFormat::Shellcode,
            arch: "x86_64".to_string(),
            os: "linux".to_string(),
        })
    }

    fn available_options(&self) -> Vec<PayloadOption> {
        vec![
            PayloadOption {
                name: "port".to_string(),
                description: "Port to bind shell to".to_string(),
                required: true,
                default: Some(json!(4444)),
                value_type: "number".to_string(),
            },
        ]
    }
}

/// Meterpreter-like agent payload
pub struct MeterpreterPayload {
    metadata: PluginMetadata,
}

impl MeterpreterPayload {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "payload/meterpreter".to_string(),
                name: "Meterpreter Agent Payload".to_string(),
                version: "1.0.0".to_string(),
                author: "CMEF".to_string(),
                description: "Advanced agent payload with command handling".to_string(),
                tags: vec!["meterpreter".to_string(), "agent".to_string(), "advanced".to_string()],
            },
        })
    }
}

#[async_trait]
impl Payload for MeterpreterPayload {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn validate(&self, config: &Value) -> FrameworkResult<()> {
        let obj = config.as_object().ok_or_else(|| {
            crate::core::FrameworkError::InvalidConfiguration("Config must be an object".to_string())
        })?;

        if !obj.contains_key("lhost") || !obj.contains_key("lport") {
            return Err(crate::core::FrameworkError::InvalidConfiguration(
                "Missing lhost or lport".to_string(),
            ));
        }

        Ok(())
    }

    async fn generate(&self, config: &Value, _context: &SessionContext) -> FrameworkResult<PayloadData> {
        self.validate(config)?;

        let lhost = config["lhost"].as_str().unwrap_or("127.0.0.1");
        let lport = config["lport"].as_u64().unwrap_or(4444);
        let format = config["format"].as_str().unwrap_or("raw");

        let payload_format = match format {
            "exe" => PayloadFormat::Exe,
            "elf" => PayloadFormat::Elf,
            "python" => PayloadFormat::Python,
            _ => PayloadFormat::Raw,
        };

        let shellcode = format!(
            "METERPRETER[{}:{}]",
            lhost, lport
        );

        Ok(PayloadData {
            data: shellcode.into_bytes(),
            format: payload_format,
            arch: "x86_64".to_string(),
            os: "windows".to_string(),
        })
    }

    fn available_options(&self) -> Vec<PayloadOption> {
        vec![
            PayloadOption {
                name: "lhost".to_string(),
                description: "Listener host".to_string(),
                required: true,
                default: Some(json!("127.0.0.1")),
                value_type: "string".to_string(),
            },
            PayloadOption {
                name: "lport".to_string(),
                description: "Listener port".to_string(),
                required: true,
                default: Some(json!(4444)),
                value_type: "number".to_string(),
            },
            PayloadOption {
                name: "format".to_string(),
                description: "Output format: raw, exe, elf, python".to_string(),
                required: false,
                default: Some(json!("raw")),
                value_type: "string".to_string(),
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_reverse_shell_payload() {
        let payload = ReverseShellPayload::new();
        let config = json!({
            "lhost": "192.168.1.1",
            "lport": 4444
        });
        let context = SessionContext::new();
        
        assert!(payload.validate(&config).is_ok());
        let result = payload.generate(&config, &context).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_payload_options() {
        let payload = ReverseShellPayload::new();
        let options = payload.available_options();
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].name, "lhost");
    }
}

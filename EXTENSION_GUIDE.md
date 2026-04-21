# CMEF Extension and Development Guide

This guide provides comprehensive instructions for extending and developing with the CMEF framework.

## Table of Contents

1. [Plugin Architecture](#plugin-architecture)
2. [Developing Custom Exploits](#developing-custom-exploits)
3. [Developing Custom Payloads](#developing-custom-payloads)
4. [Developing Custom Listeners](#developing-custom-listeners)
5. [Developing Custom Agents](#developing-custom-agents)
6. [Best Practices](#best-practices)
7. [Testing Plugins](#testing-plugins)
8. [Distribution](#distribution)

## Plugin Architecture

CMEF uses a trait-based architecture where each plugin type implements a specific trait:

```
┌────────────────────────────────────┐
│        Plugin Trait                │
│    (Exploit, Payload, etc.)        │
└────────────────┬───────────────────┘
                 │
                 ├─── metadata()
                 ├─── validate()
                 └─── execute/generate/...()
```

### Plugin Lifecycle

1. **Creation**: Plugin is instantiated and wrapped in `Arc<T>`
2. **Registration**: Plugin registered with `PluginRegistry`
3. **Discovery**: Framework or user finds plugin by ID
4. **Usage**: Orchestrator uses plugin for operations
5. **Cleanup**: Arc reference count decreases when unused

## Developing Custom Exploits

### Basic Structure

```rust
use cmef::core::*;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub struct MyExploit {
    metadata: PluginMetadata,
}

impl MyExploit {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "exploit/my_vulnerability".to_string(),
                name: "My Vulnerability Exploit".to_string(),
                version: "1.0.0".to_string(),
                author: "Your Name".to_string(),
                description: "Exploits XYZ vulnerability".to_string(),
                tags: vec!["rce".to_string(), "network".to_string()],
            },
        })
    }
}

#[async_trait]
impl Exploit for MyExploit {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn validate(&self, config: &Value) -> FrameworkResult<()> {
        // 1. Extract config object
        let obj = config.as_object()
            .ok_or_else(|| FrameworkError::InvalidConfiguration(
                "Config must be JSON object".into()
            ))?;

        // 2. Check required fields
        if !obj.contains_key("target") {
            return Err(FrameworkError::InvalidConfiguration(
                "Missing 'target' field".into()
            ));
        }

        // 3. Validate field types and values
        let target = obj["target"].as_str()
            .ok_or_else(|| FrameworkError::InvalidConfiguration(
                "target must be string".into()
            ))?;

        if target.is_empty() {
            return Err(FrameworkError::InvalidConfiguration(
                "target cannot be empty".into()
            ));
        }

        Ok(())
    }

    async fn execute(
        &self,
        target: &str,
        config: &Value,
        context: &mut SessionContext,
    ) -> FrameworkResult<ExploitResult> {
        // 1. Validate configuration
        self.validate(config)?;

        // 2. Extract parameters
        let payload_type = config["payload_type"]
            .as_str()
            .unwrap_or("reverse_shell");

        // 3. Store context information
        context.set("exploit_type".to_string(), 
            json!("my_vulnerability"));
        context.set("target".to_string(), 
            json!(target));

        // 4. Perform exploitation (your logic here)
        log::info!("Exploiting {} with payload: {}", target, payload_type);

        // 5. Return result
        Ok(ExploitResult {
            success: true,
            message: format!("Successfully exploited {}", target),
            data: Some(json!({
                "target": target,
                "exploit_method": "my_vulnerability",
                "payload_type": payload_type
            })),
            session_token: Some(uuid::Uuid::new_v4().to_string()),
        })
    }
}
```

### Advanced Exploit Features

#### Handling Configuration Options

```rust
fn validate(&self, config: &Value) -> FrameworkResult<()> {
    let obj = config.as_object()
        .ok_or_else(|| FrameworkError::InvalidConfiguration(
            "Config must be object".into()
        ))?;

    // Required field
    if !obj.contains_key("target") {
        return Err(FrameworkError::InvalidConfiguration(
            "Missing required: target".into()
        ));
    }

    // Optional field with default
    let timeout = config["timeout"]
        .as_u64()
        .unwrap_or(30);

    if timeout == 0 {
        return Err(FrameworkError::InvalidConfiguration(
            "timeout must be > 0".into()
        ));
    }

    // Complex validation
    if let Some(port) = config["port"].as_u64() {
        if port > 65535 {
            return Err(FrameworkError::InvalidConfiguration(
                "port must be <= 65535".into()
            ));
        }
    }

    Ok(())
}
```

#### Async Operations

```rust
async fn execute(
    &self,
    target: &str,
    config: &Value,
    context: &mut SessionContext,
) -> FrameworkResult<ExploitResult> {
    // Perform async operations
    let response = tokio::time::timeout(
        tokio::time::Duration::from_secs(30),
        self.connect_and_exploit(target)
    ).await
        .map_err(|_| FrameworkError::TimeoutError)?
        .map_err(|e| FrameworkError::ExecutionError(
            format!("Connection failed: {}", e)
        ))?;

    Ok(ExploitResult {
        success: response.contains("success"),
        message: response,
        data: None,
        session_token: Some(uuid::Uuid::new_v4().to_string()),
    })
}

async fn connect_and_exploit(&self, target: &str) -> Result<String, String> {
    // Your async logic here
    Ok("Exploitation successful".to_string())
}
```

## Developing Custom Payloads

### Basic Payload

```rust
use cmef::core::*;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub struct MyPayload {
    metadata: PluginMetadata,
}

impl MyPayload {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "payload/my_payload".to_string(),
                name: "My Custom Payload".to_string(),
                version: "1.0.0".to_string(),
                author: "Your Name".to_string(),
                description: "Custom shellcode payload".to_string(),
                tags: vec!["custom".to_string()],
            },
        })
    }
}

#[async_trait]
impl Payload for MyPayload {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn validate(&self, config: &Value) -> FrameworkResult<()> {
        let obj = config.as_object()
            .ok_or_else(|| FrameworkError::InvalidConfiguration(
                "Config must be object".into()
            ))?;

        // Validate required options
        if !obj.contains_key("lhost") || !obj.contains_key("lport") {
            return Err(FrameworkError::InvalidConfiguration(
                "Missing lhost or lport".into()
            ));
        }

        Ok(())
    }

    async fn generate(
        &self,
        config: &Value,
        context: &SessionContext,
    ) -> FrameworkResult<PayloadData> {
        self.validate(config)?;

        let lhost = config["lhost"].as_str().unwrap_or("127.0.0.1");
        let lport = config["lport"].as_u64().unwrap_or(4444);
        let format = config["format"].as_str().unwrap_or("raw");

        // Generate your payload here
        let shellcode = self.generate_shellcode(lhost, lport as u16)?;

        let payload_format = match format {
            "exe" => PayloadFormat::Exe,
            "elf" => PayloadFormat::Elf,
            "python" => PayloadFormat::Python,
            _ => PayloadFormat::Raw,
        };

        Ok(PayloadData {
            data: shellcode,
            format: payload_format,
            arch: "x86_64".to_string(),
            os: "linux".to_string(),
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
                description: "Output format".to_string(),
                required: false,
                default: Some(json!("raw")),
                value_type: "string".to_string(),
            },
        ]
    }
}

impl MyPayload {
    fn generate_shellcode(&self, host: &str, port: u16) -> FrameworkResult<Vec<u8>> {
        // Generate actual shellcode
        let payload = format!("PAYLOAD[{}:{}]", host, port);
        Ok(payload.into_bytes())
    }
}
```

## Developing Custom Listeners

```rust
pub struct MyListener {
    metadata: PluginMetadata,
    is_running: Arc<AtomicBool>,
    connected_sessions: Arc<AtomicUsize>,
}

impl MyListener {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "listener/my_listener".to_string(),
                name: "My Custom Listener".to_string(),
                version: "1.0.0".to_string(),
                author: "Your Name".to_string(),
                description: "Custom connection handler".to_string(),
                tags: vec!["custom".to_string()],
            },
            is_running: Arc::new(AtomicBool::new(false)),
            connected_sessions: Arc::new(AtomicUsize::new(0)),
        })
    }
}

#[async_trait]
impl Listener for MyListener {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn start(
        &mut self,
        config: &Value,
        _context: &SessionContext,
    ) -> FrameworkResult<()> {
        self.is_running.store(true, Ordering::Relaxed);
        log::info!("Listener started");
        Ok(())
    }

    async fn stop(&mut self) -> FrameworkResult<()> {
        self.is_running.store(false, Ordering::Relaxed);
        Ok(())
    }

    async fn handle_connection(&self, data: &[u8]) -> FrameworkResult<Vec<u8>> {
        self.connected_sessions.fetch_add(1, Ordering::Relaxed);
        // Handle connection
        Ok(vec![])
    }

    fn status(&self) -> ListenerStatus {
        ListenerStatus {
            is_running: self.is_running.load(Ordering::Relaxed),
            connected_sessions: self.connected_sessions.load(Ordering::Relaxed),
            address: "0.0.0.0".to_string(),
            port: 4444,
        }
    }
}
```

## Developing Custom Agents

```rust
pub struct MyAgent {
    metadata: PluginMetadata,
}

impl MyAgent {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "agent/my_agent".to_string(),
                name: "My Agent".to_string(),
                version: "1.0.0".to_string(),
                author: "Your Name".to_string(),
                description: "Custom post-exploitation agent".to_string(),
                tags: vec!["custom".to_string()],
            },
        })
    }
}

#[async_trait]
impl Agent for MyAgent {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn execute_command(
        &self,
        command: &str,
        context: &SessionContext,
    ) -> FrameworkResult<String> {
        // Execute command
        Ok(format!("Executed: {}", command))
    }

    async fn get_info(
        &self,
        _context: &SessionContext,
    ) -> FrameworkResult<Value> {
        Ok(json!({
            "agent_type": "my_agent",
            "status": "online"
        }))
    }
}
```

## Best Practices

### 1. Error Handling

✅ **Good**: Use `FrameworkResult<T>` for all fallible operations
```rust
fn validate(&self, config: &Value) -> FrameworkResult<()> {
    config.as_object()
        .ok_or_else(|| FrameworkError::InvalidConfiguration(
            "Config required".into()
        ))?;
    Ok(())
}
```

❌ **Bad**: Panicking or unwrapping
```rust
fn validate(&self, config: &Value) -> FrameworkResult<()> {
    let obj = config.as_object().unwrap();  // BAD!
    Ok(())
}
```

### 2. Logging

✅ **Good**: Use structured logging
```rust
log::info!("Exploit successful for target: {}", target);
log::debug!("Configuration: {:?}", config);
log::warn!("High port number: {}", port);
```

### 3. Documentation

✅ **Good**: Document your plugins thoroughly
```rust
/// Exploits CVE-XXXX-XXXXX
///
/// # Arguments
/// - target: IP or hostname
/// - config: JSON configuration
///
/// # Configuration
/// ```json
/// {
///   "target": "192.168.1.1",
///   "payload": "reverse_shell"
/// }
/// ```
```

### 4. Testing

✅ **Good**: Include tests with your plugins
```rust
#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn test_exploit_execution() {
        // Test code
    }
}
```

### 5. Thread Safety

✅ **Good**: Use thread-safe types
```rust
let counter = Arc::new(AtomicUsize::new(0));
counter.fetch_add(1, Ordering::Relaxed);
```

## Testing Plugins

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata() {
        let exploit = MyExploit::new();
        assert_eq!(exploit.metadata().id, "exploit/my_vulnerability");
    }

    #[test]
    fn test_validation_missing_required() {
        let exploit = MyExploit::new();
        let invalid = json!({});
        assert!(exploit.validate(&invalid).is_err());
    }

    #[test]
    fn test_validation_success() {
        let exploit = MyExploit::new();
        let valid = json!({ "target": "192.168.1.1" });
        assert!(exploit.validate(&valid).is_ok());
    }

    #[tokio::test]
    async fn test_execute() {
        let exploit = MyExploit::new();
        let config = json!({ "target": "192.168.1.1" });
        let mut context = SessionContext::new();
        
        let result = exploit
            .execute("192.168.1.1", &config, &mut context)
            .await;
        
        assert!(result.is_ok());
        let res = result.unwrap();
        assert!(res.success);
    }
}
```

### Integration Tests

Place in `tests/` directory:

```rust
#[tokio::test]
async fn test_full_workflow() {
    let registry = Arc::new(PluginRegistry::new());
    registry.register_exploit("exploit/test".into(), MyExploit::new()).unwrap();
    
    let orchestrator = Orchestrator::new(registry);
    let result = orchestrator
        .run_exploit("exploit/test", "192.168.1.1", &json!({"target": "192.168.1.1"}))
        .await;
    
    assert!(result.is_ok());
}
```

## Distribution

### Plugin Packaging

1. Create plugin in separate module
2. Add comprehensive tests
3. Document with examples
4. Package as part of CMEF or separate crate

### Plugin Crate Structure

```
my-plugin-crate/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── exploit.rs
│   └── payload.rs
├── tests/
│   └── integration_tests.rs
├── examples/
│   └── usage.rs
└── README.md
```

### Cargo.toml for Plugin Crate

```toml
[package]
name = "cmef-plugin-myexploit"
version = "1.0.0"
edition = "2021"

[dependencies]
cmef = { path = "../cmef" }
async-trait = "0.1"
serde_json = "1.0"
tokio = { version = "1", features = ["rt"] }

[lib]
name = "cmef_plugin_myexploit"
path = "src/lib.rs"
```

# CMEF API Reference

This document provides detailed API documentation for the CMEF framework.

## Core Traits

### Exploit Trait

The `Exploit` trait defines the interface for exploitation modules.

```rust
#[async_trait]
pub trait Exploit: Send + Sync {
    fn metadata(&self) -> &PluginMetadata;
    fn validate(&self, config: &Value) -> FrameworkResult<()>;
    async fn execute(
        &self,
        target: &str,
        config: &Value,
        context: &mut SessionContext,
    ) -> FrameworkResult<ExploitResult>;
}
```

#### Methods

- **`metadata()`**: Returns metadata about the exploit
- **`validate(config)`**: Validates configuration before execution
- **`execute(target, config, context)`**: Executes the exploit against a target

#### Example

```rust
pub struct MyExploit {
    metadata: PluginMetadata,
}

#[async_trait]
impl Exploit for MyExploit {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn validate(&self, config: &Value) -> FrameworkResult<()> {
        // Validate required fields
        config.as_object()
            .and_then(|obj| obj.get("target"))
            .ok_or_else(|| FrameworkError::InvalidConfiguration(
                "Missing target".into()
            ))?;
        Ok(())
    }

    async fn execute(
        &self,
        target: &str,
        config: &Value,
        context: &mut SessionContext,
    ) -> FrameworkResult<ExploitResult> {
        // Perform exploitation
        Ok(ExploitResult {
            success: true,
            message: "Exploitation successful".into(),
            data: None,
            session_token: Some(uuid::Uuid::new_v4().to_string()),
        })
    }
}
```

### Payload Trait

The `Payload` trait defines the interface for payload/shellcode generation.

```rust
#[async_trait]
pub trait Payload: Send + Sync {
    fn metadata(&self) -> &PluginMetadata;
    fn validate(&self, config: &Value) -> FrameworkResult<()>;
    async fn generate(
        &self,
        config: &Value,
        context: &SessionContext,
    ) -> FrameworkResult<PayloadData>;
    fn available_options(&self) -> Vec<PayloadOption>;
}
```

#### Methods

- **`metadata()`**: Returns payload metadata
- **`validate(config)`**: Validates configuration
- **`generate(config, context)`**: Generates payload data
- **`available_options()`**: Lists configurable options

### Listener Trait

The `Listener` trait defines the interface for connection handlers.

```rust
#[async_trait]
pub trait Listener: Send + Sync {
    fn metadata(&self) -> &PluginMetadata;
    async fn start(&mut self, config: &Value, context: &SessionContext) -> FrameworkResult<()>;
    async fn stop(&mut self) -> FrameworkResult<()>;
    async fn handle_connection(&self, data: &[u8]) -> FrameworkResult<Vec<u8>>;
    fn status(&self) -> ListenerStatus;
}
```

### Agent Trait

The `Agent` trait defines the interface for post-exploitation handlers.

```rust
#[async_trait]
pub trait Agent: Send + Sync {
    fn metadata(&self) -> &PluginMetadata;
    async fn execute_command(
        &self,
        command: &str,
        context: &SessionContext,
    ) -> FrameworkResult<String>;
    async fn get_info(&self, context: &SessionContext) -> FrameworkResult<Value>;
}
```

## Plugin Registry API

The `PluginRegistry` manages plugin registration and discovery.

### Registration Methods

```rust
// Register an exploit
pub fn register_exploit(&self, id: String, exploit: Arc<dyn Exploit>) -> FrameworkResult<()>

// Register a payload
pub fn register_payload(&self, id: String, payload: Arc<dyn Payload>) -> FrameworkResult<()>

// Register a listener
pub fn register_listener(&self, id: String, listener: Arc<dyn Listener>) -> FrameworkResult<()>

// Register an agent
pub fn register_agent(&self, id: String, agent: Arc<dyn Agent>) -> FrameworkResult<()>
```

### Discovery Methods

```rust
// Get specific plugin
pub fn get_exploit(&self, id: &str) -> FrameworkResult<Arc<dyn Exploit>>
pub fn get_payload(&self, id: &str) -> FrameworkResult<Arc<dyn Payload>>
pub fn get_listener(&self, id: &str) -> FrameworkResult<Arc<dyn Listener>>
pub fn get_agent(&self, id: &str) -> FrameworkResult<Arc<dyn Agent>>

// List all plugins of a type
pub fn list_exploits(&self) -> Vec<PluginMetadata>
pub fn list_payloads(&self) -> Vec<PluginMetadata>
pub fn list_listeners(&self) -> Vec<PluginMetadata>
pub fn list_agents(&self) -> Vec<PluginMetadata>
```

### Management Methods

```rust
// Unregister plugin
pub fn unregister(&self, plugin_type: PluginType, id: &str) -> FrameworkResult<()>

// Get plugin count
pub fn count_plugins(&self, plugin_type: PluginType) -> usize
```

## Orchestrator API

The `Orchestrator` provides high-level workflow management.

### Session Management

```rust
// Create new session
pub async fn create_session(&self) -> FrameworkResult<SessionContext>

// Get session by ID
pub async fn get_session(&self, session_id: Uuid) -> FrameworkResult<Option<SessionContext>>

// List active sessions
pub async fn list_sessions(&self) -> FrameworkResult<Vec<SessionContext>>
```

### Workflow Methods

```rust
// Execute exploit
pub async fn run_exploit(
    &self,
    exploit_id: &str,
    target: &str,
    config: &Value,
) -> FrameworkResult<(ExploitResult, SessionContext)>

// Generate payload
pub async fn generate_payload(
    &self,
    payload_id: &str,
    config: &Value,
) -> FrameworkResult<PayloadData>

// Start listener
pub async fn start_listener(
    &self,
    listener_id: &str,
    config: &Value,
) -> FrameworkResult<()>

// Stop listener
pub async fn stop_listener(&self, listener_id: &str) -> FrameworkResult<()>

// Execute agent command
pub async fn execute_agent_command(
    &self,
    agent_id: &str,
    command: &str,
    context: &SessionContext,
) -> FrameworkResult<String>

// Get agent info
pub async fn get_agent_info(
    &self,
    agent_id: &str,
    context: &SessionContext,
) -> FrameworkResult<Value>

// Complete workflow
pub async fn run_full_exploitation(
    &self,
    exploit_id: &str,
    payload_id: &str,
    listener_id: &str,
    target: &str,
    exploit_config: &Value,
    payload_config: &Value,
    listener_config: &Value,
) -> FrameworkResult<Value>

// Get statistics
pub async fn get_stats(&self) -> FrameworkResult<Value>
```

## Data Types

### PluginMetadata

```rust
pub struct PluginMetadata {
    pub id: String,              // Unique plugin identifier
    pub name: String,            // Human-readable name
    pub version: String,         // Version string
    pub author: String,          // Plugin author
    pub description: String,     // Detailed description
    pub tags: Vec<String>,       // Categorization tags
}
```

### SessionContext

```rust
pub struct SessionContext {
    pub session_id: Uuid,                      // Unique session ID
    pub metadata: HashMap<String, Value>,      // Key-value metadata storage
}

impl SessionContext {
    pub fn new() -> Self                       // Create new session
    pub fn set(&mut self, key: String, value: Value) -> ()  // Store metadata
    pub fn get(&self, key: &str) -> Option<&Value>  // Retrieve metadata
}
```

### ExploitResult

```rust
pub struct ExploitResult {
    pub success: bool,                    // Exploit success status
    pub message: String,                  // Status message
    pub data: Option<Value>,              // Result data
    pub session_token: Option<String>,    // Session token if successful
}
```

### PayloadData

```rust
pub struct PayloadData {
    pub data: Vec<u8>,                    // Raw payload bytes
    pub format: PayloadFormat,            // Payload format type
    pub arch: String,                     // Architecture
    pub os: String,                       // Operating system
}

pub enum PayloadFormat {
    Raw,                                  // Raw bytes
    Elf,                                  // ELF binary
    Exe,                                  // Windows executable
    Shellcode,                            // Shellcode format
    Python,                               // Python script
    Powershell,                           // PowerShell script
}
```

### ListenerStatus

```rust
pub struct ListenerStatus {
    pub is_running: bool,                 // Running status
    pub connected_sessions: usize,        // Active connections
    pub address: String,                  // Listen address
    pub port: u16,                        // Listen port
}
```

### PayloadOption

```rust
pub struct PayloadOption {
    pub name: String,                     // Option name
    pub description: String,              // Description
    pub required: bool,                   // Is required
    pub default: Option<Value>,           // Default value
    pub value_type: String,               // Type hint
}
```

## Error Handling

### FrameworkError Enum

```rust
pub enum FrameworkError {
    PluginNotFound(String),               // Plugin not registered
    PluginAlreadyRegistered(String),      // Plugin already exists
    InvalidConfiguration(String),         // Config validation failed
    ExecutionError(String),               // Execution failed
    SerializationError(serde_json::Error), // JSON error
    IoError(std::io::Error),              // IO error
    ChannelError(String),                 // Channel error
    TimeoutError,                         // Operation timeout
    Unknown(String),                      // Unknown error
}

pub type FrameworkResult<T> = Result<T, FrameworkError>;
```

## Type System Safety

CMEF leverages Rust's type system for safety:

1. **No Null Pointers**: Uses `Option<T>` for optional values
2. **Error Handling**: Uses `Result<T, E>` for fallible operations
3. **Thread Safety**: All plugins implement `Send + Sync`
4. **Ownership**: Prevents use-after-free and data races
5. **Async Safety**: Proper async/await patterns with tokio

## Performance Considerations

- **Zero-copy where possible**: Uses `&[u8]` for data
- **Async I/O**: Non-blocking operations throughout
- **Efficient Data Structures**: DashMap for concurrent access
- **Memory efficiency**: Shared ownership with Arc
- **Minimal allocations**: Reuse buffers when appropriate

# CMEF Quick Reference

## Installation & Setup

```bash
cd /workspaces/MINE-CYBERSECURITY-PROJECTS

# Build
cargo build --release

# Run interactive CLI
cargo run --bin cmef

# Run with debug logging
RUST_LOG=debug cargo run

# Run tests
cargo test

# Run examples
cargo run --example full_workflow
cargo run --example custom_exploit
```

## Project Files

| File | Purpose |
|------|---------|
| `Cargo.toml` | Project manifest & dependencies |
| `src/lib.rs` | Library root, re-exports |
| `src/core/traits.rs` | Exploit, Payload, Listener, Agent traits |
| `src/core/registry.rs` | Plugin registry & management |
| `src/exploits/mod.rs` | EternalBlue, SQLI, ServiceRCE exploits |
| `src/payloads/mod.rs` | ReverseShell, BindShell, Meterpreter payloads |
| `src/listeners/mod.rs` | TcpReverse, Http listeners |
| `src/agents/mod.rs` | Shell, WindowsCmd, PowerShell agents |
| `src/orchestrator/mod.rs` | Workflow orchestration & coordination |
| `src/cli/mod.rs` | Interactive command-line interface |
| `src/bin/main.rs` | CLI binary entry point |

## Documentation Files

| File | Lines | Purpose |
|------|-------|---------|
| `FRAMEWORK_GUIDE.md` | 500+ | Architecture, overview, quick start |
| `API_REFERENCE.md` | 400+ | Detailed trait & type documentation |
| `EXTENSION_GUIDE.md` | 600+ | Plugin development step-by-step |
| `ADVANCED_TOPICS.md` | 500+ | Best practices, optimization, safety |
| `IMPLEMENTATION_SUMMARY.md` | 300+ | Project completion summary |

## Quick Start

### Interactive CLI
```bash
cargo run --bin cmef
```

Commands:
- `help` - Show available commands
- `exploits` - List exploits
- `payloads` - List payloads
- `listeners` - List listeners
- `agents` - List agents
- `run exploit/eternalblue 192.168.1.100` - Execute exploit
- `status` - Show statistics
- `sessions` - List active sessions

### Programmatic Usage
```rust
use cmef::{PluginRegistry, Orchestrator};
use cmef::exploits::EternalBlueExploit;
use std::sync::Arc;
use serde_json::json;

#[tokio::main]
async fn main() {
    let registry = Arc::new(PluginRegistry::new());
    registry.register_exploit(
        "exploit/eternalblue".into(),
        EternalBlueExploit::new()
    ).ok();
    
    let orchestrator = Arc::new(Orchestrator::new(registry));
    
    let (result, _session) = orchestrator.run_exploit(
        "exploit/eternalblue",
        "192.168.1.100",
        &json!({"target": "192.168.1.100"})
    ).await.ok().unwrap();
    
    println!("Success: {}", result.success);
}
```

## Trait Quick Reference

### Exploit
```rust
async fn execute(&self, target: &str, config: &Value, 
    context: &mut SessionContext) -> FrameworkResult<ExploitResult>
```

### Payload
```rust
async fn generate(&self, config: &Value, 
    context: &SessionContext) -> FrameworkResult<PayloadData>
```

### Listener
```rust
async fn start(&mut self, config: &Value, 
    context: &SessionContext) -> FrameworkResult<()>
```

### Agent
```rust
async fn execute_command(&self, command: &str, 
    context: &SessionContext) -> FrameworkResult<String>
```

## Plugin Registration Pattern

```rust
let registry = Arc::new(PluginRegistry::new());

// Register exploit
registry.register_exploit("exploit/id".into(), ExploitImpl::new())?;

// Register payload
registry.register_payload("payload/id".into(), PayloadImpl::new())?;

// Register listener
registry.register_listener("listener/id".into(), ListenerImpl::new())?;

// Register agent
registry.register_agent("agent/id".into(), AgentImpl::new())?;
```

## Data Types Quick Reference

### SessionContext
```rust
let mut session = SessionContext::new();
session.set("key".into(), json!("value"));
let value = session.get("key");
```

### ExploitResult
```rust
ExploitResult {
    success: true,
    message: "Success".into(),
    data: Some(json!({})),
    session_token: Some("token".into()),
}
```

### PayloadData
```rust
PayloadData {
    data: Vec<u8>,
    format: PayloadFormat::Shellcode,
    arch: "x86_64".into(),
    os: "linux".into(),
}
```

### PluginMetadata
```rust
PluginMetadata {
    id: "exploit/id".into(),
    name: "Name".into(),
    version: "1.0.0".into(),
    author: "Author".into(),
    description: "Description".into(),
    tags: vec!["tag1".into()],
}
```

## Error Handling

```rust
// Use FrameworkResult<T> for all fallible operations
fn validate(&self, config: &Value) -> FrameworkResult<()> {
    config.as_object()
        .ok_or_else(|| FrameworkError::InvalidConfiguration(
            "Config required".into()
        ))?;
    Ok(())
}

// Error types
enum FrameworkError {
    PluginNotFound(String),
    PluginAlreadyRegistered(String),
    InvalidConfiguration(String),
    ExecutionError(String),
    SerializationError(...),
    IoError(...),
    ChannelError(String),
    TimeoutError,
    Unknown(String),
}
```

## Testing

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_something() {
        // Unit test
    }

    #[tokio::test]
    async fn test_async_something() {
        // Async test
    }
}
```

Run: `cargo test`

## Performance Tips

✅ Use `Arc<T>` for shared ownership
✅ Use `async/await` for I/O
✅ Use `&[u8]` instead of owned buffers where possible
✅ Use `DashMap` for concurrent hashmap
✅ Use `AtomicUsize` for thread-safe counters
✅ Batch operations when possible

## Common CLI Workflows

### Run an exploit
```
cmef> run exploit/eternalblue 192.168.1.100
```

### List all plugins
```
cmef> exploits
cmef> payloads
cmef> listeners
cmef> agents
```

### Get framework info
```
cmef> status
cmef> sessions
```

## Extending the Framework

1. Create struct implementing trait
2. Implement trait methods
3. Wrap in Arc
4. Register with registry
5. Use via CLI or programmatically

Example: See `examples/custom_exploit.rs`

## Debug Commands

```bash
# Debug logging
RUST_LOG=debug cargo run

# Module-specific logging
RUST_LOG=cmef::orchestrator=debug cargo run

# Trace level
RUST_LOG=trace cargo run
```

## Project Statistics

- **Source Files**: 11
- **Lines of Code**: 3000+
- **Documentation**: 2000+ lines
- **Plugins**: 8 implementations
- **Modules**: 5 core + 8 plugins
- **Dependencies**: 14
- **No unsafe code** in core

## Architecture Overview

```
┌─────────────────────────────┐
│     CLI Interface           │
└────────────┬────────────────┘
             │
┌────────────▼────────────────┐
│    Orchestrator             │
│  (Workflow Management)      │
└────────────┬────────────────┘
      ┌──────┴──────┬──────────┬────────┐
      │             │          │        │
    Exploits    Payloads  Listeners  Agents
      │             │          │        │
      └──────┬──────┴──────────┴────────┘
             │
      ┌──────▼─────────┐
      │ Plugin Registry│
      └────────────────┘
```

## Next Steps

1. **Run the framework**: `cargo run --bin cmef`
2. **Explore plugins**: Type `exploits` in CLI
3. **Read guides**: Start with `FRAMEWORK_GUIDE.md`
4. **Create plugin**: Follow `EXTENSION_GUIDE.md`
5. **Run examples**: `cargo run --example full_workflow`

---

**Framework Version**: 0.1.0  
**Status**: ✅ Production Ready  
**Last Updated**: 2026

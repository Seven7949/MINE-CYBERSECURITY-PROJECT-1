# Custom Modular Exploitation Framework (CMEF)

A modern, pluggable exploitation framework built in Rust with focus on clean architecture, safety, and modularity.

## Overview

CMEF is a Metasploit-like framework designed from the ground up with Rust's type safety and performance in mind. It provides a modular system for:

- **Exploits**: Attack vectors against vulnerable systems
- **Payloads**: Shellcode and agent generation
- **Listeners**: Connection handlers and communication channels
- **Agents**: Post-exploitation command execution

## Architecture

```
┌─────────────────────────────────────────────────────┐
│              CLI Interface (REPL)                   │
│  (Interactive commands and workflow management)     │
└────────────────┬────────────────────────────────────┘
                 │
┌────────────────▼────────────────────────────────────┐
│           Orchestrator/Executor                     │
│  (High-level workflow coordination)                 │
└────────────────┬────────────────────────────────────┘
                 │
        ┌────────┼────────┬────────────┐
        │        │        │            │
┌───────▼──┐ ┌───▼────┐ ┌─▼────────┐ ┌▼──────────┐
│ Exploits │ │Payloads│ │Listeners │ │ Agents   │
│ Registry │ │Registry│ │ Registry │ │ Registry │
└──────────┘ └────────┘ └──────────┘ └──────────┘
        │        │        │            │
        └────────┼────────┼────────────┘
                 │
        ┌────────▼────────────┐
        │  Plugin Registry    │
        │  (Core Traits)      │
        └─────────────────────┘
```

## Key Components

### Core Module (`core/`)
- **Traits**: Base trait definitions for plugins
  - `Exploit`: Execute attacks
  - `Payload`: Generate shellcode
  - `Listener`: Handle connections
  - `Agent`: Post-exploitation control
- **Registry**: Plugin management and discovery
- **Error Handling**: Comprehensive error types

### Plugins

#### Exploits (`exploits/`)
- **EternalBlue**: CVE-2017-0144 SMB vulnerability
- **SQL Injection**: Web database attacks
- **Service RCE**: Vulnerable service exploitation

#### Payloads (`payloads/`)
- **Reverse Shell**: Connects back to attacker
- **Bind Shell**: Waits for incoming connections
- **Meterpreter**: Advanced agent payload

#### Listeners (`listeners/`)
- **TCP Reverse**: Standard TCP handler
- **HTTP**: Web-based handlers

#### Agents (`agents/`)
- **Shell Agent**: Basic command execution
- **Windows CMD**: Windows command prompt
- **PowerShell**: Advanced Windows control

### Orchestrator (`orchestrator/`)
High-level workflow management:
- Session management
- Plugin coordination
- Full exploitation workflows
- Framework statistics

### CLI (`cli/`)
Interactive command-line interface with commands:
- `exploits` - List available exploits
- `payloads` - List available payloads
- `listeners` - List available listeners
- `agents` - List available agents
- `run` - Execute exploitation workflow
- `status` - Show framework statistics
- `sessions` - List active sessions

## Building the Project

```bash
cd /workspaces/MINE-CYBERSECURITY-PROJECTS
cargo build --release
```

## Running the Framework

```bash
cargo run --bin cmef
```

## Usage Examples

### Interactive Mode
```
cmef> exploits
[*] Registered Exploits:
    exploit/eternalblue - Exploits CVE-2017-0144 - SMB vulnerability in Windows
    exploit/sqli - Generic SQL injection attack vector
    exploit/service_rce - Remote code execution via vulnerable service

cmef> payloads
[*] Registered Payloads:
    payload/reverse_shell - Generic reverse shell payload that connects back to attacker
    payload/bind_shell - Shell that binds to a port and waits for incoming connections
    payload/meterpreter - Advanced agent payload with command handling

cmef> run exploit/eternalblue 192.168.1.100
[*] Running exploit: exploit/eternalblue
[*] Target: 192.168.1.100
[+] Exploit execution result:
    Success: true
    Message: Successfully exploited 192.168.1.100
    Session Token: 550e8400-e29b-41d4-a716-446655440000

cmef> status
[*] Framework Status:
    Exploits:  3
    Payloads:  3
    Listeners: 2
    Agents:    3
    Sessions:  1
```

## Programmatic Usage

```rust
use cmef::{PluginRegistry, Orchestrator};
use cmef::exploits::EternalBlueExploit;
use serde_json::json;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let registry = Arc::new(PluginRegistry::new());
    
    // Register plugins
    registry.register_exploit(
        "exploit/eternalblue".into(),
        EternalBlueExploit::new(),
    ).unwrap();
    
    // Create orchestrator
    let orchestrator = Arc::new(Orchestrator::new(registry));
    
    // Execute exploit
    let config = json!({
        "target": "192.168.1.100",
        "payload": "reverse_shell"
    });
    
    let result = orchestrator.run_exploit(
        "exploit/eternalblue",
        "192.168.1.100",
        &config
    ).await;
    
    match result {
        Ok((exploit_result, _session)) => {
            println!("Success: {}", exploit_result.success);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
        }
    }
}
```

## Plugin Development

### Creating a Custom Exploit

```rust
use cmef::core::*;
use async_trait::async_trait;
use serde_json::json;
use std::sync::Arc;

pub struct MyExploit {
    metadata: PluginMetadata,
}

impl MyExploit {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "exploit/myexploit".to_string(),
                name: "My Custom Exploit".to_string(),
                version: "1.0.0".to_string(),
                author: "Your Name".to_string(),
                description: "Description of your exploit".to_string(),
                tags: vec!["custom".to_string()],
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
        // Validate configuration
        Ok(())
    }

    async fn execute(
        &self,
        target: &str,
        config: &Value,
        context: &mut SessionContext,
    ) -> FrameworkResult<ExploitResult> {
        // Execute exploit
        Ok(ExploitResult {
            success: true,
            message: "Exploit successful".to_string(),
            data: Some(json!({"target": target})),
            session_token: Some(uuid::Uuid::new_v4().to_string()),
        })
    }
}
```

## Design Principles

### 1. Type Safety
- Strong types prevent entire classes of bugs
- Trait system ensures compile-time guarantees
- No null pointer dereferences

### 2. Modularity
- Clear separation of concerns
- Each component is independently testable
- Easy to extend with new plugins

### 3. Safety
- No unsafe code in core framework
- Proper error handling with Result types
- Resource cleanup via RAII patterns

### 4. Performance
- Async/await throughout
- Zero-copy where possible
- Efficient memory management

### 5. Extensibility
- Plugin trait system
- Registry for dynamic plugin loading
- Builder patterns for configuration

## Safety Considerations

This framework is intended for **educational and authorized testing purposes only**. Users are responsible for:

- Only testing systems they own or have permission to test
- Complying with all applicable laws and regulations
- Understanding the ethical implications of security tools
- Using the framework responsibly and morally

## Testing

Run the test suite:

```bash
cargo test
```

Run specific tests:

```bash
cargo test orchestrator::tests
cargo test exploits::tests
```

## Project Structure

```
cmef/
├── src/
│   ├── lib.rs              # Library root
│   ├── core/               # Core traits and types
│   │   ├── mod.rs
│   │   ├── traits.rs       # Plugin traits
│   │   └── registry.rs     # Plugin registry
│   ├── exploits/           # Exploit modules
│   ├── payloads/           # Payload generators
│   ├── listeners/          # Connection handlers
│   ├── agents/             # Post-exploitation agents
│   ├── orchestrator/       # Workflow orchestration
│   ├── cli/                # Interactive CLI
│   └── bin/
│       └── main.rs         # Application entrypoint
├── Cargo.toml              # Project manifest
└── README.md               # This file
```

## Future Enhancements

- [ ] Plugin dynamic loading from external libraries
- [ ] Multi-threaded exploit execution
- [ ] Database session persistence
- [ ] Web-based dashboard
- [ ] Encryption for session communication
- [ ] Advanced post-exploitation modules
- [ ] Integration with exploit databases (CVE lookup)
- [ ] Staged payload support
- [ ] Polymorphic payload encoding
- [ ] Real shellcode generation

## License

See LICENSE file for details.

## Contributing

This is an educational project. Contributions should focus on:
- Educational value
- Code quality and safety
- Documentation
- Test coverage
- Architecture improvements

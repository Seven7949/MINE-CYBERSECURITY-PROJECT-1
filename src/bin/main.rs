//! CMEF - Custom Modular Exploitation Framework
//! Interactive command-line interface

use cmef::{PluginRegistry, Orchestrator};
use cmef::exploits::*;
use cmef::payloads::*;
use cmef::listeners::*;
use cmef::agents::*;
use cmef::CLI;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::Builder::from_default_env()
        .format_timestamp_millis()
        .init();

    // Create and populate plugin registry
    let registry = Arc::new(PluginRegistry::new());

    // Register exploits
    registry.register_exploit(
        "exploit/eternalblue".to_string(),
        EternalBlueExploit::new(),
    )?;
    registry.register_exploit(
        "exploit/sqli".to_string(),
        SqlInjectionExploit::new(),
    )?;
    registry.register_exploit(
        "exploit/service_rce".to_string(),
        ServiceRceExploit::new(),
    )?;

    // Register payloads
    registry.register_payload(
        "payload/reverse_shell".to_string(),
        ReverseShellPayload::new(),
    )?;
    registry.register_payload(
        "payload/bind_shell".to_string(),
        BindShellPayload::new(),
    )?;
    registry.register_payload(
        "payload/meterpreter".to_string(),
        MeterpreterPayload::new(),
    )?;

    // Register listeners
    registry.register_listener(
        "listener/tcp_reverse".to_string(),
        TcpReverseListener::new(),
    )?;
    registry.register_listener(
        "listener/http".to_string(),
        HttpListener::new(),
    )?;

    // Register agents
    registry.register_agent(
        "agent/shell".to_string(),
        ShellAgent::new(),
    )?;
    registry.register_agent(
        "agent/windows_cmd".to_string(),
        WindowsCmdAgent::new(),
    )?;
    registry.register_agent(
        "agent/powershell".to_string(),
        PowerShellAgent::new(),
    )?;

    // Create orchestrator
    let orchestrator = Arc::new(Orchestrator::new(registry.clone()));

    // Run CLI
    let cli = CLI::new(orchestrator, registry);
    cli.run().await?;

    Ok(())
}

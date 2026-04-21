//! Interactive CLI for CMEF framework

use std::io::{self, BufRead};
use std::sync::Arc;
use serde_json::{json, Value};
use crate::core::PluginRegistry;
use crate::orchestrator::Orchestrator;

pub struct CLI {
    pub orchestrator: Arc<Orchestrator>,
    pub registry: Arc<PluginRegistry>,
}

impl CLI {
    pub fn new(orchestrator: Arc<Orchestrator>, registry: Arc<PluginRegistry>) -> Self {
        Self { orchestrator, registry }
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n╔════════════════════════════════════════════════════╗");
        println!("║   Custom Modular Exploitation Framework (CMEF)     ║");
        println!("║         Rust-based Metasploit-lite                 ║");
        println!("╚════════════════════════════════════════════════════╝");
        println!("\nType 'help' for available commands.\n");

        let stdin = io::stdin();
        let reader = stdin.lock();
        let mut lines = reader.lines();

        loop {
            print!("cmef> ");
            io::Write::flush(&mut io::stdout())?;

            if let Some(Ok(line)) = lines.next() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                match self.handle_command(trimmed).await {
                    Ok(should_exit) if should_exit => break,
                    Ok(_) => {}
                    Err(e) => eprintln!("[!] Error: {}", e),
                }
            }
        }

        Ok(())
    }

    async fn handle_command(&self, cmd: &str) -> Result<bool, String> {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(false);
        }

        match parts[0] {
            "help" => self.cmd_help(),
            "exploits" => self.cmd_list_exploits().await,
            "payloads" => self.cmd_list_payloads().await,
            "listeners" => self.cmd_list_listeners().await,
            "agents" => self.cmd_list_agents().await,
            "info" => self.cmd_info(&parts[1..]).await,
            "run" => self.cmd_run(&parts[1..]).await,
            "status" => self.cmd_status().await,
            "sessions" => self.cmd_sessions().await,
            "clear" => {
                println!("\x1B[2J\x1B[1;1H");
                Ok(false)
            }
            "exit" | "quit" => {
                println!("Goodbye!");
                Ok(true)
            }
            _ => Err(format!("Unknown command: '{}'. Type 'help' for available commands.", parts[0])),
        }
    }

    fn cmd_help(&self) -> Result<bool, String> {
        println!("\n[*] Available Commands:");
        println!("    help             - Show this help message");
        println!("    exploits         - List all available exploits");
        println!("    payloads         - List all available payloads");
        println!("    listeners        - List all available listeners");
        println!("    agents           - List all available agents");
        println!("    info <plugin>    - Get detailed info about a plugin");
        println!("    run <exploit>    - Run an exploitation workflow");
        println!("    status           - Show framework status");
        println!("    sessions         - List active sessions");
        println!("    clear            - Clear screen");
        println!("    exit             - Exit framework\n");
        Ok(false)
    }

    async fn cmd_list_exploits(&self) -> Result<bool, String> {
        let exploits = self.registry.list_exploits();
        if exploits.is_empty() {
            println!("[*] No exploits registered");
        } else {
            println!("\n[*] Registered Exploits:");
            for exploit in exploits {
                println!("    {} - {}", exploit.id, exploit.description);
            }
            println!();
        }
        Ok(false)
    }

    async fn cmd_list_payloads(&self) -> Result<bool, String> {
        let payloads = self.registry.list_payloads();
        if payloads.is_empty() {
            println!("[*] No payloads registered");
        } else {
            println!("\n[*] Registered Payloads:");
            for payload in payloads {
                println!("    {} - {}", payload.id, payload.description);
            }
            println!();
        }
        Ok(false)
    }

    async fn cmd_list_listeners(&self) -> Result<bool, String> {
        let listeners = self.registry.list_listeners();
        if listeners.is_empty() {
            println!("[*] No listeners registered");
        } else {
            println!("\n[*] Registered Listeners:");
            for listener in listeners {
                println!("    {} - {}", listener.id, listener.description);
            }
            println!();
        }
        Ok(false)
    }

    async fn cmd_list_agents(&self) -> Result<bool, String> {
        let agents = self.registry.list_agents();
        if agents.is_empty() {
            println!("[*] No agents registered");
        } else {
            println!("\n[*] Registered Agents:");
            for agent in agents {
                println!("    {} - {}", agent.id, agent.description);
            }
            println!();
        }
        Ok(false)
    }

    async fn cmd_info(&self, args: &[&str]) -> Result<bool, String> {
        if args.is_empty() {
            return Err("Usage: info <plugin_id>".to_string());
        }

        let plugin_id = args[0];
        println!("\n[*] Plugin Information:");

        // Try to get from registry (would need to implement this)
        println!("    ID: {}", plugin_id);
        println!("    Status: Plugin details coming soon\n");

        Ok(false)
    }

    async fn cmd_run(&self, args: &[&str]) -> Result<bool, String> {
        if args.is_empty() {
            return Err("Usage: run <exploit_id> [target] [options_json]".to_string());
        }

        let exploit_id = args[0];
        let target = if args.len() > 1 { args[1] } else { "127.0.0.1" };

        println!("\n[*] Running exploit: {}", exploit_id);
        println!("[*] Target: {}", target);

        let config = json!({
            "target": target,
            "payload": "reverse_shell"
        });

        match self.orchestrator.run_exploit(exploit_id, target, &config).await {
            Ok((result, _)) => {
                println!("[+] Exploit execution result:");
                println!("    Success: {}", result.success);
                println!("    Message: {}", result.message);
                if let Some(token) = result.session_token {
                    println!("    Session Token: {}", token);
                }
            }
            Err(e) => {
                return Err(format!("Failed to run exploit: {}", e));
            }
        }
        println!();
        Ok(false)
    }

    async fn cmd_status(&self) -> Result<bool, String> {
        match self.orchestrator.get_stats().await {
            Ok(stats) => {
                println!("\n[*] Framework Status:");
                println!("    Exploits:  {}", stats["exploits"]);
                println!("    Payloads:  {}", stats["payloads"]);
                println!("    Listeners: {}", stats["listeners"]);
                println!("    Agents:    {}", stats["agents"]);
                println!("    Sessions:  {}\n", stats["active_sessions"]);
            }
            Err(e) => {
                return Err(format!("Failed to get status: {}", e));
            }
        }
        Ok(false)
    }

    async fn cmd_sessions(&self) -> Result<bool, String> {
        match self.orchestrator.list_sessions().await {
            Ok(sessions) => {
                if sessions.is_empty() {
                    println!("[*] No active sessions");
                } else {
                    println!("\n[*] Active Sessions:");
                    for session in sessions {
                        println!("    ID: {}", session.session_id);
                        println!("    Metadata items: {}", session.metadata.len());
                    }
                    println!();
                }
            }
            Err(e) => {
                return Err(format!("Failed to list sessions: {}", e));
            }
        }
        Ok(false)
    }
}

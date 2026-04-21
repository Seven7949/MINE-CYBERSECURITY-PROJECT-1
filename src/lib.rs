//! Custom Modular Exploitation Framework (CMEF)
//! 
//! A pluggable, modular exploitation framework built in Rust with focus on:
//! - Clean architecture
//! - Safety and type-safety
//! - Modularity and extensibility
//! - Performance
//!
//! # Architecture
//!
//! The framework is organized into several key components:
//!
//! - **Core**: Trait definitions and error types
//! - **Registry**: Plugin management system
//! - **Exploits**: Exploitation modules
//! - **Payloads**: Shellcode/payload generation
//! - **Listeners**: Connection handlers
//! - **Agents**: Post-exploitation handlers
//! - **Orchestrator**: High-level workflow management
//! - **CLI**: Interactive command interface

pub mod core;
pub mod exploits;
pub mod payloads;
pub mod listeners;
pub mod agents;
pub mod orchestrator;
pub mod cli;

// Re-export key types
pub use core::{
    Exploit, Payload, Listener, Agent, PluginMetadata, PluginRegistry, FrameworkError, 
    FrameworkResult, SessionContext,
};
pub use orchestrator::Orchestrator;
pub use cli::CLI;

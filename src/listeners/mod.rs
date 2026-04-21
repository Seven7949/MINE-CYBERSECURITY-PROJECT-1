//! Listener implementations - handlers for incoming connections

use crate::core::{
    Listener, ListenerStatus, PluginMetadata, FrameworkResult, SessionContext, FrameworkError,
};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use parking_lot::Mutex;

/// TCP reverse shell listener
pub struct TcpReverseListener {
    metadata: PluginMetadata,
    is_running: Arc<AtomicBool>,
    connected_sessions: Arc<AtomicUsize>,
    address: Arc<Mutex<String>>,
    port: Arc<Mutex<u16>>,
}

impl TcpReverseListener {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "listener/tcp_reverse".to_string(),
                name: "TCP Reverse Listener".to_string(),
                version: "1.0.0".to_string(),
                author: "CMEF".to_string(),
                description: "Listens for reverse shell connections over TCP".to_string(),
                tags: vec!["listener".to_string(), "tcp".to_string(), "reverse".to_string()],
            },
            is_running: Arc::new(AtomicBool::new(false)),
            connected_sessions: Arc::new(AtomicUsize::new(0)),
            address: Arc::new(Mutex::new("0.0.0.0".to_string())),
            port: Arc::new(Mutex::new(4444)),
        })
    }
}

#[async_trait]
impl Listener for TcpReverseListener {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn start(&mut self, config: &Value, _context: &SessionContext) -> FrameworkResult<()> {
        if self.is_running.load(Ordering::Relaxed) {
            return Err(FrameworkError::ExecutionError(
                "Listener already running".to_string(),
            ));
        }

        let obj = config.as_object().ok_or_else(|| {
            FrameworkError::InvalidConfiguration("Config must be an object".to_string())
        })?;

        let address = obj
            .get("address")
            .and_then(|v| v.as_str())
            .unwrap_or("0.0.0.0")
            .to_string();

        let port = obj
            .get("port")
            .and_then(|v| v.as_u64())
            .unwrap_or(4444) as u16;

        *self.address.lock() = address.clone();
        *self.port.lock() = port;

        self.is_running.store(true, Ordering::Relaxed);

        log::info!("TCP Listener started on {}:{}", address, port);
        Ok(())
    }

    async fn stop(&mut self) -> FrameworkResult<()> {
        self.is_running.store(false, Ordering::Relaxed);
        self.connected_sessions.store(0, Ordering::Relaxed);
        log::info!("TCP Listener stopped");
        Ok(())
    }

    async fn handle_connection(&self, data: &[u8]) -> FrameworkResult<Vec<u8>> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err(FrameworkError::ExecutionError(
                "Listener not running".to_string(),
            ));
        }

        self.connected_sessions.fetch_add(1, Ordering::Relaxed);

        // Echo back the data (in real implementation, handle actual shell interaction)
        let response = format!("Connected: {} bytes received\n", data.len());
        Ok(response.into_bytes())
    }

    fn status(&self) -> ListenerStatus {
        ListenerStatus {
            is_running: self.is_running.load(Ordering::Relaxed),
            connected_sessions: self.connected_sessions.load(Ordering::Relaxed),
            address: self.address.lock().clone(),
            port: *self.port.lock(),
        }
    }
}

/// HTTP listener for web-based shells
pub struct HttpListener {
    metadata: PluginMetadata,
    is_running: Arc<AtomicBool>,
    connected_sessions: Arc<AtomicUsize>,
    address: Arc<Mutex<String>>,
    port: Arc<Mutex<u16>>,
}

impl HttpListener {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            metadata: PluginMetadata {
                id: "listener/http".to_string(),
                name: "HTTP Listener".to_string(),
                version: "1.0.0".to_string(),
                author: "CMEF".to_string(),
                description: "HTTP server for web shells and reverse HTTP connections".to_string(),
                tags: vec!["listener".to_string(), "http".to_string(), "web".to_string()],
            },
            is_running: Arc::new(AtomicBool::new(false)),
            connected_sessions: Arc::new(AtomicUsize::new(0)),
            address: Arc::new(Mutex::new("0.0.0.0".to_string())),
            port: Arc::new(Mutex::new(8080)),
        })
    }
}

#[async_trait]
impl Listener for HttpListener {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn start(&mut self, config: &Value, _context: &SessionContext) -> FrameworkResult<()> {
        if self.is_running.load(Ordering::Relaxed) {
            return Err(FrameworkError::ExecutionError(
                "Listener already running".to_string(),
            ));
        }

        let obj = config.as_object().ok_or_else(|| {
            FrameworkError::InvalidConfiguration("Config must be an object".to_string())
        })?;

        let address = obj
            .get("address")
            .and_then(|v| v.as_str())
            .unwrap_or("0.0.0.0")
            .to_string();

        let port = obj
            .get("port")
            .and_then(|v| v.as_u64())
            .unwrap_or(8080) as u16;

        *self.address.lock() = address.clone();
        *self.port.lock() = port;

        self.is_running.store(true, Ordering::Relaxed);

        log::info!("HTTP Listener started on {}:{}", address, port);
        Ok(())
    }

    async fn stop(&mut self) -> FrameworkResult<()> {
        self.is_running.store(false, Ordering::Relaxed);
        log::info!("HTTP Listener stopped");
        Ok(())
    }

    async fn handle_connection(&self, data: &[u8]) -> FrameworkResult<Vec<u8>> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err(FrameworkError::ExecutionError(
                "Listener not running".to_string(),
            ));
        }

        self.connected_sessions.fetch_add(1, Ordering::Relaxed);

        let http_response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\nOK",
            data.len()
        );
        Ok(http_response.into_bytes())
    }

    fn status(&self) -> ListenerStatus {
        ListenerStatus {
            is_running: self.is_running.load(Ordering::Relaxed),
            connected_sessions: self.connected_sessions.load(Ordering::Relaxed),
            address: self.address.lock().clone(),
            port: *self.port.lock(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tcp_listener_creation() {
        let mut listener = TcpReverseListener::new();
        let config = serde_json::json!({
            "address": "127.0.0.1",
            "port": 5555
        });
        let context = SessionContext::new();
        
        assert!(listener.start(&config, &context).await.is_ok());
        let status = listener.status();
        assert!(status.is_running);
        assert_eq!(status.port, 5555);
        
        listener.stop().await.ok();
    }
}

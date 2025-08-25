//! Connector system for external service integration
//! 
//! Connectors provide a way to connect workflows to external services like databases,
//! APIs, and other systems. They encapsulate connection details and credentials.

use crate::error::{WorkflowError, WorkflowResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Trait that all connectors must implement
#[async_trait::async_trait]
pub trait Connector: Send + Sync + fmt::Debug {
    /// Get the connector type identifier
    fn connector_type(&self) -> &str;
    
    /// Get the connector name/identifier
    fn name(&self) -> &str;
    
    /// Test the connection to the external service
    async fn test_connection(&self) -> WorkflowResult<()>;
    
    /// Get connector configuration as JSON for serialization
    fn to_config(&self) -> serde_json::Value;
    
    /// Clone the connector (for trait object compatibility)
    fn clone_connector(&self) -> Box<dyn Connector>;
}

/// Database connection configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub ssl_mode: Option<String>,
    pub connection_timeout: Option<u64>,
    pub max_connections: Option<u32>,
}

/// Database connector for SQL databases
#[derive(Debug, Clone)]
pub struct DatabaseConnector {
    pub name: String,
    pub database_type: String, // "postgresql", "mysql", "sqlite", etc.
    pub config: DatabaseConfig,
}

#[async_trait::async_trait]
impl Connector for DatabaseConnector {
    fn connector_type(&self) -> &str {
        "database"
    }
    
    fn name(&self) -> &str {
        &self.name
    }
    
    async fn test_connection(&self) -> WorkflowResult<()> {
        // In a real implementation, this would attempt to connect to the database
        // For now, we'll just validate the configuration
        if self.config.host.is_empty() {
            return Err(WorkflowError::ConnectorError(
                format!("Database connector '{}': host cannot be empty", self.name)
            ));
        }
        
        if self.config.database.is_empty() {
            return Err(WorkflowError::ConnectorError(
                format!("Database connector '{}': database name cannot be empty", self.name)
            ));
        }
        
        if self.config.username.is_empty() {
            return Err(WorkflowError::ConnectorError(
                format!("Database connector '{}': username cannot be empty", self.name)
            ));
        }
        
        // Simulate connection test
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        
        Ok(())
    }
    
    fn to_config(&self) -> serde_json::Value {
        serde_json::json!({
            "type": self.connector_type(),
            "name": self.name,
            "database_type": self.database_type,
            "config": {
                "host": self.config.host,
                "port": self.config.port,
                "database": self.config.database,
                "username": self.config.username,
                // Note: password is not included in serialization for security
                "ssl_mode": self.config.ssl_mode,
                "connection_timeout": self.config.connection_timeout,
                "max_connections": self.config.max_connections
            }
        })
    }
    
    fn clone_connector(&self) -> Box<dyn Connector> {
        Box::new(self.clone())
    }
}

impl DatabaseConnector {
    /// Create a new database connector
    pub fn new(
        name: impl Into<String>,
        database_type: impl Into<String>,
        config: DatabaseConfig,
    ) -> Self {
        Self {
            name: name.into(),
            database_type: database_type.into(),
            config,
        }
    }
    
    /// Create a PostgreSQL connector
    pub fn postgresql(
        name: impl Into<String>,
        host: impl Into<String>,
        port: u16,
        database: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self::new(
            name,
            "postgresql",
            DatabaseConfig {
                host: host.into(),
                port,
                database: database.into(),
                username: username.into(),
                password: password.into(),
                ssl_mode: Some("prefer".to_string()),
                connection_timeout: Some(30),
                max_connections: Some(10),
            },
        )
    }
    
    /// Get the connection string for this database
    pub fn connection_string(&self) -> String {
        match self.database_type.as_str() {
            "postgresql" => {
                format!(
                    "postgresql://{}:{}@{}:{}/{}",
                    self.config.username,
                    self.config.password,
                    self.config.host,
                    self.config.port,
                    self.config.database
                )
            }
            "mysql" => {
                format!(
                    "mysql://{}:{}@{}:{}/{}",
                    self.config.username,
                    self.config.password,
                    self.config.host,
                    self.config.port,
                    self.config.database
                )
            }
            _ => {
                format!(
                    "{}://{}:{}@{}:{}/{}",
                    self.database_type,
                    self.config.username,
                    self.config.password,
                    self.config.host,
                    self.config.port,
                    self.config.database
                )
            }
        }
    }
}

/// API credentials and configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub bearer_token: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub headers: HashMap<String, String>,
    pub timeout: Option<u64>,
    pub retry_attempts: Option<u32>,
}

/// API connector for REST APIs and web services
#[derive(Debug, Clone)]
pub struct ApiConnector {
    pub name: String,
    pub service_type: String, // "rest", "graphql", "grpc", etc.
    pub config: ApiConfig,
}

#[async_trait::async_trait]
impl Connector for ApiConnector {
    fn connector_type(&self) -> &str {
        "api"
    }
    
    fn name(&self) -> &str {
        &self.name
    }
    
    async fn test_connection(&self) -> WorkflowResult<()> {
        // In a real implementation, this would make a test HTTP request
        // For now, we'll just validate the configuration
        if self.config.base_url.is_empty() {
            return Err(WorkflowError::ConnectorError(
                format!("API connector '{}': base_url cannot be empty", self.name)
            ));
        }
        
        // Validate URL format
        if !self.config.base_url.starts_with("http://") && !self.config.base_url.starts_with("https://") {
            return Err(WorkflowError::ConnectorError(
                format!("API connector '{}': base_url must start with http:// or https://", self.name)
            ));
        }
        
        // Simulate connection test
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        
        Ok(())
    }
    
    fn to_config(&self) -> serde_json::Value {
        serde_json::json!({
            "type": self.connector_type(),
            "name": self.name,
            "service_type": self.service_type,
            "config": {
                "base_url": self.config.base_url,
                // Note: sensitive credentials are not included in serialization
                "headers": self.config.headers,
                "timeout": self.config.timeout,
                "retry_attempts": self.config.retry_attempts
            }
        })
    }
    
    fn clone_connector(&self) -> Box<dyn Connector> {
        Box::new(self.clone())
    }
}

impl ApiConnector {
    /// Create a new API connector
    pub fn new(
        name: impl Into<String>,
        service_type: impl Into<String>,
        config: ApiConfig,
    ) -> Self {
        Self {
            name: name.into(),
            service_type: service_type.into(),
            config,
        }
    }
    
    /// Create a REST API connector with API key authentication
    pub fn rest_api_key(
        name: impl Into<String>,
        base_url: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(
            name,
            "rest",
            ApiConfig {
                base_url: base_url.into(),
                api_key: Some(api_key.into()),
                bearer_token: None,
                username: None,
                password: None,
                headers: HashMap::new(),
                timeout: Some(30),
                retry_attempts: Some(3),
            },
        )
    }
    
    /// Create a REST API connector with bearer token authentication
    pub fn rest_bearer_token(
        name: impl Into<String>,
        base_url: impl Into<String>,
        bearer_token: impl Into<String>,
    ) -> Self {
        Self::new(
            name,
            "rest",
            ApiConfig {
                base_url: base_url.into(),
                api_key: None,
                bearer_token: Some(bearer_token.into()),
                username: None,
                password: None,
                headers: HashMap::new(),
                timeout: Some(30),
                retry_attempts: Some(3),
            },
        )
    }
    
    /// Get authorization header for this API connector
    pub fn auth_header(&self) -> Option<(String, String)> {
        if let Some(ref token) = self.config.bearer_token {
            Some(("Authorization".to_string(), format!("Bearer {}", token)))
        } else if let Some(ref api_key) = self.config.api_key {
            Some(("X-API-Key".to_string(), api_key.clone()))
        } else {
            None
        }
    }
}

/// Manager for all connectors in a workflow
#[derive(Debug, Clone)]
pub struct ConnectorManager {
    connectors: HashMap<String, Box<dyn Connector>>,
}

impl ConnectorManager {
    /// Create a new connector manager
    pub fn new() -> Self {
        Self {
            connectors: HashMap::new(),
        }
    }
    
    /// Add a connector to the manager
    pub fn add_connector(&mut self, connector: Box<dyn Connector>) -> WorkflowResult<()> {
        let name = connector.name().to_string();
        
        if self.connectors.contains_key(&name) {
            return Err(WorkflowError::ConnectorError(
                format!("Connector with name '{}' already exists", name)
            ));
        }
        
        self.connectors.insert(name, connector);
        Ok(())
    }
    
    /// Get a connector by name
    pub fn get_connector(&self, name: &str) -> Option<&dyn Connector> {
        self.connectors.get(name).map(|c| c.as_ref())
    }
    
    /// Remove a connector
    pub fn remove_connector(&mut self, name: &str) -> Option<Box<dyn Connector>> {
        self.connectors.remove(name)
    }
    
    /// List all connector names
    pub fn list_connectors(&self) -> Vec<String> {
        self.connectors.keys().cloned().collect()
    }
    
    /// Test all connections
    pub async fn test_all_connections(&self) -> WorkflowResult<()> {
        for (name, connector) in &self.connectors {
            connector.test_connection().await
                .map_err(|e| WorkflowError::ConnectorError(
                    format!("Connection test failed for '{}': {}", name, e)
                ))?;
        }
        Ok(())
    }
    
    /// Get configuration for all connectors (for serialization)
    pub fn to_config(&self) -> serde_json::Value {
        let configs: HashMap<String, serde_json::Value> = self.connectors
            .iter()
            .map(|(name, connector)| (name.clone(), connector.to_config()))
            .collect();
        
        serde_json::json!({
            "connectors": configs
        })
    }
}

impl Default for ConnectorManager {
    fn default() -> Self {
        Self::new()
    }
}

// Implement Clone for trait objects
impl Clone for Box<dyn Connector> {
    fn clone(&self) -> Self {
        self.clone_connector()
    }
}

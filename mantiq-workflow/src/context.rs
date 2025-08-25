//! Workflow execution context and data management

use crate::error::{WorkflowError, WorkflowResult};
use crate::connector::{Connector, ConnectorManager};
use mantiq_models::{Model, FieldType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Represents a value that can be stored in the workflow context
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContextValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Uuid(Uuid),
    DateTime(chrono::DateTime<chrono::Utc>),
    Json(serde_json::Value),
    Array(Vec<ContextValue>),
    Model(serde_json::Value), // Model instance data
    Null,
}

impl ContextValue {
    /// Check if this value matches the expected field type
    pub fn matches_type(&self, field_type: &FieldType) -> bool {
        match (self, field_type) {
            (ContextValue::String(_), FieldType::String) => true,
            (ContextValue::Integer(_), FieldType::Integer) => true,
            (ContextValue::Float(_), FieldType::Float) => true,
            (ContextValue::Boolean(_), FieldType::Boolean) => true,
            (ContextValue::Uuid(_), FieldType::Uuid) => true,
            (ContextValue::DateTime(_), FieldType::DateTime) => true,
            (ContextValue::Json(_), FieldType::Json) => true,
            (ContextValue::Array(_), FieldType::Array(_)) => true,
            (ContextValue::Model(_), _) => true, // Models can be used as any type
            (ContextValue::Null, FieldType::Optional(_)) => true,
            (value, FieldType::Optional(inner)) => value.matches_type(inner),
            _ => false,
        }
    }

    /// Convert to JSON value
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            ContextValue::String(s) => serde_json::Value::String(s.clone()),
            ContextValue::Integer(i) => serde_json::Value::Number((*i).into()),
            ContextValue::Float(f) => serde_json::Number::from_f64(*f)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null),
            ContextValue::Boolean(b) => serde_json::Value::Bool(*b),
            ContextValue::Uuid(u) => serde_json::Value::String(u.to_string()),
            ContextValue::DateTime(dt) => serde_json::Value::String(dt.to_rfc3339()),
            ContextValue::Json(j) => j.clone(),
            ContextValue::Array(arr) => {
                serde_json::Value::Array(arr.iter().map(|v| v.to_json()).collect())
            }
            ContextValue::Model(m) => m.clone(),
            ContextValue::Null => serde_json::Value::Null,
        }
    }

    /// Create from JSON value
    pub fn from_json(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::String(s) => {
                // Try to parse as UUID first
                if let Ok(uuid) = Uuid::parse_str(&s) {
                    ContextValue::Uuid(uuid)
                } else if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s) {
                    ContextValue::DateTime(dt.with_timezone(&chrono::Utc))
                } else {
                    ContextValue::String(s)
                }
            }
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    ContextValue::Integer(i)
                } else if let Some(f) = n.as_f64() {
                    ContextValue::Float(f)
                } else {
                    ContextValue::Null
                }
            }
            serde_json::Value::Bool(b) => ContextValue::Boolean(b),
            serde_json::Value::Array(arr) => {
                ContextValue::Array(arr.into_iter().map(ContextValue::from_json).collect())
            }
            serde_json::Value::Object(_) => ContextValue::Model(value),
            serde_json::Value::Null => ContextValue::Null,
        }
    }
}

/// Workflow execution context that holds variables and data
#[derive(Debug, Clone)]
pub struct WorkflowContext {
    /// Variables stored in the context
    pub variables: HashMap<String, ContextValue>,
    /// Models available in the context
    pub models: HashMap<String, Model>,
    /// Execution metadata
    pub metadata: HashMap<String, serde_json::Value>,
    /// Connectors for external services
    pub connectors: ConnectorManager,
}

impl WorkflowContext {
    /// Create a new empty context
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            models: HashMap::new(),
            metadata: HashMap::new(),
            connectors: ConnectorManager::new(),
        }
    }

    /// Set a variable in the context
    pub fn set_variable(&mut self, name: impl Into<String>, value: ContextValue) {
        self.variables.insert(name.into(), value);
    }

    /// Get a variable from the context
    pub fn get_variable(&self, name: &str) -> Option<&ContextValue> {
        self.variables.get(name)
    }

    /// Remove a variable from the context
    pub fn remove_variable(&mut self, name: &str) -> Option<ContextValue> {
        self.variables.remove(name)
    }

    /// Add a model definition to the context
    pub fn add_model(&mut self, model: Model) {
        self.models.insert(model.name.clone(), model);
    }

    /// Get a model definition from the context
    pub fn get_model(&self, name: &str) -> Option<&Model> {
        self.models.get(name)
    }

    /// Set metadata
    pub fn set_metadata(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.metadata.insert(key.into(), value);
    }

    /// Get metadata
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Add a connector to the context
    pub fn add_connector(&mut self, connector: Box<dyn Connector>) -> WorkflowResult<()> {
        self.connectors.add_connector(connector)
    }

    /// Get a connector by name
    pub fn get_connector(&self, name: &str) -> Option<&dyn Connector> {
        self.connectors.get_connector(name)
    }

    /// Remove a connector
    pub fn remove_connector(&mut self, name: &str) -> Option<Box<dyn Connector>> {
        self.connectors.remove_connector(name)
    }

    /// List all connector names
    pub fn list_connectors(&self) -> Vec<String> {
        self.connectors.list_connectors()
    }

    /// Test all connector connections
    pub async fn test_all_connections(&self) -> WorkflowResult<()> {
        self.connectors.test_all_connections().await
    }

    /// Merge another context into this one
    pub fn merge(&mut self, other: WorkflowContext) {
        self.variables.extend(other.variables);
        self.models.extend(other.models);
        self.metadata.extend(other.metadata);
        // Note: Connectors are not merged to avoid conflicts
        // Users should explicitly manage connectors
    }

    /// Create a child context (copy of current context)
    pub fn child(&self) -> Self {
        self.clone()
    }

    /// Validate that a variable exists and matches the expected type
    pub fn validate_variable(&self, name: &str, expected_type: &FieldType) -> WorkflowResult<()> {
        let value = self.get_variable(name)
            .ok_or_else(|| WorkflowError::MissingInput(name.to_string()))?;

        if !value.matches_type(expected_type) {
            return Err(WorkflowError::TypeMismatch {
                expected: expected_type.to_string(),
                actual: format!("{:?}", value),
            });
        }

        Ok(())
    }
}

impl Default for WorkflowContext {
    fn default() -> Self {
        Self::new()
    }
}

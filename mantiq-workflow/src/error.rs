//! Error types for the workflow engine

use thiserror::Error;

/// Result type for workflow operations
pub type WorkflowResult<T> = Result<T, WorkflowError>;

/// Errors that can occur during workflow execution
#[derive(Error, Debug, Clone)]
pub enum WorkflowError {
    #[error("Workflow validation error: {0}")]
    ValidationError(String),
    
    #[error("Action execution error: {0}")]
    ActionError(String),
    
    #[error("Condition evaluation error: {0}")]
    ConditionError(String),
    
    #[error("Context error: {0}")]
    ContextError(String),
    
    #[error("Model error: {0}")]
    ModelError(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Runtime error: {0}")]
    RuntimeError(String),
    
    #[error("Block not found: {0}")]
    BlockNotFound(String),
    
    #[error("Invalid block type: expected {expected}, got {actual}")]
    InvalidBlockType { expected: String, actual: String },
    
    #[error("Missing required input: {0}")]
    MissingInput(String),
    
    #[error("Type mismatch: expected {expected}, got {actual}")]
    TypeMismatch { expected: String, actual: String },
    
    #[error("Connector error: {0}")]
    ConnectorError(String),
}

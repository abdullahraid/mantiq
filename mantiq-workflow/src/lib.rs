//! # Mantiq Workflow
//! 
//! A workflow engine for the Mantiq framework that allows creating and executing
//! workflows with actions, conditions, and loops using mantiq-models as the data layer.

pub mod workflow;
pub mod block;
pub mod action;
pub mod condition;
pub mod executor;
pub mod context;
pub mod error;
pub mod connector;

pub use workflow::{Workflow, WorkflowBuilder};
pub use block::{Block, BlockType};
pub use action::{Action, ActionResult, BuiltinAction, CustomAction, LogLevel, TransformType};
pub use condition::{Condition, ConditionResult};
pub use executor::{WorkflowExecutor, ExecutionResult};
pub use context::{WorkflowContext, ContextValue};
pub use error::{WorkflowError, WorkflowResult};
pub use connector::{Connector, ConnectorManager, DatabaseConnector, ApiConnector, DatabaseConfig, ApiConfig};

/// Re-export commonly used types from dependencies
pub use mantiq_models::{Model, Field, FieldType};
pub use serde::{Deserialize, Serialize};
pub use uuid::Uuid;
pub use chrono::{DateTime, Utc};

//! Core block types for workflow construction

use crate::action::Action;
use crate::condition::Condition;
use crate::error::{WorkflowError, WorkflowResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents different types of blocks in a workflow
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BlockType {
    /// Action block that performs an operation
    Action {
        action: Action,
        /// Next block to execute after this action
        next: Option<String>,
    },
    /// Condition block that branches based on a condition
    Condition {
        condition: Condition,
        /// Block to execute if condition is true
        on_true: Option<String>,
        /// Block to execute if condition is false
        on_false: Option<String>,
    },
    /// Loop block that repeats a set of blocks
    Loop {
        /// Condition to check for continuing the loop
        condition: Condition,
        /// First block to execute in the loop body
        body: Option<String>,
        /// Block to execute after the loop completes
        next: Option<String>,
        /// Maximum number of iterations (safety limit)
        max_iterations: Option<usize>,
    },
}

/// A block in the workflow
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    /// Unique identifier for this block
    pub id: String,
    /// Human-readable name for this block
    pub name: String,
    /// Description of what this block does
    pub description: Option<String>,
    /// The type and configuration of this block
    #[serde(flatten)]
    pub block_type: BlockType,
    /// Additional metadata for this block
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Block {
    /// Create a new action block
    pub fn action(
        id: impl Into<String>,
        name: impl Into<String>,
        action: Action,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            block_type: BlockType::Action { action, next: None },
            metadata: HashMap::new(),
        }
    }

    /// Create a new condition block
    pub fn condition(
        id: impl Into<String>,
        name: impl Into<String>,
        condition: Condition,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            block_type: BlockType::Condition {
                condition,
                on_true: None,
                on_false: None,
            },
            metadata: HashMap::new(),
        }
    }

    /// Create a new loop block
    pub fn loop_block(
        id: impl Into<String>,
        name: impl Into<String>,
        condition: Condition,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            block_type: BlockType::Loop {
                condition,
                body: None,
                next: None,
                max_iterations: Some(1000), // Default safety limit
            },
            metadata: HashMap::new(),
        }
    }

    /// Set the description for this block
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add metadata to this block
    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }

    /// Set the next block for action blocks
    pub fn with_next(mut self, next_id: impl Into<String>) -> WorkflowResult<Self> {
        match &mut self.block_type {
            BlockType::Action { next, .. } => {
                *next = Some(next_id.into());
                Ok(self)
            }
            BlockType::Loop { next, .. } => {
                *next = Some(next_id.into());
                Ok(self)
            }
            _ => Err(WorkflowError::InvalidBlockType {
                expected: "Action or Loop".to_string(),
                actual: "Condition".to_string(),
            }),
        }
    }

    /// Set the true branch for condition blocks
    pub fn with_on_true(mut self, true_id: impl Into<String>) -> WorkflowResult<Self> {
        match &mut self.block_type {
            BlockType::Condition { on_true, .. } => {
                *on_true = Some(true_id.into());
                Ok(self)
            }
            _ => Err(WorkflowError::InvalidBlockType {
                expected: "Condition".to_string(),
                actual: "Action or Loop".to_string(),
            }),
        }
    }

    /// Set the false branch for condition blocks
    pub fn with_on_false(mut self, false_id: impl Into<String>) -> WorkflowResult<Self> {
        match &mut self.block_type {
            BlockType::Condition { on_false, .. } => {
                *on_false = Some(false_id.into());
                Ok(self)
            }
            _ => Err(WorkflowError::InvalidBlockType {
                expected: "Condition".to_string(),
                actual: "Action or Loop".to_string(),
            }),
        }
    }

    /// Set the loop body for loop blocks
    pub fn with_body(mut self, body_id: impl Into<String>) -> WorkflowResult<Self> {
        match &mut self.block_type {
            BlockType::Loop { body, .. } => {
                *body = Some(body_id.into());
                Ok(self)
            }
            _ => Err(WorkflowError::InvalidBlockType {
                expected: "Loop".to_string(),
                actual: "Action or Condition".to_string(),
            }),
        }
    }

    /// Set the maximum iterations for loop blocks
    pub fn with_max_iterations(mut self, max_iter: usize) -> WorkflowResult<Self> {
        match &mut self.block_type {
            BlockType::Loop { max_iterations, .. } => {
                *max_iterations = Some(max_iter);
                Ok(self)
            }
            _ => Err(WorkflowError::InvalidBlockType {
                expected: "Loop".to_string(),
                actual: "Action or Condition".to_string(),
            }),
        }
    }

    /// Get the next block ID(s) that this block can transition to
    pub fn get_next_blocks(&self) -> Vec<Option<&String>> {
        match &self.block_type {
            BlockType::Action { next, .. } => vec![next.as_ref()],
            BlockType::Condition { on_true, on_false, .. } => {
                vec![on_true.as_ref(), on_false.as_ref()]
            }
            BlockType::Loop { body, next, .. } => {
                vec![body.as_ref(), next.as_ref()]
            }
        }
    }

    /// Validate this block
    pub fn validate(&self) -> WorkflowResult<()> {
        if self.id.is_empty() {
            return Err(WorkflowError::ValidationError("Block ID cannot be empty".to_string()));
        }

        if self.name.is_empty() {
            return Err(WorkflowError::ValidationError("Block name cannot be empty".to_string()));
        }

        // Validate based on block type
        match &self.block_type {
            BlockType::Action { action, .. } => {
                action.validate()?;
            }
            BlockType::Condition { condition, .. } => {
                condition.validate()?;
            }
            BlockType::Loop { condition, max_iterations, .. } => {
                condition.validate()?;
                if let Some(max_iter) = max_iterations {
                    if *max_iter == 0 {
                        return Err(WorkflowError::ValidationError(
                            "Loop max_iterations must be greater than 0".to_string()
                        ));
                    }
                }
            }
        }

        Ok(())
    }
}

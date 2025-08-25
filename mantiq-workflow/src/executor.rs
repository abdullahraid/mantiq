//! Workflow execution engine

use crate::action::{Action, ActionResult, CustomAction};
use crate::block::{Block, BlockType};
use crate::context::WorkflowContext;
use crate::error::{WorkflowError, WorkflowResult};
use crate::workflow::Workflow;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// Result of workflow execution
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    /// Unique identifier for this execution
    pub execution_id: String,
    /// Whether the execution was successful
    pub success: bool,
    /// Final context after execution
    pub final_context: WorkflowContext,
    /// Execution trace (block executions)
    pub trace: Vec<ExecutionStep>,
    /// Error message if execution failed
    pub error: Option<String>,
    /// Execution metadata
    pub metadata: HashMap<String, serde_json::Value>,
    /// Execution start time
    pub start_time: chrono::DateTime<chrono::Utc>,
    /// Execution end time
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// A single step in the execution trace
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionStep {
    /// ID of the block that was executed
    pub block_id: String,
    /// Name of the block that was executed
    pub block_name: String,
    /// Type of the block
    pub block_type: String,
    /// Result of the execution step
    pub result: StepResult,
    /// Timestamp when this step was executed
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Duration of this step in milliseconds
    pub duration_ms: u64,
}

/// Result of executing a single step
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum StepResult {
    /// Action execution result
    Action {
        result: ActionResult,
        next_block: Option<String>,
    },
    /// Condition evaluation result
    Condition {
        result: bool,
        next_block: Option<String>,
    },
    /// Loop iteration result
    Loop {
        condition_result: bool,
        iteration: usize,
        next_block: Option<String>,
    },
}

/// Workflow executor that can run workflows
pub struct WorkflowExecutor {
    /// Custom actions registered with this executor
    custom_actions: HashMap<String, Arc<dyn CustomAction>>,
    /// Maximum execution time in seconds
    max_execution_time: Option<u64>,
    /// Maximum number of steps before timeout
    max_steps: Option<usize>,
}

impl WorkflowExecutor {
    /// Create a new workflow executor
    pub fn new() -> Self {
        Self {
            custom_actions: HashMap::new(),
            max_execution_time: Some(300), // 5 minutes default
            max_steps: Some(10000), // 10k steps default
        }
    }

    /// Register a custom action with this executor
    pub fn register_custom_action(&mut self, action: Arc<dyn CustomAction>) {
        self.custom_actions.insert(action.name().to_string(), action);
    }

    /// Set maximum execution time in seconds
    pub fn with_max_execution_time(mut self, seconds: u64) -> Self {
        self.max_execution_time = Some(seconds);
        self
    }

    /// Set maximum number of execution steps
    pub fn with_max_steps(mut self, steps: usize) -> Self {
        self.max_steps = Some(steps);
        self
    }

    /// Execute a workflow with the given initial context
    pub async fn execute(
        &self,
        workflow: &Workflow,
        mut context: WorkflowContext,
    ) -> WorkflowResult<ExecutionResult> {
        let execution_id = Uuid::new_v4().to_string();
        let start_time = chrono::Utc::now();
        
        let mut result = ExecutionResult {
            execution_id: execution_id.clone(),
            success: false,
            final_context: context.clone(),
            trace: Vec::new(),
            error: None,
            metadata: HashMap::new(),
            start_time,
            end_time: None,
        };

        // Validate workflow before execution
        if let Err(e) = workflow.validate() {
            result.error = Some(format!("Workflow validation failed: {}", e));
            result.end_time = Some(chrono::Utc::now());
            return Ok(result);
        }

        // Get starting block
        let start_block_id = workflow.start_block.as_ref()
            .ok_or_else(|| WorkflowError::ValidationError("No start block defined".to_string()))?;

        let mut current_block_id = Some(start_block_id.clone());
        let mut step_count = 0;

        // Execution loop
        while let Some(block_id) = current_block_id {
            // Check step limit
            if let Some(max_steps) = self.max_steps {
                if step_count >= max_steps {
                    result.error = Some(format!("Execution exceeded maximum steps: {}", max_steps));
                    result.end_time = Some(chrono::Utc::now());
                    return Ok(result);
                }
            }

            // Check time limit
            if let Some(max_time) = self.max_execution_time {
                let elapsed = chrono::Utc::now().signed_duration_since(start_time);
                if elapsed.num_seconds() > max_time as i64 {
                    result.error = Some(format!("Execution exceeded maximum time: {}s", max_time));
                    result.end_time = Some(chrono::Utc::now());
                    return Ok(result);
                }
            }

            // Get the block to execute
            let block = workflow.get_block(&block_id)
                .ok_or_else(|| WorkflowError::BlockNotFound(block_id.clone()))?;

            // Execute the block
            let step_start = chrono::Utc::now();
            let step_result = self.execute_block(block, &mut context).await;
            let step_end = chrono::Utc::now();
            let duration_ms = step_end.signed_duration_since(step_start).num_milliseconds() as u64;

            match step_result {
                Ok((step_result, next_block)) => {
                    result.trace.push(ExecutionStep {
                        block_id: block.id.clone(),
                        block_name: block.name.clone(),
                        block_type: self.get_block_type_name(&block.block_type),
                        result: step_result,
                        timestamp: step_start,
                        duration_ms,
                    });

                    current_block_id = next_block;
                    step_count += 1;
                }
                Err(e) => {
                    result.error = Some(format!("Block execution failed: {}", e));
                    result.end_time = Some(chrono::Utc::now());
                    result.final_context = context;
                    return Ok(result);
                }
            }
        }

        // Execution completed successfully
        result.success = true;
        result.final_context = context;
        result.end_time = Some(chrono::Utc::now());
        result.metadata.insert(
            "total_steps".to_string(),
            serde_json::Value::Number(step_count.into())
        );
        result.metadata.insert(
            "execution_duration_ms".to_string(),
            serde_json::Value::Number(
                result.end_time.unwrap()
                    .signed_duration_since(start_time)
                    .num_milliseconds().into()
            )
        );

        Ok(result)
    }

    async fn execute_block(
        &self,
        block: &Block,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<(StepResult, Option<String>)> {
        match &block.block_type {
            BlockType::Action { action, next } => {
                let action_result = self.execute_action(action, context).await?;
                let next_block = next.clone();
                
                Ok((
                    StepResult::Action {
                        result: action_result,
                        next_block: next_block.clone(),
                    },
                    next_block,
                ))
            }
            BlockType::Condition { condition, on_true, on_false } => {
                let condition_result = condition.evaluate(context).await?;
                let is_true = condition_result.is_true();
                let next_block = if is_true {
                    on_true.clone()
                } else {
                    on_false.clone()
                };

                Ok((
                    StepResult::Condition {
                        result: is_true,
                        next_block: next_block.clone(),
                    },
                    next_block,
                ))
            }
            BlockType::Loop { condition, body, next, max_iterations } => {
                let condition_result = condition.evaluate(context).await?;
                let should_continue = condition_result.is_true();

                // For now, we'll execute one iteration and let the executor handle the loop
                // In a more sophisticated implementation, we might track loop state in context
                let iteration = context.get_metadata("loop_iteration")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;

                if should_continue && iteration < max_iterations.unwrap_or(1000) {
                    // Continue loop - go to body
                    context.set_metadata(
                        "loop_iteration".to_string(),
                        serde_json::Value::Number((iteration + 1).into())
                    );
                    
                    Ok((
                        StepResult::Loop {
                            condition_result: true,
                            iteration: iteration + 1,
                            next_block: body.clone(),
                        },
                        body.clone(),
                    ))
                } else {
                    // Exit loop - go to next
                    context.set_metadata("loop_iteration".to_string(), serde_json::Value::Number(0.into()));
                    
                    Ok((
                        StepResult::Loop {
                            condition_result: false,
                            iteration,
                            next_block: next.clone(),
                        },
                        next.clone(),
                    ))
                }
            }
        }
    }

    async fn execute_action(
        &self,
        action: &Action,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        match action {
            Action::Builtin(_) => {
                action.execute(context).await
            }
            Action::Custom { name, parameters } => {
                if let Some(custom_action) = self.custom_actions.get(name) {
                    // Set parameters in context temporarily
                    let mut temp_context = context.clone();
                    for (key, value) in parameters {
                        temp_context.set_variable(
                            format!("_param_{}", key),
                            crate::context::ContextValue::from_json(value.clone())
                        );
                    }
                    
                    let result = custom_action.execute(&mut temp_context).await?;
                    
                    // Merge back any changes (excluding temporary parameters)
                    for (key, value) in temp_context.variables {
                        if !key.starts_with("_param_") {
                            context.set_variable(key, value);
                        }
                    }
                    context.models.extend(temp_context.models);
                    context.metadata.extend(temp_context.metadata);
                    
                    Ok(result)
                } else {
                    Err(WorkflowError::ActionError(
                        format!("Custom action '{}' not registered", name)
                    ))
                }
            }
        }
    }

    fn get_block_type_name(&self, block_type: &BlockType) -> String {
        match block_type {
            BlockType::Action { .. } => "action".to_string(),
            BlockType::Condition { .. } => "condition".to_string(),
            BlockType::Loop { .. } => "loop".to_string(),
        }
    }
}

impl Default for WorkflowExecutor {
    fn default() -> Self {
        Self::new()
    }
}

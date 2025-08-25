//! Action execution for workflow operations

use crate::context::{WorkflowContext, ContextValue};
use crate::error::{WorkflowError, WorkflowResult};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Result of action execution
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionResult {
    /// Whether the action was successful
    pub success: bool,
    /// Output data from the action
    pub output: HashMap<String, ContextValue>,
    /// Error message if action failed
    pub error: Option<String>,
    /// Metadata about the execution
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ActionResult {
    /// Create a successful result
    pub fn success() -> Self {
        Self {
            success: true,
            output: HashMap::new(),
            error: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a successful result with output
    pub fn success_with_output(output: HashMap<String, ContextValue>) -> Self {
        Self {
            success: true,
            output,
            error: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a failed result
    pub fn failure(error: impl Into<String>) -> Self {
        Self {
            success: false,
            output: HashMap::new(),
            error: Some(error.into()),
            metadata: HashMap::new(),
        }
    }

    /// Add output to the result
    pub fn with_output(mut self, key: impl Into<String>, value: ContextValue) -> Self {
        self.output.insert(key.into(), value);
        self
    }

    /// Add metadata to the result
    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }
}

/// Built-in actions that work with mantiq-models
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BuiltinAction {
    /// Load model instance
    ModelLoad {
        /// Name of the model to load
        model_name: String,
        /// Query parameters for loading
        query_params: HashMap<String, String>,
        /// Output variable name
        output_var: String,
        /// Connector name to use for database operations
        connector: Option<String>,
    },
    /// Save model instance
    ModelSave {
        /// Name of the model to save
        model_name: String,
        /// Input data for the model
        input_data: HashMap<String, String>,
        /// Output variable name
        output_var: String,
        /// Connector name to use for database operations
        connector: Option<String>,
    },
    /// Create new model instance
    ModelCreate {
        /// Name of the model to create
        model_name: String,
        /// Input data for the new instance
        input_data: HashMap<String, String>,
        /// Output variable name
        output_var: String,
        /// Connector name to use for database operations
        connector: Option<String>,
    },
    /// Update model instance
    ModelUpdate {
        /// Name of the model to update
        model_name: String,
        /// ID of the instance to update
        id_var: String,
        /// Input data for updates
        input_data: HashMap<String, String>,
        /// Output variable name
        output_var: String,
        /// Connector name to use for database operations
        connector: Option<String>,
    },
    /// Delete model instance
    ModelDelete {
        /// Name of the model to delete
        model_name: String,
        /// ID of the instance to delete
        id_var: String,
        /// Output variable name for confirmation
        output_var: String,
        /// Connector name to use for database operations
        connector: Option<String>,
    },
    /// Set a variable in the context
    SetVariable {
        /// Name of the variable to set
        var_name: String,
        /// Value to set (can be a reference to another variable)
        value: String,
    },
    /// Log a message
    Log {
        /// Message to log (can contain variable references)
        message: String,
        /// Log level
        level: LogLevel,
    },
    /// Transform data
    Transform {
        /// Input variable name
        input_var: String,
        /// Transformation type
        transform_type: TransformType,
        /// Output variable name
        output_var: String,
        /// Additional parameters for transformation
        parameters: HashMap<String, String>,
    },
}

/// Log levels for logging actions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

/// Types of data transformations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransformType {
    /// Convert to JSON string
    ToJson,
    /// Parse from JSON string
    FromJson,
    /// Convert to string
    ToString,
    /// Convert to integer
    ToInteger,
    /// Convert to float
    ToFloat,
    /// Extract field from object
    ExtractField,
    /// Map array elements
    MapArray,
    /// Filter array elements
    FilterArray,
}

/// Trait for custom actions
#[async_trait]
pub trait CustomAction: Send + Sync {
    /// Execute the custom action
    async fn execute(&self, context: &mut WorkflowContext) -> WorkflowResult<ActionResult>;
    
    /// Validate the action configuration
    fn validate(&self) -> WorkflowResult<()>;
    
    /// Get the name of this action
    fn name(&self) -> &str;
    
    /// Get the description of this action
    fn description(&self) -> Option<&str> {
        None
    }
}

/// An action that can be executed in a workflow
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action_type", rename_all = "lowercase")]
pub enum Action {
    /// Built-in action
    Builtin(BuiltinAction),
    /// Custom action (serialized as name and parameters)
    Custom {
        name: String,
        parameters: HashMap<String, serde_json::Value>,
    },
}

impl Action {
    /// Create a model load action
    pub fn model_load(
        model_name: impl Into<String>,
        query_params: HashMap<String, String>,
        output_var: impl Into<String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::ModelLoad {
            model_name: model_name.into(),
            query_params,
            output_var: output_var.into(),
            connector: None,
        })
    }

    /// Create a model load action with connector
    pub fn model_load_with_connector(
        model_name: impl Into<String>,
        query_params: HashMap<String, String>,
        output_var: impl Into<String>,
        connector: impl Into<String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::ModelLoad {
            model_name: model_name.into(),
            query_params,
            output_var: output_var.into(),
            connector: Some(connector.into()),
        })
    }

    /// Create a model save action
    pub fn model_save(
        model_name: impl Into<String>,
        input_data: HashMap<String, String>,
        output_var: impl Into<String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::ModelSave {
            model_name: model_name.into(),
            input_data,
            output_var: output_var.into(),
            connector: None,
        })
    }

    /// Create a model save action with connector
    pub fn model_save_with_connector(
        model_name: impl Into<String>,
        input_data: HashMap<String, String>,
        output_var: impl Into<String>,
        connector: impl Into<String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::ModelSave {
            model_name: model_name.into(),
            input_data,
            output_var: output_var.into(),
            connector: Some(connector.into()),
        })
    }

    /// Create a model create action
    pub fn model_create(
        model_name: impl Into<String>,
        input_data: HashMap<String, String>,
        output_var: impl Into<String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::ModelCreate {
            model_name: model_name.into(),
            input_data,
            output_var: output_var.into(),
            connector: None,
        })
    }

    /// Create a model create action with connector
    pub fn model_create_with_connector(
        model_name: impl Into<String>,
        input_data: HashMap<String, String>,
        output_var: impl Into<String>,
        connector: impl Into<String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::ModelCreate {
            model_name: model_name.into(),
            input_data,
            output_var: output_var.into(),
            connector: Some(connector.into()),
        })
    }

    /// Create a set variable action
    pub fn set_variable(var_name: impl Into<String>, value: impl Into<String>) -> Self {
        Self::Builtin(BuiltinAction::SetVariable {
            var_name: var_name.into(),
            value: value.into(),
        })
    }

    /// Create a log action
    pub fn log(message: impl Into<String>, level: LogLevel) -> Self {
        Self::Builtin(BuiltinAction::Log {
            message: message.into(),
            level,
        })
    }

    /// Create a transform action
    pub fn transform(
        input_var: impl Into<String>,
        transform_type: TransformType,
        output_var: impl Into<String>,
        parameters: HashMap<String, String>,
    ) -> Self {
        Self::Builtin(BuiltinAction::Transform {
            input_var: input_var.into(),
            transform_type,
            output_var: output_var.into(),
            parameters,
        })
    }

    /// Create a custom action
    pub fn custom(name: impl Into<String>, parameters: HashMap<String, serde_json::Value>) -> Self {
        Self::Custom {
            name: name.into(),
            parameters,
        }
    }

    /// Execute this action
    pub async fn execute(&self, context: &mut WorkflowContext) -> WorkflowResult<ActionResult> {
        match self {
            Action::Builtin(builtin) => self.execute_builtin(builtin, context).await,
            Action::Custom { name, parameters: _ } => {
                // Custom actions would need to be registered with the executor
                // For now, return an error
                Err(WorkflowError::ActionError(
                    format!("Custom action '{}' not implemented", name)
                ))
            }
        }
    }

    async fn execute_builtin(
        &self,
        builtin: &BuiltinAction,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        match builtin {
            BuiltinAction::ModelLoad { model_name, query_params, output_var, connector } => {
                self.execute_model_load(model_name, query_params, output_var, connector, context).await
            }
            BuiltinAction::ModelSave { model_name, input_data, output_var, connector } => {
                self.execute_model_save(model_name, input_data, output_var, connector, context).await
            }
            BuiltinAction::ModelCreate { model_name, input_data, output_var, connector } => {
                self.execute_model_create(model_name, input_data, output_var, connector, context).await
            }
            BuiltinAction::ModelUpdate { model_name, id_var, input_data, output_var, connector } => {
                self.execute_model_update(model_name, id_var, input_data, output_var, connector, context).await
            }
            BuiltinAction::ModelDelete { model_name, id_var, output_var, connector } => {
                self.execute_model_delete(model_name, id_var, output_var, connector, context).await
            }
            BuiltinAction::SetVariable { var_name, value } => {
                self.execute_set_variable(var_name, value, context).await
            }
            BuiltinAction::Log { message, level } => {
                self.execute_log(message, level, context).await
            }
            BuiltinAction::Transform { input_var, transform_type, output_var, parameters } => {
                self.execute_transform(input_var, transform_type, output_var, parameters, context).await
            }
        }
    }

    async fn execute_model_load(
        &self,
        model_name: &str,
        _query_params: &HashMap<String, String>,
        output_var: &str,
        connector: &Option<String>,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Verify model exists
        let _model = context.get_model(model_name)
            .ok_or_else(|| WorkflowError::ModelError(format!("Model '{}' not found", model_name)))?;

        // Validate connector if specified
        if let Some(connector_name) = connector {
            let _connector = context.get_connector(connector_name)
                .ok_or_else(|| WorkflowError::ConnectorError(
                    format!("Connector '{}' not found", connector_name)
                ))?;
            // In a real implementation, we would use the connector to query the database
        }

        // For now, create a mock result
        // In a real implementation, this would query a database using the connector
        let mock_data = serde_json::json!({
            "id": Uuid::new_v4(),
            "loaded_from": model_name,
            "timestamp": chrono::Utc::now(),
            "connector": connector
        });

        context.set_variable(output_var, ContextValue::from_json(mock_data));

        Ok(ActionResult::success()
            .with_output(output_var.to_string(), context.get_variable(output_var).unwrap().clone())
            .with_metadata("model_name".to_string(), serde_json::Value::String(model_name.to_string())))
    }

    async fn execute_model_save(
        &self,
        model_name: &str,
        input_data: &HashMap<String, String>,
        output_var: &str,
        connector: &Option<String>,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Verify model exists
        let _model = context.get_model(model_name)
            .ok_or_else(|| WorkflowError::ModelError(format!("Model '{}' not found", model_name)))?;

        // Resolve input data from context
        let mut resolved_data = serde_json::Map::new();
        for (key, value_ref) in input_data {
            let value = if let Some(ctx_value) = context.get_variable(value_ref) {
                ctx_value.to_json()
            } else {
                serde_json::from_str(value_ref).unwrap_or_else(|_| serde_json::Value::String(value_ref.clone()))
            };
            resolved_data.insert(key.clone(), value);
        }

        // For now, create a mock save result
        let saved_data = serde_json::json!({
            "id": Uuid::new_v4(),
            "saved_to": model_name,
            "data": serde_json::Value::Object(resolved_data),
            "timestamp": chrono::Utc::now(),
            "connector": connector
        });

        context.set_variable(output_var, ContextValue::from_json(saved_data));

        Ok(ActionResult::success()
            .with_output(output_var.to_string(), context.get_variable(output_var).unwrap().clone())
            .with_metadata("model_name".to_string(), serde_json::Value::String(model_name.to_string())))
    }

    async fn execute_model_create(
        &self,
        model_name: &str,
        input_data: &HashMap<String, String>,
        output_var: &str,
        connector: &Option<String>,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Verify model exists
        let _model = context.get_model(model_name)
            .ok_or_else(|| WorkflowError::ModelError(format!("Model '{}' not found", model_name)))?;

        // Resolve input data from context
        let mut resolved_data = serde_json::Map::new();
        for (key, value_ref) in input_data {
            let value = if let Some(ctx_value) = context.get_variable(value_ref) {
                ctx_value.to_json()
            } else {
                // Try to parse as literal
                serde_json::from_str(value_ref).unwrap_or_else(|_| serde_json::Value::String(value_ref.clone()))
            };
            resolved_data.insert(key.clone(), value);
        }

        // Validate connector if specified
        if let Some(connector_name) = connector {
            let _connector = context.get_connector(connector_name)
                .ok_or_else(|| WorkflowError::ConnectorError(
                    format!("Connector '{}' not found", connector_name)
                ))?;
            // In a real implementation, we would use the connector to create in the database
        }

        // Add ID and timestamp
        resolved_data.insert("id".to_string(), serde_json::Value::String(Uuid::new_v4().to_string()));
        resolved_data.insert("created_at".to_string(), serde_json::Value::String(chrono::Utc::now().to_rfc3339()));
        resolved_data.insert("connector".to_string(), serde_json::to_value(connector).unwrap_or(serde_json::Value::Null));

        let created_data = serde_json::Value::Object(resolved_data);
        context.set_variable(output_var, ContextValue::from_json(created_data));

        Ok(ActionResult::success()
            .with_output(output_var.to_string(), context.get_variable(output_var).unwrap().clone())
            .with_metadata("model_name".to_string(), serde_json::Value::String(model_name.to_string())))
    }

    async fn execute_model_update(
        &self,
        model_name: &str,
        id_var: &str,
        input_data: &HashMap<String, String>,
        output_var: &str,
        connector: &Option<String>,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Verify model exists
        let _model = context.get_model(model_name)
            .ok_or_else(|| WorkflowError::ModelError(format!("Model '{}' not found", model_name)))?;

        // Validate connector if specified
        if let Some(connector_name) = connector {
            let _connector = context.get_connector(connector_name)
                .ok_or_else(|| WorkflowError::ConnectorError(
                    format!("Connector '{}' not found", connector_name)
                ))?;
            // In a real implementation, we would use the connector to update in the database
        }

        // Get ID
        let id = context.get_variable(id_var)
            .ok_or_else(|| WorkflowError::MissingInput(id_var.to_string()))?;

        // Resolve input data
        let mut resolved_data = serde_json::Map::new();
        for (key, value_ref) in input_data {
            let value = if let Some(ctx_value) = context.get_variable(value_ref) {
                ctx_value.to_json()
            } else {
                serde_json::from_str(value_ref).unwrap_or_else(|_| serde_json::Value::String(value_ref.clone()))
            };
            resolved_data.insert(key.clone(), value);
        }

        // Add metadata
        resolved_data.insert("id".to_string(), id.to_json());
        resolved_data.insert("updated_at".to_string(), serde_json::Value::String(chrono::Utc::now().to_rfc3339()));

        let updated_data = serde_json::Value::Object(resolved_data);
        context.set_variable(output_var, ContextValue::from_json(updated_data));

        Ok(ActionResult::success()
            .with_output(output_var.to_string(), context.get_variable(output_var).unwrap().clone())
            .with_metadata("model_name".to_string(), serde_json::Value::String(model_name.to_string())))
    }

    async fn execute_model_delete(
        &self,
        model_name: &str,
        id_var: &str,
        output_var: &str,
        connector: &Option<String>,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Verify model exists
        let _model = context.get_model(model_name)
            .ok_or_else(|| WorkflowError::ModelError(format!("Model '{}' not found", model_name)))?;

        // Validate connector if specified
        if let Some(connector_name) = connector {
            let _connector = context.get_connector(connector_name)
                .ok_or_else(|| WorkflowError::ConnectorError(
                    format!("Connector '{}' not found", connector_name)
                ))?;
            // In a real implementation, we would use the connector to delete from the database
        }

        // Get ID
        let id = context.get_variable(id_var)
            .ok_or_else(|| WorkflowError::MissingInput(id_var.to_string()))?;

        // Create delete confirmation
        let delete_result = serde_json::json!({
            "deleted": true,
            "id": id.to_json(),
            "model": model_name,
            "timestamp": chrono::Utc::now(),
            "connector": connector
        });

        context.set_variable(output_var, ContextValue::from_json(delete_result));

        Ok(ActionResult::success()
            .with_output(output_var.to_string(), context.get_variable(output_var).unwrap().clone())
            .with_metadata("model_name".to_string(), serde_json::Value::String(model_name.to_string())))
    }

    async fn execute_set_variable(
        &self,
        var_name: &str,
        value: &str,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Try to resolve value from context first
        let resolved_value = if let Some(ctx_value) = context.get_variable(value) {
            ctx_value.clone()
        } else {
            // Try to parse as JSON
            if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(value) {
                ContextValue::from_json(json_value)
            } else {
                // Treat as string literal
                ContextValue::String(value.to_string())
            }
        };

        context.set_variable(var_name, resolved_value);

        Ok(ActionResult::success()
            .with_output(var_name.to_string(), context.get_variable(var_name).unwrap().clone()))
    }

    async fn execute_log(
        &self,
        message: &str,
        level: &LogLevel,
        context: &WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        // Resolve variables in message
        let resolved_message = self.resolve_message_variables(message, context)?;
        
        // In a real implementation, this would use a proper logging framework
        match level {
            LogLevel::Debug => println!("[DEBUG] {}", resolved_message),
            LogLevel::Info => println!("[INFO] {}", resolved_message),
            LogLevel::Warn => println!("[WARN] {}", resolved_message),
            LogLevel::Error => println!("[ERROR] {}", resolved_message),
        }

        Ok(ActionResult::success()
            .with_metadata("message".to_string(), serde_json::Value::String(resolved_message))
            .with_metadata("level".to_string(), serde_json::Value::String(format!("{:?}", level))))
    }

    async fn execute_transform(
        &self,
        input_var: &str,
        transform_type: &TransformType,
        output_var: &str,
        _parameters: &HashMap<String, String>,
        context: &mut WorkflowContext,
    ) -> WorkflowResult<ActionResult> {
        let input_value = context.get_variable(input_var)
            .ok_or_else(|| WorkflowError::MissingInput(input_var.to_string()))?;

        let output_value = match transform_type {
            TransformType::ToJson => {
                ContextValue::String(serde_json::to_string(&input_value.to_json()).map_err(|e| {
                    WorkflowError::ActionError(format!("Failed to serialize to JSON: {}", e))
                })?)
            }
            TransformType::FromJson => {
                if let ContextValue::String(json_str) = input_value {
                    let parsed: serde_json::Value = serde_json::from_str(json_str).map_err(|e| {
                        WorkflowError::ActionError(format!("Failed to parse JSON: {}", e))
                    })?;
                    ContextValue::from_json(parsed)
                } else {
                    return Err(WorkflowError::ActionError("FromJson requires string input".to_string()));
                }
            }
            TransformType::ToString => {
                ContextValue::String(format!("{:?}", input_value))
            }
            TransformType::ToInteger => {
                match input_value {
                    ContextValue::String(s) => {
                        let parsed = s.parse::<i64>().map_err(|e| {
                            WorkflowError::ActionError(format!("Failed to parse integer: {}", e))
                        })?;
                        ContextValue::Integer(parsed)
                    }
                    ContextValue::Float(f) => ContextValue::Integer(*f as i64),
                    ContextValue::Integer(i) => ContextValue::Integer(*i),
                    _ => return Err(WorkflowError::ActionError("Cannot convert to integer".to_string())),
                }
            }
            TransformType::ToFloat => {
                match input_value {
                    ContextValue::String(s) => {
                        let parsed = s.parse::<f64>().map_err(|e| {
                            WorkflowError::ActionError(format!("Failed to parse float: {}", e))
                        })?;
                        ContextValue::Float(parsed)
                    }
                    ContextValue::Integer(i) => ContextValue::Float(*i as f64),
                    ContextValue::Float(f) => ContextValue::Float(*f),
                    _ => return Err(WorkflowError::ActionError("Cannot convert to float".to_string())),
                }
            }
            _ => {
                return Err(WorkflowError::ActionError(
                    format!("Transform type {:?} not yet implemented", transform_type)
                ));
            }
        };

        context.set_variable(output_var, output_value);

        Ok(ActionResult::success()
            .with_output(output_var.to_string(), context.get_variable(output_var).unwrap().clone())
            .with_metadata("transform_type".to_string(), serde_json::Value::String(format!("{:?}", transform_type))))
    }

    fn resolve_message_variables(&self, message: &str, context: &WorkflowContext) -> WorkflowResult<String> {
        let mut resolved = message.to_string();
        
        // Simple variable substitution: ${variable_name}
        while let Some(start) = resolved.find("${") {
            if let Some(end) = resolved[start..].find('}') {
                let var_name = &resolved[start + 2..start + end];
                let replacement = if let Some(value) = context.get_variable(var_name) {
                    format!("{:?}", value)
                } else {
                    format!("${{{}}}", var_name) // Keep original if not found
                };
                resolved.replace_range(start..start + end + 1, &replacement);
            } else {
                break;
            }
        }

        Ok(resolved)
    }

    /// Validate this action
    pub fn validate(&self) -> WorkflowResult<()> {
        match self {
            Action::Builtin(builtin) => self.validate_builtin(builtin),
            Action::Custom { name, .. } => {
                if name.is_empty() {
                    return Err(WorkflowError::ValidationError(
                        "Custom action name cannot be empty".to_string()
                    ));
                }
                Ok(())
            }
        }
    }

    fn validate_builtin(&self, builtin: &BuiltinAction) -> WorkflowResult<()> {
        match builtin {
            BuiltinAction::ModelLoad { model_name, output_var, .. } |
            BuiltinAction::ModelSave { model_name, output_var, .. } |
            BuiltinAction::ModelCreate { model_name, output_var, .. } |
            BuiltinAction::ModelUpdate { model_name, output_var, .. } |
            BuiltinAction::ModelDelete { model_name, output_var, .. } => {
                if model_name.is_empty() {
                    return Err(WorkflowError::ValidationError("Model name cannot be empty".to_string()));
                }
                if output_var.is_empty() {
                    return Err(WorkflowError::ValidationError("Output variable cannot be empty".to_string()));
                }
            }
            BuiltinAction::SetVariable { var_name, value } => {
                if var_name.is_empty() {
                    return Err(WorkflowError::ValidationError("Variable name cannot be empty".to_string()));
                }
                if value.is_empty() {
                    return Err(WorkflowError::ValidationError("Variable value cannot be empty".to_string()));
                }
            }
            BuiltinAction::Log { message, .. } => {
                if message.is_empty() {
                    return Err(WorkflowError::ValidationError("Log message cannot be empty".to_string()));
                }
            }
            BuiltinAction::Transform { input_var, output_var, .. } => {
                if input_var.is_empty() {
                    return Err(WorkflowError::ValidationError("Input variable cannot be empty".to_string()));
                }
                if output_var.is_empty() {
                    return Err(WorkflowError::ValidationError("Output variable cannot be empty".to_string()));
                }
            }
        }
        Ok(())
    }
}

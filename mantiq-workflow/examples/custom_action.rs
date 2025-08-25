//! Example demonstrating custom actions in mantiq-workflow

use async_trait::async_trait;
use mantiq_workflow::{
    Action, ActionResult, Block, CustomAction, WorkflowContext, WorkflowExecutor, 
    Workflow, ContextValue, WorkflowError, WorkflowResult
};
use std::sync::Arc;

/// Custom action that sends an email (mock implementation)
#[derive(Debug)]
pub struct EmailAction {
    pub smtp_server: String,
    pub from_address: String,
}

#[async_trait]
impl CustomAction for EmailAction {
    async fn execute(&self, context: &mut WorkflowContext) -> WorkflowResult<ActionResult> {
        // Get parameters from context
        let to_address = context.get_variable("_param_to")
            .ok_or_else(|| WorkflowError::MissingInput("to".to_string()))?;
        
        let subject = context.get_variable("_param_subject")
            .ok_or_else(|| WorkflowError::MissingInput("subject".to_string()))?;
        
        let body = context.get_variable("_param_body")
            .ok_or_else(|| WorkflowError::MissingInput("body".to_string()))?;

        // Mock email sending
        println!("📧 Sending email:");
        println!("   From: {}", self.from_address);
        println!("   To: {:?}", to_address);
        println!("   Subject: {:?}", subject);
        println!("   Body: {:?}", body);
        println!("   SMTP Server: {}", self.smtp_server);

        // Simulate some processing time
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Return success with email ID
        let email_id = uuid::Uuid::new_v4().to_string();
        let mut result = ActionResult::success();
        result = result.with_output("email_id".to_string(), ContextValue::String(email_id));
        result = result.with_metadata("sent_at".to_string(), 
            serde_json::Value::String(chrono::Utc::now().to_rfc3339()));

        Ok(result)
    }

    fn validate(&self) -> WorkflowResult<()> {
        if self.smtp_server.is_empty() {
            return Err(WorkflowError::ValidationError("SMTP server cannot be empty".to_string()));
        }
        if self.from_address.is_empty() {
            return Err(WorkflowError::ValidationError("From address cannot be empty".to_string()));
        }
        Ok(())
    }

    fn name(&self) -> &str {
        "send_email"
    }

    fn description(&self) -> Option<&str> {
        Some("Sends an email using SMTP")
    }
}

/// Custom action that validates data
#[derive(Debug)]
pub struct DataValidationAction;

#[async_trait]
impl CustomAction for DataValidationAction {
    async fn execute(&self, context: &mut WorkflowContext) -> WorkflowResult<ActionResult> {
        let input_var = context.get_variable("_param_input_var")
            .ok_or_else(|| WorkflowError::MissingInput("input_var".to_string()))?;

        let validation_rules = context.get_variable("_param_rules")
            .ok_or_else(|| WorkflowError::MissingInput("rules".to_string()))?;

        // Get the actual data to validate
        let input_var_name = match input_var {
            ContextValue::String(name) => name,
            _ => return Err(WorkflowError::TypeMismatch {
                expected: "string".to_string(),
                actual: format!("{:?}", input_var),
            }),
        };

        let data = context.get_variable(input_var_name)
            .ok_or_else(|| WorkflowError::MissingInput(input_var_name.clone()))?;

        println!("🔍 Validating data: {:?}", data);
        println!("📋 Rules: {:?}", validation_rules);

        // Mock validation logic
        let is_valid = match data {
            ContextValue::String(s) => !s.is_empty(),
            ContextValue::Integer(i) => *i > 0,
            ContextValue::Model(_) => true,
            _ => false,
        };

        let mut result = ActionResult::success();
        result = result.with_output("is_valid".to_string(), ContextValue::Boolean(is_valid));
        result = result.with_output("validation_message".to_string(), 
            ContextValue::String(if is_valid { "Data is valid".to_string() } else { "Data validation failed".to_string() }));

        Ok(result)
    }

    fn validate(&self) -> WorkflowResult<()> {
        Ok(())
    }

    fn name(&self) -> &str {
        "validate_data"
    }

    fn description(&self) -> Option<&str> {
        Some("Validates data against specified rules")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Custom Actions Example ===\n");

    // Create custom actions
    let email_action = Arc::new(EmailAction {
        smtp_server: "smtp.example.com:587".to_string(),
        from_address: "noreply@mantiq.dev".to_string(),
    });

    let validation_action = Arc::new(DataValidationAction);

    // Create executor and register custom actions
    let mut executor = WorkflowExecutor::new();
    executor.register_custom_action(email_action);
    executor.register_custom_action(validation_action);

    // Create workflow context
    let mut context = WorkflowContext::new();
    context.set_variable("user_email", ContextValue::String("user@example.com".to_string()));
    context.set_variable("user_name", ContextValue::String("John Doe".to_string()));

    // Create workflow blocks using custom actions
    let validate_email_block = Block::action(
        "validate_email",
        "Validate Email",
        Action::custom("validate_data", {
            let mut params = std::collections::HashMap::new();
            params.insert("input_var".to_string(), serde_json::Value::String("user_email".to_string()));
            params.insert("rules".to_string(), serde_json::json!({"required": true, "format": "email"}));
            params
        })
    ).with_next("send_welcome_email")?;

    let send_email_block = Block::action(
        "send_welcome_email",
        "Send Welcome Email",
        Action::custom("send_email", {
            let mut params = std::collections::HashMap::new();
            params.insert("to".to_string(), serde_json::Value::String("user_email".to_string()));
            params.insert("subject".to_string(), serde_json::Value::String("Welcome to Mantiq!".to_string()));
            params.insert("body".to_string(), serde_json::Value::String("Hello ${user_name}, welcome to our platform!".to_string()));
            params
        })
    ).with_next("log_completion")?;

    let log_completion_block = Block::action(
        "log_completion",
        "Log Completion",
        mantiq_workflow::Action::log("Custom action workflow completed successfully", mantiq_workflow::LogLevel::Info)
    );

    // Build workflow
    let workflow = Workflow::builder("Custom Actions Demo")
        .description("Demonstrates custom actions for email and validation")
        .block(validate_email_block)?
        .block(send_email_block)?
        .block(log_completion_block)?
        .start_block("validate_email")?
        .build()?;

    println!("Created workflow with {} blocks", workflow.blocks.len());

    // Execute workflow
    println!("\n=== Executing Custom Action Workflow ===");
    let result = executor.execute(&workflow, context).await?;

    println!("\n=== Execution Results ===");
    println!("Success: {}", result.success);
    
    if let Some(error) = &result.error {
        println!("Error: {}", error);
    }

    println!("\n=== Execution Trace ===");
    for (i, step) in result.trace.iter().enumerate() {
        println!("{}. {} ({})", i + 1, step.block_name, step.block_type);
        
        if let mantiq_workflow::executor::StepResult::Action { result: action_result, .. } = &step.result {
            if !action_result.output.is_empty() {
                println!("   Outputs:");
                for (key, value) in &action_result.output {
                    println!("     {}: {:?}", key, value);
                }
            }
        }
    }

    println!("\n=== Final Variables ===");
    for (key, value) in &result.final_context.variables {
        if !key.starts_with("_param_") {
            println!("{}: {:?}", key, value);
        }
    }

    Ok(())
}

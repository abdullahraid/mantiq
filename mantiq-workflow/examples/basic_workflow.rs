//! Basic workflow example demonstrating mantiq-workflow usage

use mantiq_models::{Field, FieldType, Model};
use mantiq_workflow::{
    Action, Block, Condition, WorkflowContext, WorkflowExecutor, Workflow, ContextValue, LogLevel
};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a User model using mantiq-models
    let user_model = Model::builder("User")
        .field(
            Field::builder("id", FieldType::Uuid)
                .primary_key()
                .build()
        )
        .field(
            Field::builder("email", FieldType::String)
                .unique()
                .indexed()
                .build()
        )
        .field(
            Field::builder("name", FieldType::String)
                .indexed()
                .build()
        )
        .field(
            Field::builder("age", FieldType::Integer)
                .optional()
                .build()
        )
        .build()?;

    // Create workflow context and add the model
    let mut context = WorkflowContext::new();
    context.add_model(user_model);

    // Set initial variables
    context.set_variable("user_email", ContextValue::String("john.doe@example.com".to_string()));
    context.set_variable("user_name", ContextValue::String("John Doe".to_string()));
    context.set_variable("user_age", ContextValue::Integer(30));

    // Create workflow blocks
    let log_start_block = Block::action(
        "log_start",
        "Log Start",
        Action::log("Starting user processing workflow for ${user_email}", LogLevel::Info)
    ).with_next("create_user_data")?;

    let create_user_data = Block::action(
        "create_user_data",
        "Create User Data",
        Action::model_create(
            "User",
            {
                let mut data = HashMap::new();
                data.insert("email".to_string(), "user_email".to_string());
                data.insert("name".to_string(), "user_name".to_string());
                data.insert("age".to_string(), "user_age".to_string());
                data
            },
            "created_user"
        )
    ).with_next("check_age")?;

    let check_age_condition = Block::condition(
        "check_age",
        "Check User Age",
        Condition::greater_than("user_age", "25")
    ).with_on_true("save_user")?
     .with_on_false("log_young_user")?;

    let save_user_block = Block::action(
        "save_user",
        "Save User",
        Action::model_save("User", {
            let mut input_data = HashMap::new();
            input_data.insert("data".to_string(), "created_user".to_string());
            input_data
        }, "saved_user")
    ).with_next("log_success")?;

    let log_young_user_block = Block::action(
        "log_young_user",
        "Log Young User",
        Action::log("User ${user_name} is under 25 years old", LogLevel::Warn)
    ).with_next("log_success")?;

    let log_success_block = Block::action(
        "log_success",
        "Log Success",
        Action::log("User processing completed successfully", LogLevel::Info)
    ).with_next("load_user")?;

    let load_user_block = Block::action(
        "load_user",
        "Load User",
        Action::model_load(
            "User",
            {
                let mut query = HashMap::new();
                query.insert("email".to_string(), "user_email".to_string());
                query
            },
            "loaded_user"
        )
    ).with_next("log_loaded_user")?;

    let log_loaded_user_block = Block::action(
        "log_loaded_user",
        "Log Loaded User",
        Action::log("Loaded user data: ${loaded_user}", LogLevel::Info)
    );

    // Build the workflow
    let workflow = Workflow::builder("User Processing Workflow")
        .description("A workflow that processes user data with age validation")
        .version("1.0.0")
        .block(log_start_block)?
        .block(create_user_data)?
        .block(check_age_condition)?
        .block(save_user_block)?
        .block(log_young_user_block)?
        .block(log_success_block)?
        .block(load_user_block)?
        .block(log_loaded_user_block)?
        .start_block("log_start")?
        .metadata("author".to_string(), serde_json::Value::String("Mantiq Team".to_string()))
        .build()?;

    println!("=== Workflow Definition ===");
    println!("Name: {}", workflow.name);
    println!("Description: {}", workflow.description.as_ref().unwrap_or(&"None".to_string()));
    println!("Blocks: {}", workflow.blocks.len());
    println!("Start Block: {}", workflow.start_block.as_ref().unwrap());

    // Create executor and run the workflow
    let executor = WorkflowExecutor::new()
        .with_max_execution_time(60) // 1 minute
        .with_max_steps(100);

    println!("\n=== Executing Workflow ===");
    let result = executor.execute(&workflow, context).await?;

    println!("\n=== Execution Result ===");
    println!("Success: {}", result.success);
    println!("Steps Executed: {}", result.trace.len());
    
    if let Some(error) = &result.error {
        println!("Error: {}", error);
    }

    println!("\n=== Execution Trace ===");
    for (i, step) in result.trace.iter().enumerate() {
        println!("{}. {} ({}) - {}ms", 
            i + 1, 
            step.block_name, 
            step.block_type,
            step.duration_ms
        );
        
        match &step.result {
            mantiq_workflow::executor::StepResult::Action { result, next_block } => {
                println!("   Action Result: Success={}, Next={:?}", 
                    result.success, 
                    next_block
                );
                if !result.output.is_empty() {
                    println!("   Output Variables: {}", result.output.len());
                }
            }
            mantiq_workflow::executor::StepResult::Condition { result, next_block } => {
                println!("   Condition Result: {}, Next={:?}", result, next_block);
            }
            mantiq_workflow::executor::StepResult::Loop { condition_result, iteration, next_block } => {
                println!("   Loop Result: Continue={}, Iteration={}, Next={:?}", 
                    condition_result, iteration, next_block);
            }
        }
    }

    println!("\n=== Final Context Variables ===");
    for (key, value) in &result.final_context.variables {
        println!("{}: {:?}", key, value);
    }

    // Demonstrate loop workflow
    println!("\n=== Loop Workflow Example ===");
    
    let mut loop_context = WorkflowContext::new();
    loop_context.set_variable("counter", ContextValue::Integer(0));
    loop_context.set_variable("max_count", ContextValue::Integer(3));

    let increment_block = Block::action(
        "increment",
        "Increment Counter",
        Action::set_variable("counter", "${counter} + 1") // This would need proper expression evaluation
    ).with_next("loop_check")?;

    let loop_condition_block = Block::loop_block(
        "loop_check",
        "Loop Check",
        Condition::less_than("counter", "max_count")
    ).with_body("log_iteration")?
     .with_next("loop_done")?;

    let log_iteration_block = Block::action(
        "log_iteration",
        "Log Iteration",
        Action::log("Iteration ${counter}", LogLevel::Info)
    ).with_next("increment")?;

    let loop_done_block = Block::action(
        "loop_done",
        "Loop Done",
        Action::log("Loop completed with counter = ${counter}", LogLevel::Info)
    );

    let loop_workflow = Workflow::builder("Loop Example")
        .description("Demonstrates loop functionality")
        .block(increment_block)?
        .block(loop_condition_block)?
        .block(log_iteration_block)?
        .block(loop_done_block)?
        .start_block("increment")?
        .build()?;

    println!("Loop workflow created with {} blocks", loop_workflow.blocks.len());

    Ok(())
}

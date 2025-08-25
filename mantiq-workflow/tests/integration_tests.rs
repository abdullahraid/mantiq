//! Integration tests for mantiq-workflow

use mantiq_models::{Field, FieldType, Model};
use mantiq_workflow::{
    Action, Block, Condition, WorkflowContext, WorkflowExecutor, 
    Workflow, ContextValue, LogLevel
};
use std::collections::HashMap;

#[tokio::test]
async fn test_basic_workflow_execution() {
    // Create a simple model
    let user_model = Model::builder("User")
        .field(Field::builder("id", FieldType::Uuid).primary_key().build())
        .field(Field::builder("name", FieldType::String).build())
        .build()
        .unwrap();

    // Create context
    let mut context = WorkflowContext::new();
    context.add_model(user_model);
    context.set_variable("user_name", ContextValue::String("John Doe".to_string()));

    // Create workflow
    let log_block = Block::action(
        "log",
        "Log Message",
        Action::log("Hello ${user_name}", LogLevel::Info)
    );

    let set_var_block = Block::action(
        "set_var",
        "Set Variable",
        Action::set_variable("greeting", "Hello World")
    ).with_next("log").unwrap();

    let workflow = Workflow::builder("Test Workflow")
        .block(set_var_block).unwrap()
        .block(log_block).unwrap()
        .start_block("set_var").unwrap()
        .build()
        .unwrap();

    // Execute
    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();

    assert!(result.success);
    assert_eq!(result.trace.len(), 2);
    assert!(result.final_context.get_variable("greeting").is_some());
}

#[tokio::test]
async fn test_condition_workflow() {
    let mut context = WorkflowContext::new();
    context.set_variable("age", ContextValue::Integer(25));

    let condition_block = Block::condition(
        "age_check",
        "Check Age",
        Condition::greater_than("age", "18")
    ).with_on_true("adult").unwrap()
     .with_on_false("minor").unwrap();

    let adult_block = Block::action(
        "adult",
        "Adult Action",
        Action::set_variable("status", "adult")
    );

    let minor_block = Block::action(
        "minor",
        "Minor Action", 
        Action::set_variable("status", "minor")
    );

    let workflow = Workflow::builder("Age Check")
        .block(condition_block).unwrap()
        .block(adult_block).unwrap()
        .block(minor_block).unwrap()
        .start_block("age_check").unwrap()
        .build()
        .unwrap();

    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();

    assert!(result.success);
    assert_eq!(result.trace.len(), 2);
    
    let status = result.final_context.get_variable("status").unwrap();
    assert_eq!(status, &ContextValue::String("adult".to_string()));
}

#[tokio::test]
async fn test_model_operations() {
    let user_model = Model::builder("User")
        .field(Field::builder("id", FieldType::Uuid).primary_key().build())
        .field(Field::builder("email", FieldType::String).build())
        .field(Field::builder("name", FieldType::String).build())
        .build()
        .unwrap();

    let mut context = WorkflowContext::new();
    context.add_model(user_model);
    context.set_variable("user_email", ContextValue::String("test@example.com".to_string()));
    context.set_variable("user_name", ContextValue::String("Test User".to_string()));

    let create_block = Block::action(
        "create_user",
        "Create User",
        Action::model_create("User", {
            let mut data = HashMap::new();
            data.insert("email".to_string(), "user_email".to_string());
            data.insert("name".to_string(), "user_name".to_string());
            data
        }, "created_user")
    ).with_next("save_user").unwrap();

    let save_block = Block::action(
        "save_user",
        "Save User",
        Action::model_save("User", {
            let mut input_data = HashMap::new();
            input_data.insert("data".to_string(), "created_user".to_string());
            input_data
        }, "saved_user")
    );

    let workflow = Workflow::builder("User CRUD")
        .block(create_block).unwrap()
        .block(save_block).unwrap()
        .start_block("create_user").unwrap()
        .build()
        .unwrap();

    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();

    assert!(result.success);
    assert_eq!(result.trace.len(), 2);
    assert!(result.final_context.get_variable("created_user").is_some());
    assert!(result.final_context.get_variable("saved_user").is_some());
}

#[tokio::test]
async fn test_workflow_validation() {
    // Test missing start block
    let block = Block::action("test", "Test", Action::log("test", LogLevel::Info));
    let workflow_result = Workflow::builder("Invalid")
        .block(block).unwrap()
        // No start block set
        .build();
    
    assert!(workflow_result.is_err());

    // Test broken reference
    let block1 = Block::action("block1", "Block 1", Action::log("test", LogLevel::Info))
        .with_next("non_existent").unwrap();
    
    let workflow_result = Workflow::builder("Broken Ref")
        .block(block1).unwrap()
        .start_block("block1").unwrap()
        .build();
    
    assert!(workflow_result.is_err());
}

#[tokio::test]
async fn test_execution_limits() {
    let mut context = WorkflowContext::new();
    context.set_variable("counter", ContextValue::Integer(0));

    // Create an infinite loop (without proper increment)
    let loop_block = Block::loop_block(
        "infinite_loop",
        "Infinite Loop",
        Condition::less_than("counter", "10")
    ).with_body("log_step").unwrap()
     .with_max_iterations(5).unwrap(); // Limit to 5 iterations

    let log_block = Block::action(
        "log_step",
        "Log Step",
        Action::log("Step ${counter}", LogLevel::Info)
    ).with_next("infinite_loop").unwrap();

    let workflow = Workflow::builder("Limited Loop")
        .block(loop_block).unwrap()
        .block(log_block).unwrap()
        .start_block("infinite_loop").unwrap()
        .build()
        .unwrap();

    let executor = WorkflowExecutor::new()
        .with_max_steps(20); // Should hit this limit

    let result = executor.execute(&workflow, context).await.unwrap();
    
    // Should complete or fail due to step limit
    // The loop should either complete normally or hit the step limit
    if !result.success {
        assert!(result.error.is_some());
        assert!(result.error.as_ref().unwrap().contains("maximum steps"));
    } else {
        // Loop completed normally due to max_iterations limit
        assert!(result.trace.len() > 0);
    }
}

#[tokio::test]
async fn test_complex_conditions() {
    let mut context = WorkflowContext::new();
    context.set_variable("age", ContextValue::Integer(25));
    context.set_variable("status", ContextValue::String("active".to_string()));
    context.set_variable("premium", ContextValue::Boolean(true));

    // Complex AND condition
    let complex_condition = Condition::and(vec![
        Condition::greater_than("age", "18"),
        Condition::equal("status", "active"),
        Condition::equal("premium", "true"),
    ]);

    let condition_block = Block::condition(
        "complex_check",
        "Complex Check",
        complex_condition
    ).with_on_true("success").unwrap()
     .with_on_false("failure").unwrap();

    let success_block = Block::action(
        "success",
        "Success",
        Action::set_variable("result", "passed")
    );

    let failure_block = Block::action(
        "failure", 
        "Failure",
        Action::set_variable("result", "failed")
    );

    let workflow = Workflow::builder("Complex Condition")
        .block(condition_block).unwrap()
        .block(success_block).unwrap()
        .block(failure_block).unwrap()
        .start_block("complex_check").unwrap()
        .build()
        .unwrap();

    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();

    assert!(result.success);
    let result_var = result.final_context.get_variable("result").unwrap();
    assert_eq!(result_var, &ContextValue::String("passed".to_string()));
}

#[tokio::test]
async fn test_data_transformations() {
    let mut context = WorkflowContext::new();
    context.set_variable("number_string", ContextValue::String("42".to_string()));
    context.set_variable("float_number", ContextValue::Float(3.14));

    let transform1 = Block::action(
        "string_to_int",
        "String to Integer",
        Action::transform(
            "number_string",
            mantiq_workflow::TransformType::ToInteger,
            "parsed_int",
            HashMap::new()
        )
    ).with_next("float_to_int").unwrap();

    let transform2 = Block::action(
        "float_to_int",
        "Float to Integer", 
        Action::transform(
            "float_number",
            mantiq_workflow::TransformType::ToInteger,
            "converted_int",
            HashMap::new()
        )
    );

    let workflow = Workflow::builder("Transform Test")
        .block(transform1).unwrap()
        .block(transform2).unwrap()
        .start_block("string_to_int").unwrap()
        .build()
        .unwrap();

    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();

    assert!(result.success);
    
    let parsed_int = result.final_context.get_variable("parsed_int").unwrap();
    assert_eq!(parsed_int, &ContextValue::Integer(42));
    
    let converted_int = result.final_context.get_variable("converted_int").unwrap();
    assert_eq!(converted_int, &ContextValue::Integer(3));
}

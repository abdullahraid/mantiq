# Mantiq Workflow

A workflow engine for the Mantiq framework that allows creating and executing workflows with actions, conditions, and loops using mantiq-models as the data layer.

## Features

- **Block-based workflow design** - Create workflows using Action, Condition, and Loop blocks
- **Built-in actions** - Model operations (load, save, create, update, delete), logging, data transformation
- **Custom actions** - Extend functionality with your own action implementations
- **Mantiq Models integration** - Use mantiq-models for type-safe data operations
- **Async execution** - Full async/await support for non-blocking operations
- **Execution tracing** - Detailed execution logs and performance metrics
- **Validation** - Comprehensive workflow and block validation
- **JSON serialization** - Full serde support for workflow persistence

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
mantiq-workflow = { path = "../mantiq-workflow" }
mantiq-models = { path = "../mantiq-models" }
tokio = { version = "1.0", features = ["full"] }
```

### Basic Example

```rust
use mantiq_models::{Field, FieldType, Model};
use mantiq_workflow::{
    Action, Block, Condition, WorkflowContext, WorkflowExecutor, 
    Workflow, ContextValue, LogLevel
};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a model
    let user_model = Model::builder("User")
        .field(Field::builder("id", FieldType::Uuid).primary_key().build())
        .field(Field::builder("email", FieldType::String).unique().build())
        .field(Field::builder("name", FieldType::String).build())
        .build()?;

    // Create context and add model
    let mut context = WorkflowContext::new();
    context.add_model(user_model);
    context.set_variable("user_email", ContextValue::String("john@example.com".to_string()));

    // Create workflow blocks
    let log_block = Block::action(
        "log_start",
        "Log Start",
        Action::log("Processing user: ${user_email}", LogLevel::Info)
    );

    let create_user_block = Block::action(
        "create_user",
        "Create User",
        Action::model_create("User", {
            let mut data = HashMap::new();
            data.insert("email".to_string(), "user_email".to_string());
            data
        }, "created_user")
    ).with_next("save_user")?;

    let save_user_block = Block::action(
        "save_user",
        "Save User",
        Action::model_save("User", "created_user", "saved_user")
    );

    // Build workflow
    let workflow = Workflow::builder("User Processing")
        .block(log_block)?
        .block(create_user_block)?
        .block(save_user_block)?
        .start_block("log_start")?
        .build()?;

    // Execute workflow
    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await?;

    println!("Workflow executed successfully: {}", result.success);
    Ok(())
}
```

## Core Concepts

### Blocks

Workflows are composed of blocks that represent different operations:

#### Action Blocks
Execute operations like model CRUD, logging, or data transformation:

```rust
let action_block = Block::action(
    "my_action",
    "My Action",
    Action::model_load("User", query_params, "loaded_user")
).with_next("next_block")?;
```

#### Condition Blocks
Branch workflow execution based on conditions:

```rust
let condition_block = Block::condition(
    "age_check",
    "Check Age",
    Condition::greater_than("user_age", "18")
).with_on_true("adult_flow")?
 .with_on_false("minor_flow")?;
```

#### Loop Blocks
Repeat execution while a condition is true:

```rust
let loop_block = Block::loop_block(
    "process_items",
    "Process Items",
    Condition::less_than("current_index", "total_items")
).with_body("process_item")?
 .with_next("completion")?
 .with_max_iterations(1000)?;
```

### Built-in Actions

#### Model Operations
- `Action::model_load()` - Load model data
- `Action::model_save()` - Save model data  
- `Action::model_create()` - Create new model instance
- `Action::model_update()` - Update existing model instance
- `Action::model_delete()` - Delete model instance

#### Utility Actions
- `Action::set_variable()` - Set context variables
- `Action::log()` - Log messages with different levels
- `Action::transform()` - Transform data between types

### Custom Actions

Implement the `CustomAction` trait to create your own actions:

```rust
use async_trait::async_trait;
use mantiq_workflow::{CustomAction, ActionResult, WorkflowContext, WorkflowResult};

#[derive(Debug)]
pub struct EmailAction {
    pub smtp_server: String,
}

#[async_trait]
impl CustomAction for EmailAction {
    async fn execute(&self, context: &mut WorkflowContext) -> WorkflowResult<ActionResult> {
        let to = context.get_variable("_param_to").unwrap();
        let subject = context.get_variable("_param_subject").unwrap();
        
        // Send email logic here
        println!("Sending email to {:?}: {:?}", to, subject);
        
        Ok(ActionResult::success())
    }

    fn validate(&self) -> WorkflowResult<()> {
        Ok(())
    }

    fn name(&self) -> &str {
        "send_email"
    }
}

// Register with executor
let mut executor = WorkflowExecutor::new();
executor.register_custom_action(Arc::new(EmailAction {
    smtp_server: "smtp.example.com".to_string(),
}));
```

### Conditions

Create complex conditions for branching and loops:

```rust
// Simple comparisons
let condition = Condition::equal("status", "active");
let condition = Condition::greater_than("age", "18");
let condition = Condition::contains("tags", "important");

// Logical combinations
let condition = Condition::and(vec![
    Condition::equal("status", "active"),
    Condition::greater_than("age", "18"),
]);

let condition = Condition::or(vec![
    Condition::is_null("deleted_at"),
    Condition::equal("status", "draft"),
]);
```

### Context and Variables

The workflow context holds variables and model definitions:

```rust
let mut context = WorkflowContext::new();

// Set variables
context.set_variable("name", ContextValue::String("John".to_string()));
context.set_variable("age", ContextValue::Integer(25));

// Add models
context.add_model(user_model);

// Access in actions and conditions
let name = context.get_variable("name");
```

### Execution and Tracing

Execute workflows and get detailed execution information:

```rust
let result = executor.execute(&workflow, context).await?;

println!("Success: {}", result.success);
println!("Steps: {}", result.trace.len());

for step in &result.trace {
    println!("{}: {} ({}ms)", 
        step.block_name, 
        step.block_type, 
        step.duration_ms
    );
}
```

## Advanced Features

### Workflow Validation

Workflows are automatically validated before execution:

```rust
// This will catch issues like:
// - Missing start blocks
// - Broken references between blocks
// - Invalid action configurations
// - Unreachable blocks

let workflow = Workflow::builder("My Workflow")
    .block(some_block)?
    .start_block("non_existent_block")?  // This will fail validation
    .build()?;
```

### Execution Limits

Configure safety limits for workflow execution:

```rust
let executor = WorkflowExecutor::new()
    .with_max_execution_time(300)  // 5 minutes
    .with_max_steps(10000);        // 10k steps
```

### Metadata and Introspection

Add metadata to workflows and blocks for documentation and tooling:

```rust
let workflow = Workflow::builder("Data Pipeline")
    .metadata("author", serde_json::Value::String("Team".to_string()))
    .metadata("version", serde_json::Value::String("2.1.0".to_string()))
    .build()?;

let block = Block::action("process", "Process Data", action)
    .with_metadata("category", serde_json::Value::String("data".to_string()));
```

## Examples

See the `examples/` directory for complete working examples:

- `basic_workflow.rs` - Basic workflow with model operations and conditions
- `custom_action.rs` - Custom actions for email and validation

## Error Handling

The library uses comprehensive error types for debugging:

```rust
use mantiq_workflow::{WorkflowError, WorkflowResult};

match result {
    Ok(execution_result) => {
        if !execution_result.success {
            println!("Workflow failed: {}", execution_result.error.unwrap());
        }
    }
    Err(WorkflowError::ValidationError(msg)) => {
        println!("Validation error: {}", msg);
    }
    Err(WorkflowError::ActionError(msg)) => {
        println!("Action error: {}", msg);
    }
    // ... handle other error types
}
```

## Integration with Mantiq Models

This library is designed to work seamlessly with mantiq-models:

```rust
// Define models with mantiq-models
let post_model = Model::builder("Post")
    .field(Field::builder("id", FieldType::Uuid).primary_key().build())
    .field(Field::builder("title", FieldType::String).build())
    .field(Field::builder("content", FieldType::String).build())
    .build()?;

// Use in workflows
context.add_model(post_model);

let create_post = Action::model_create("Post", {
    let mut data = HashMap::new();
    data.insert("title", "post_title");
    data.insert("content", "post_content");
    data
}, "created_post");
```

## License

MIT License - see LICENSE file for details.

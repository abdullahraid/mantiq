//! Example demonstrating connector usage with workflows
//! 
//! This example shows how to:
//! 1. Create database and API connectors
//! 
//! This example shows how to:
//! 1. Create database and API connectors
//! 2. Add them to a workflow context
//! 3. Use connectors in model actions
//! 4. Test connector connections

use mantiq_workflow::{
    WorkflowBuilder, WorkflowContext, WorkflowExecutor, Action, Block, 
    DatabaseConnector, ApiConnector, ContextValue
};
use mantiq_models::{ModelBuilder, FieldType, Field};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Mantiq Workflow Connector Usage Example ===\n");

    // Create a workflow context
    let mut context = WorkflowContext::new();

    // 1. Create database connectors for different databases
    println!("1. Creating database connectors...");
    
    let primary_db = DatabaseConnector::postgresql(
        "primary_db",
        "localhost",
        5432,
        "mantiq_primary",
        "admin",
        "password123",
    );
    
    let analytics_db = DatabaseConnector::postgresql(
        "analytics_db", 
        "analytics.example.com",
        5432,
        "mantiq_analytics",
        "readonly_user",
        "readonly_pass",
    );

    // 2. Create API connectors for external services
    println!("2. Creating API connectors...");
    
    let stripe_api = ApiConnector::rest_api_key(
        "stripe_api",
        "https://api.stripe.com/v1",
        "sk_test_123456789",
    );
    
    let slack_api = ApiConnector::rest_bearer_token(
        "slack_api",
        "https://slack.com/api",
        "xoxb-your-bot-token",
    );

    // 3. Add connectors to the context
    println!("3. Adding connectors to workflow context...");
    
    context.add_connector(Box::new(primary_db))?;
    context.add_connector(Box::new(analytics_db))?;
    context.add_connector(Box::new(stripe_api))?;
    context.add_connector(Box::new(slack_api))?;

    // 4. Test all connections
    println!("4. Testing connector connections...");
    match context.test_all_connections().await {
        Ok(()) => println!("✓ All connectors tested successfully"),
        Err(e) => println!("✗ Connection test failed: {}", e),
    }

    // 5. List available connectors
    println!("\n5. Available connectors:");
    for connector_name in context.list_connectors() {
        if let Some(connector) = context.get_connector(&connector_name) {
            println!("   - {} (type: {})", connector.name(), connector.connector_type());
        }
    }

    // 6. Create a simple model for demonstration
    println!("\n6. Creating User model...");
    let mut id_field = Field::new("id", FieldType::Uuid);
    id_field.pk = true;
    let name_field = Field::new("name", FieldType::String);
    let mut email_field = Field::new("email", FieldType::String);
    email_field.unique = true;
    let created_at_field = Field::new("created_at", FieldType::DateTime);
    
    let user_model = ModelBuilder::new("User")
        .field(id_field)
        .field(name_field)
        .field(email_field)
        .field(created_at_field)
        .build()?;
    
    context.add_model(user_model);

    // 7. Create a workflow that uses connectors
    println!("7. Creating workflow with connector-aware actions...");
    
    let create_block = Block::action(
        "create_user",
        "create_user",
        Action::model_create_with_connector(
            "User",
            {
                let mut input_data = HashMap::new();
                input_data.insert("name".to_string(), "user_name".to_string());
                input_data.insert("email".to_string(), "user_email".to_string());
                input_data
            },
            "created_user",
            "primary_db",
        )
    ).with_next("load_user").unwrap();
    
    let load_block = Block::action(
        "load_user",
        "load_user",
        Action::model_load_with_connector(
            "User",
            {
                let mut query = HashMap::new();
                query.insert("email".to_string(), "user_email".to_string());
                query
            },
            "loaded_user",
            "analytics_db", // Use analytics database connector for reading
        )
    );
    
    let workflow = WorkflowBuilder::new("connector_demo")
        .description("Demonstrates connector usage in workflows")
        .block(create_block)
        .unwrap()
        .block(load_block)
        .unwrap()
        .start_block("create_user")
        .unwrap()
        .build()?;

    // 8. Set up input variables
    println!("8. Setting up input variables...");
    context.set_variable("user_name", ContextValue::String("John Doe".to_string()));
    context.set_variable("user_email", ContextValue::String("john.doe@example.com".to_string()));

    // 9. Demonstrate connector configuration serialization
    println!("\n9. Connector configuration (for persistence):");
    let config = context.connectors.to_config();
    println!("{}", serde_json::to_string_pretty(&config)?);

    // 10. Execute the workflow
    println!("\n10. Executing workflow...");
    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await?;

    // 11. Display results
    println!("\n11. Workflow execution results:");
    println!("Success: {}", result.success);
    println!("Execution ID: {}", result.execution_id);

    if let Some(created_user) = result.final_context.get_variable("created_user") {
        println!("\nCreated user: {}", serde_json::to_string_pretty(&created_user.to_json())?);
    }

    if let Some(loaded_user) = result.final_context.get_variable("loaded_user") {
        println!("\nLoaded user: {}", serde_json::to_string_pretty(&loaded_user.to_json())?);
    }

    println!("\n=== Example completed successfully! ===");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connector_creation_and_validation() {
        // Test database connector creation
        let db_conn = DatabaseConnector::postgresql(
            "test_db",
            "localhost",
            5432,
            "test",
            "user",
            "pass",
        );
        
        assert_eq!(db_conn.name(), "test_db");
        assert_eq!(db_conn.connector_type(), "database");
        assert!(db_conn.test_connection().await.is_ok());

        // Test API connector creation
        let api_conn = ApiConnector::rest_api_key(
            "test_api",
            "https://api.example.com",
            "test_key",
        );
        
        assert_eq!(api_conn.name(), "test_api");
        assert_eq!(api_conn.connector_type(), "api");
        assert!(api_conn.test_connection().await.is_ok());
    }

    #[tokio::test]
    async fn test_connector_manager() {
        let mut context = WorkflowContext::new();
        
        // Add connectors
        let db_conn = DatabaseConnector::postgresql(
            "test_db",
            "localhost",
            5432,
            "test",
            "user",
            "pass",
        );
        
        context.add_connector(Box::new(db_conn)).unwrap();
        
        // Test retrieval
        assert!(context.get_connector("test_db").is_some());
        assert!(context.get_connector("nonexistent").is_none());
        
        // Test listing
        let connectors = context.list_connectors();
        assert_eq!(connectors.len(), 1);
        assert!(connectors.contains(&"test_db".to_string()));
        
        // Test removal
        let removed = context.remove_connector("test_db");
        assert!(removed.is_some());
        assert!(context.get_connector("test_db").is_none());
    }
}

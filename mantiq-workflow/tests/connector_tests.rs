//! Integration tests for connector functionality

use mantiq_workflow::{
    WorkflowBuilder, WorkflowContext, WorkflowExecutor, Action, Block,
    DatabaseConnector, ApiConnector, DatabaseConfig,
    ContextValue, WorkflowError, Connector,
};
use mantiq_models::{ModelBuilder, FieldType, Field};
use std::collections::HashMap;

#[tokio::test]
async fn test_database_connector_creation() {
    let connector = DatabaseConnector::postgresql(
        "test_postgres",
        "localhost",
        5432,
        "testdb",
        "testuser",
        "testpass",
    );
    
    assert_eq!(connector.name(), "test_postgres");
    assert_eq!(connector.connector_type(), "database");
    assert_eq!(connector.database_type, "postgresql");
    
    // Test connection validation
    let result = connector.test_connection().await;
    assert!(result.is_ok());
    
    // Test connection string generation
    let conn_str = connector.connection_string();
    assert!(conn_str.contains("postgresql://"));
    assert!(conn_str.contains("testuser:testpass"));
    assert!(conn_str.contains("localhost:5432"));
    assert!(conn_str.contains("testdb"));
}

#[tokio::test]
async fn test_api_connector_creation() {
    let connector = ApiConnector::rest_api_key(
        "test_api",
        "https://api.example.com",
        "test_api_key",
    );
    
    assert_eq!(connector.name(), "test_api");
    assert_eq!(connector.connector_type(), "api");
    assert_eq!(connector.service_type, "rest");
    
    // Test connection validation
    let result = connector.test_connection().await;
    assert!(result.is_ok());
    
    // Test auth header generation
    let auth_header = connector.auth_header();
    assert!(auth_header.is_some());
    let (header, value) = auth_header.unwrap();
    assert_eq!(header, "X-API-Key");
    assert_eq!(value, "test_api_key");
}

#[tokio::test]
async fn test_bearer_token_connector() {
    let connector = ApiConnector::rest_bearer_token(
        "bearer_api",
        "https://api.bearer.com",
        "bearer_token_123",
    );
    
    let auth_header = connector.auth_header();
    assert!(auth_header.is_some());
    let (header, value) = auth_header.unwrap();
    assert_eq!(header, "Authorization");
    assert_eq!(value, "Bearer bearer_token_123");
}

#[tokio::test]
async fn test_connector_manager() {
    let mut context = WorkflowContext::new();
    
    // Test adding connectors
    let db_conn = DatabaseConnector::postgresql(
        "primary_db",
        "localhost",
        5432,
        "primary",
        "user",
        "pass",
    );
    
    let api_conn = ApiConnector::rest_api_key(
        "external_api",
        "https://api.external.com",
        "api_key",
    );
    
    context.add_connector(Box::new(db_conn)).unwrap();
    context.add_connector(Box::new(api_conn)).unwrap();
    
    // Test retrieval
    assert!(context.get_connector("primary_db").is_some());
    assert!(context.get_connector("external_api").is_some());
    assert!(context.get_connector("nonexistent").is_none());
    
    // Test listing
    let connectors = context.list_connectors();
    assert_eq!(connectors.len(), 2);
    assert!(connectors.contains(&"primary_db".to_string()));
    assert!(connectors.contains(&"external_api".to_string()));
    
    // Test duplicate prevention
    let duplicate_conn = DatabaseConnector::postgresql(
        "primary_db", // Same name
        "other.host.com",
        5432,
        "other",
        "user",
        "pass",
    );
    
    let result = context.add_connector(Box::new(duplicate_conn));
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), WorkflowError::ConnectorError(_)));
}

#[tokio::test]
async fn test_connector_validation_in_actions() {
    let mut context = WorkflowContext::new();
    
    // Add a model
    let mut id_field = Field::new("id", FieldType::Uuid);
    id_field.pk = true;
    let name_field = Field::new("name", FieldType::String);
    let email_field = Field::new("email", FieldType::String);
    
    let user_model = ModelBuilder::new("User")
        .field(id_field)
        .field(name_field)
        .field(email_field)
        .build()
        .unwrap();
    
    context.add_model(user_model);
    
    // Add a connector
    let db_conn = DatabaseConnector::postgresql(
        "test_db",
        "localhost",
        5432,
        "test",
        "user",
        "pass",
    );
    
    context.add_connector(Box::new(db_conn)).unwrap();
    
    // Create workflow with valid connector
    let workflow = WorkflowBuilder::new("test_workflow")
        .block(Block::action(
            "create_user",
            "create_user",
            Action::model_create_with_connector(
                "User",
                {
                    let mut input_data = HashMap::new();
                    input_data.insert("name".to_string(), "test_name".to_string());
                    input_data.insert("email".to_string(), "test_email".to_string());
                    input_data
                },
                "created_user",
                "test_db", // Valid connector
            )
        ))
        .unwrap()
        .start_block("create_user")
        .unwrap()
        .build()
        .unwrap();
    
    // Set up variables
    context.set_variable("test_name", ContextValue::String("John Doe".to_string()));
    context.set_variable("test_email", ContextValue::String("john@example.com".to_string()));
    
    // Execute workflow - should succeed
    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();
    
    // Check that the action was executed with the connector
    let created_user = result.final_context.get_variable("created_user").unwrap();
    let user_json = created_user.to_json();
    assert!(user_json.get("connector").is_some());
}

#[tokio::test]
async fn test_invalid_connector_in_action() {
    let mut context = WorkflowContext::new();
    
    // Add a model but no connector
    let mut id_field = Field::new("id", FieldType::Uuid);
    id_field.pk = true;
    let name_field = Field::new("name", FieldType::String);
    
    let user_model = ModelBuilder::new("User")
        .field(id_field)
        .field(name_field)
        .build()
        .unwrap();
    
    context.add_model(user_model);
    
    // Create workflow with invalid connector
    let workflow = WorkflowBuilder::new("test_workflow")
        .block(Block::action(
            "create_user",
            "create_user",
            Action::model_create_with_connector(
                "User",
                {
                    let mut input_data = HashMap::new();
                    input_data.insert("name".to_string(), "test_name".to_string());
                    input_data
                },
                "created_user",
                "nonexistent_db", // Invalid connector
            )
        ))
        .unwrap()
        .start_block("create_user")
        .unwrap()
        .build()
        .unwrap();
    
    // Set up variables
    context.set_variable("test_name", ContextValue::String("John Doe".to_string()));
    
    // Execute workflow - should fail
    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await;
    
    // The workflow should succeed but the action should fail during execution
    assert!(result.is_ok());
    let execution_result = result.unwrap();
    assert!(!execution_result.success);
    
    // Verify it's a connector error in the execution result
    assert!(execution_result.error.is_some());
    if let Some(error_msg) = execution_result.error {
        assert!(error_msg.contains("nonexistent_db"));
        assert!(error_msg.contains("not found"));
    }
}

#[tokio::test]
async fn test_connector_configuration_serialization() {
    let mut context = WorkflowContext::new();
    
    // Add various connectors
    let postgres_conn = DatabaseConnector::postgresql(
        "postgres_main",
        "localhost",
        5432,
        "maindb",
        "admin",
        "secret",
    );
    
    let api_conn = ApiConnector::rest_api_key(
        "stripe_api",
        "https://api.stripe.com/v1",
        "sk_test_123",
    );
    
    context.add_connector(Box::new(postgres_conn)).unwrap();
    context.add_connector(Box::new(api_conn)).unwrap();
    
    // Test configuration serialization
    let config = context.connectors.to_config();
    
    // Verify structure
    assert!(config.get("connectors").is_some());
    let connectors = config.get("connectors").unwrap().as_object().unwrap();
    
    // Verify postgres connector
    assert!(connectors.get("postgres_main").is_some());
    let postgres_config = connectors.get("postgres_main").unwrap();
    assert_eq!(postgres_config.get("type").unwrap(), "database");
    assert_eq!(postgres_config.get("name").unwrap(), "postgres_main");
    
    // Verify API connector
    assert!(connectors.get("stripe_api").is_some());
    let api_config = connectors.get("stripe_api").unwrap();
    assert_eq!(api_config.get("type").unwrap(), "api");
    assert_eq!(api_config.get("name").unwrap(), "stripe_api");
    
    // Verify sensitive data is not serialized
    let postgres_inner_config = postgres_config.get("config").unwrap();
    assert!(postgres_inner_config.get("password").is_none()); // Should not be serialized
    
    let api_inner_config = api_config.get("config").unwrap();
    assert!(api_inner_config.get("api_key").is_none()); // Should not be serialized
}

#[tokio::test]
async fn test_connection_testing() {
    let mut context = WorkflowContext::new();
    
    // Add valid connectors
    let db_conn = DatabaseConnector::postgresql(
        "valid_db",
        "localhost",
        5432,
        "testdb",
        "user",
        "pass",
    );
    
    let api_conn = ApiConnector::rest_api_key(
        "valid_api",
        "https://api.example.com",
        "valid_key",
    );
    
    context.add_connector(Box::new(db_conn)).unwrap();
    context.add_connector(Box::new(api_conn)).unwrap();
    
    // Test all connections
    let result = context.test_all_connections().await;
    assert!(result.is_ok());
    
    // Add an invalid connector
    let invalid_conn = DatabaseConnector::new(
        "invalid_db",
        "postgresql",
        DatabaseConfig {
            host: "".to_string(), // Invalid: empty host
            port: 5432,
            database: "test".to_string(),
            username: "user".to_string(),
            password: "pass".to_string(),
            ssl_mode: None,
            connection_timeout: None,
            max_connections: None,
        },
    );
    
    context.add_connector(Box::new(invalid_conn)).unwrap();
    
    // Test all connections - should fail now
    let result = context.test_all_connections().await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_model_actions_with_connectors() {
    let mut context = WorkflowContext::new();
    
    // Setup model and connector
    let mut id_field = Field::new("id", FieldType::Uuid);
    id_field.pk = true;
    let name_field = Field::new("name", FieldType::String);
    let price_field = Field::new("price", FieldType::Float);
    
    let product_model = ModelBuilder::new("Product")
        .field(id_field)
        .field(name_field)
        .field(price_field)
        .build()
        .unwrap();
    
    context.add_model(product_model);
    
    let db_conn = DatabaseConnector::postgresql(
        "products_db",
        "localhost",
        5432,
        "products",
        "user",
        "pass",
    );
    
    context.add_connector(Box::new(db_conn)).unwrap();
    
    // Test all model operations with connectors
    let create_block = Block::action(
        "create_product",
        "create_product",
        Action::model_create_with_connector(
            "Product",
            {
                let mut input_data = HashMap::new();
                input_data.insert("name".to_string(), "product_name".to_string());
                input_data.insert("price".to_string(), "product_price".to_string());
                input_data
            },
            "created_product",
            "products_db",
        )
    ).with_next("load_product").unwrap();
    
    let load_block = Block::action(
        "load_product",
        "load_product",
        Action::model_load_with_connector(
            "Product",
            {
                let mut query = HashMap::new();
                query.insert("name".to_string(), "product_name".to_string());
                query
            },
            "loaded_product",
            "products_db",
        )
    );
    
    let workflow = WorkflowBuilder::new("product_operations")
        .block(create_block)
        .unwrap()
        .block(load_block)
        .unwrap()
        .start_block("create_product")
        .unwrap()
        .build()
        .unwrap();
    
    // Set up variables
    context.set_variable("product_name", ContextValue::String("Test Product".to_string()));
    context.set_variable("product_price", ContextValue::Float(29.99));
    
    // Execute workflow
    let executor = WorkflowExecutor::new();
    let result = executor.execute(&workflow, context).await.unwrap();
    
    assert!(result.success);
    assert_eq!(result.trace.len(), 2);
    
    // Verify results
    let created_product = result.final_context.get_variable("created_product").unwrap();
    let loaded_product = result.final_context.get_variable("loaded_product").unwrap();
    let created_json = created_product.to_json();
    assert!(created_json.get("connector").is_some());
    
    let loaded_json = loaded_product.to_json();
    assert!(loaded_json.get("connector").is_some());
}

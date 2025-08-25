//! Basic usage example for mantiq-models

use mantiq_models::{Field, FieldType, Model, Relationship};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a User model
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
                .metadata("max_length", serde_json::Value::Number(255.into()))
                .build()
        )
        .field(
            Field::builder("name", FieldType::String)
                .indexed()
                .build()
        )
        .field(
            Field::builder("created_at", FieldType::DateTime)
                .default(serde_json::json!("now()"))
                .build()
        )
        .field(
            Field::builder("avatar", FieldType::File)
                .optional()
                .metadata("storage_hint", serde_json::Value::String("avatars".to_string()))
                .build()
        )
        .relationship(Relationship::has_many("posts", "Post"))
        .relationship(Relationship::has_one("profile", "Profile"))
        .build()?;

    // Create a Post model
    let post_model = Model::builder("Post")
        .field(
            Field::builder("id", FieldType::Uuid)
                .primary_key()
                .build()
        )
        .field(
            Field::builder("title", FieldType::String)
                .indexed()
                .build()
        )
        .field(
            Field::builder("content", FieldType::String)
                .build()
        )
        .field(
            Field::builder("published", FieldType::Boolean)
                .default(serde_json::Value::Bool(false))
                .build()
        )
        .field(
            Field::builder("user_id", FieldType::Uuid)
                .indexed()
                .build()
        )
        .field(
            Field::builder("tags", FieldType::Array(Box::new(FieldType::String)))
                .optional()
                .build()
        )
        .relationship(
            Relationship::belongs_to("user", "User")
                .with_foreign_key("user_id")
                .required()
        )
        .relationship(
            Relationship::many_to_many("categories", "Category", "post_categories", "post_id", "category_id")
        )
        .build()?;

    // Create a Profile model
    let profile_model = Model::builder("Profile")
        .field(
            Field::builder("id", FieldType::Uuid)
                .primary_key()
                .build()
        )
        .field(
            Field::builder("user_id", FieldType::Uuid)
                .unique()
                .indexed()
                .build()
        )
        .field(
            Field::builder("bio", FieldType::String)
                .optional()
                .build()
        )
        .field(
            Field::builder("website", FieldType::String)
                .optional()
                .build()
        )
        .field(
            Field::builder("settings", FieldType::Json)
                .default(serde_json::json!({}))
                .build()
        )
        .relationship(
            Relationship::belongs_to("user", "User")
                .with_foreign_key("user_id")
                .required()
        )
        .build()?;

    // Print model information
    println!("=== User Model ===");
    println!("Name: {}", user_model.name);
    println!("Fields: {}", user_model.fields.len());
    println!("Primary Keys: {}", user_model.primary_keys().len());
    println!("Relationships: {}", user_model.relationships.len());

    println!("\n=== Post Model ===");
    println!("Name: {}", post_model.name);
    println!("Fields: {}", post_model.fields.len());

    println!("\n=== Profile Model ===");
    println!("Name: {}", profile_model.name);
    println!("Fields: {}", profile_model.fields.len());

    // Example of creating actual model instances with data
    println!("\n=== Creating Model Instances ===");
    
    // Create a user instance
    let user_data = serde_json::json!({
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "email": "john.doe@example.com",
        "name": "John Doe",
        "created_at": "2023-01-15T10:30:00Z",
        "avatar": null
    });
    
    println!("User Instance:");
    println!("{}", serde_json::to_string_pretty(&user_data)?);
    
    // Create a post instance
    let post_data = serde_json::json!({
        "id": "550e8400-e29b-41d4-a716-446655440001",
        "title": "Getting Started with Mantiq",
        "content": "This is a comprehensive guide to using the Mantiq framework...",
        "published": true,
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "tags": ["tutorial", "mantiq", "rust"]
    });
    
    println!("\nPost Instance:");
    println!("{}", serde_json::to_string_pretty(&post_data)?);
    
    // Create a profile instance
    let profile_data = serde_json::json!({
        "id": "550e8400-e29b-41d4-a716-446655440002",
        "user_id": "550e8400-e29b-41d4-a716-446655440000",
        "bio": "Software engineer passionate about Rust and distributed systems",
        "website": "https://johndoe.dev",
        "settings": {
            "theme": "dark",
            "notifications": true,
            "privacy": "public"
        }
    });
    
    println!("\nProfile Instance:");
    println!("{}", serde_json::to_string_pretty(&profile_data)?);

    // Serialize models to JSON (useful for schema definition)
    let user_json = serde_json::to_string_pretty(&user_model)?;
    println!("\n=== User Model Schema ===");
    println!("{}", user_json);

    Ok(())
}

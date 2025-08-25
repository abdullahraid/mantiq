# Mantiq Models

A completely data source agnostic library for defining data models with fields and types. This library provides the foundational building blocks for the Mantiq framework - whether you store your data in JSON files, databases, or any other storage system.

## Features

- **Data Source Agnostic**: Define models without being tied to a specific database or storage system
- **Rich Field Types**: Support for strings, numbers, UUIDs, dates, JSON, files, arrays, and more
- **Relationships**: Define relationships between models (has-one, has-many, belongs-to, many-to-many)
- **Validation**: Built-in model validation with helpful error messages
- **Metadata Support**: Attach custom metadata to models and fields
- **Fluent API**: Easy-to-use builder pattern for creating models and fields
- **Serialization**: Full serde support for JSON serialization/deserialization

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
mantiq-models = "0.1.0"
```

## Basic Usage

```rust
use mantiq_models::{Field, FieldType, Model, Relationship};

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
            .build()
    )
    .field(
        Field::builder("name", FieldType::String)
            .indexed()
            .build()
    )
    .relationship(Relationship::has_many("posts", "Post"))
    .build()?;
```

## Field Types

The library supports the following field types:

- `String` - Text fields
- `Integer` - Whole numbers
- `Float` - Decimal numbers
- `Boolean` - True/false values
- `Uuid` - UUID fields
- `DateTime` - Date and time
- `Date` - Date only
- `Time` - Time only
- `Json` - JSON data
- `Binary` - Binary data
- `File` - File references
- `Array(T)` - Arrays of other types
- `Optional(T)` - Nullable versions of other types

## Field Properties

Fields can have various properties:

- `primary_key()` - Mark as primary key
- `indexed()` - Storage hint for indexing
- `unique()` - Enforce uniqueness
- `required()` / `optional()` - Set nullability
- `default(value)` - Set default value
- `metadata(key, value)` - Add custom metadata

## Relationships

Define relationships between models:

```rust
// One-to-many
Relationship::has_many("posts", "Post")

// Many-to-one
Relationship::belongs_to("user", "User")
    .with_foreign_key("user_id")
    .required()

// One-to-one
Relationship::has_one("profile", "Profile")

// Many-to-many
Relationship::many_to_many("tags", "Tag", "post_tags", "post_id", "tag_id")
```

## Model Validation

Models are automatically validated when built:

```rust
let model = Model::builder("User")
    .field(Field::builder("id", FieldType::Uuid).primary_key().build())
    .build()?; // Returns Result<Model, ModelValidationError>
```

Validation checks for:
- Non-empty model name
- At least one field
- No duplicate field names
- At least one primary key

## Examples

See the `examples/` directory for complete usage examples:

```bash
cargo run --example basic_usage
```

## JSON Serialization

Models can be serialized to/from JSON for use in configuration files or APIs:

```rust
let json = serde_json::to_string_pretty(&model)?;
let model: Model = serde_json::from_str(&json)?;
```

This makes it easy to define models in JSON format and load them at runtime, which is useful for the Mantiq IR (Intermediate Representation) system.

## License

MIT

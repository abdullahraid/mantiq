//! Field definitions for Mantiq models

use crate::types::FieldType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a field in a Mantiq model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    /// The name of the field
    pub name: String,
    /// The type of the field
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// Whether this field is a primary key
    #[serde(default)]
    pub pk: bool,
    /// Whether this field should be indexed (storage agnostic hint)
    #[serde(default)]
    pub index: bool,
    /// Whether this field is unique
    #[serde(default)]
    pub unique: bool,
    /// Whether this field is required (not nullable)
    #[serde(default = "default_required")]
    pub required: bool,
    /// Default value for the field (as JSON)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    /// Additional metadata for the field
    #[serde(flatten)]
    pub metadata: HashMap<String, serde_json::Value>,
}

fn default_required() -> bool {
    true
}

impl Field {
    /// Create a new field with the given name and type
    pub fn new(name: impl Into<String>, field_type: FieldType) -> Self {
        Self {
            name: name.into(),
            field_type,
            pk: false,
            index: false,
            unique: false,
            required: true,
            default: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a builder for this field
    pub fn builder(name: impl Into<String>, field_type: FieldType) -> FieldBuilder {
        FieldBuilder::new(name, field_type)
    }

    /// Check if this field is nullable
    pub fn is_nullable(&self) -> bool {
        !self.required || self.field_type.is_nullable()
    }

    /// Set metadata for this field
    pub fn set_metadata(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.metadata.insert(key.into(), value);
    }

    /// Get metadata for this field
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }
}

/// Builder for creating fields with a fluent API
#[derive(Debug)]
pub struct FieldBuilder {
    field: Field,
}

impl FieldBuilder {
    /// Create a new field builder
    pub fn new(name: impl Into<String>, field_type: FieldType) -> Self {
        Self {
            field: Field::new(name, field_type),
        }
    }

    /// Mark this field as a primary key
    pub fn primary_key(mut self) -> Self {
        self.field.pk = true;
        self.field.required = true;
        self.field.unique = true;
        self
    }

    /// Mark this field as indexed (storage agnostic hint)
    pub fn indexed(mut self) -> Self {
        self.field.index = true;
        self
    }

    /// Mark this field as unique
    pub fn unique(mut self) -> Self {
        self.field.unique = true;
        self
    }

    /// Mark this field as optional (nullable)
    pub fn optional(mut self) -> Self {
        self.field.required = false;
        self
    }

    /// Mark this field as required (not nullable)
    pub fn required(mut self) -> Self {
        self.field.required = true;
        self
    }

    /// Set a default value for this field
    pub fn default(mut self, value: serde_json::Value) -> Self {
        self.field.default = Some(value);
        self
    }

    /// Add metadata to this field
    pub fn metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.field.metadata.insert(key.into(), value);
        self
    }

    /// Build the field
    pub fn build(self) -> Field {
        self.field
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FieldType;

    #[test]
    fn test_field_creation() {
        let field = Field::new("name", FieldType::String);
        assert_eq!(field.name, "name");
        assert_eq!(field.field_type, FieldType::String);
        assert!(!field.pk);
        assert!(!field.index);
        assert!(field.required);
    }

    #[test]
    fn test_field_builder() {
        let field = Field::builder("id", FieldType::Uuid)
            .primary_key()
            .build();
        
        assert_eq!(field.name, "id");
        assert_eq!(field.field_type, FieldType::Uuid);
        assert!(field.pk);
        assert!(field.unique);
        assert!(field.required);
    }

    #[test]
    fn test_field_builder_with_metadata() {
        let field = Field::builder("title", FieldType::String)
            .indexed()
            .metadata("max_length", serde_json::Value::Number(255.into()))
            .build();
        
        assert_eq!(field.name, "title");
        assert!(field.index);
        assert_eq!(field.get_metadata("max_length"), Some(&serde_json::Value::Number(255.into())));
    }
}

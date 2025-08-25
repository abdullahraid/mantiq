//! Model definitions for Mantiq

use crate::field::Field;
use crate::relationships::Relationship;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a data model in the Mantiq framework
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    /// The name of the model
    pub name: String,
    /// The fields that make up this model
    pub fields: Vec<Field>,
    /// Relationships to other models
    #[serde(default)]
    pub relationships: Vec<Relationship>,
    /// Additional metadata for the model
    #[serde(flatten)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Model {
    /// Create a new model with the given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            fields: Vec::new(),
            relationships: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Create a builder for this model
    pub fn builder(name: impl Into<String>) -> ModelBuilder {
        ModelBuilder::new(name)
    }


    /// Add a field to this model
    pub fn add_field(&mut self, field: Field) {
        self.fields.push(field);
    }

    /// Add a relationship to this model
    pub fn add_relationship(&mut self, relationship: Relationship) {
        self.relationships.push(relationship);
    }

    /// Get a field by name
    pub fn get_field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// Get a mutable reference to a field by name
    pub fn get_field_mut(&mut self, name: &str) -> Option<&mut Field> {
        self.fields.iter_mut().find(|f| f.name == name)
    }

    /// Get all primary key fields
    pub fn primary_keys(&self) -> Vec<&Field> {
        self.fields.iter().filter(|f| f.pk).collect()
    }

    /// Get all indexed fields
    pub fn indexed_fields(&self) -> Vec<&Field> {
        self.fields.iter().filter(|f| f.index).collect()
    }

    /// Get all unique fields
    pub fn unique_fields(&self) -> Vec<&Field> {
        self.fields.iter().filter(|f| f.unique).collect()
    }

    /// Set metadata for this model
    pub fn set_metadata(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.metadata.insert(key.into(), value);
    }

    /// Get metadata for this model
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Validate the model structure
    pub fn validate(&self) -> Result<(), ModelValidationError> {
        if self.name.is_empty() {
            return Err(ModelValidationError::EmptyName);
        }

        if self.fields.is_empty() {
            return Err(ModelValidationError::NoFields);
        }

        // Check for duplicate field names
        let mut field_names = std::collections::HashSet::new();
        for field in &self.fields {
            if !field_names.insert(&field.name) {
                return Err(ModelValidationError::DuplicateField(field.name.clone()));
            }
        }

        // Validate that we have at most one primary key (or a composite key)
        let pk_count = self.fields.iter().filter(|f| f.pk).count();
        if pk_count == 0 {
            return Err(ModelValidationError::NoPrimaryKey);
        }

        Ok(())
    }
}

/// Builder for creating models with a fluent API
#[derive(Debug)]
pub struct ModelBuilder {
    model: Model,
}

impl ModelBuilder {
    /// Create a new model builder
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            model: Model::new(name),
        }
    }


    /// Add a field to this model
    pub fn field(mut self, field: Field) -> Self {
        self.model.fields.push(field);
        self
    }

    /// Add multiple fields to this model
    pub fn fields(mut self, fields: Vec<Field>) -> Self {
        self.model.fields.extend(fields);
        self
    }

    /// Add a relationship to this model
    pub fn relationship(mut self, relationship: Relationship) -> Self {
        self.model.relationships.push(relationship);
        self
    }

    /// Add metadata to this model
    pub fn metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.model.metadata.insert(key.into(), value);
        self
    }

    /// Build the model
    pub fn build(self) -> Result<Model, ModelValidationError> {
        self.model.validate()?;
        Ok(self.model)
    }

    /// Build the model without validation
    pub fn build_unchecked(self) -> Model {
        self.model
    }
}

/// Errors that can occur during model validation
#[derive(Debug, Clone, PartialEq)]
pub enum ModelValidationError {
    /// Model name is empty
    EmptyName,
    /// Model has no fields
    NoFields,
    /// Duplicate field name
    DuplicateField(String),
    /// Model has no primary key
    NoPrimaryKey,
}

impl std::fmt::Display for ModelValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelValidationError::EmptyName => write!(f, "Model name cannot be empty"),
            ModelValidationError::NoFields => write!(f, "Model must have at least one field"),
            ModelValidationError::DuplicateField(name) => {
                write!(f, "Duplicate field name: {}", name)
            }
            ModelValidationError::NoPrimaryKey => write!(f, "Model must have a primary key"),
        }
    }
}

impl std::error::Error for ModelValidationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Field;
    use crate::types::FieldType;

    #[test]
    fn test_model_creation() {
        let model = Model::new("User");
        assert_eq!(model.name, "User");
        assert!(model.fields.is_empty());
    }

    #[test]
    fn test_model_builder() {
        let id_field = Field::builder("id", FieldType::Uuid).primary_key().build();
        let name_field = Field::builder("name", FieldType::String).indexed().build();

        let model = Model::builder("User")
            .field(id_field)
            .field(name_field)
            .build()
            .unwrap();

        assert_eq!(model.name, "User");
        assert_eq!(model.fields.len(), 2);
        assert_eq!(model.primary_keys().len(), 1);
        assert_eq!(model.indexed_fields().len(), 1);
    }

    #[test]
    fn test_model_validation() {
        // Valid model
        let id_field = Field::builder("id", FieldType::Uuid).primary_key().build();
        let model = Model::builder("User").field(id_field).build();
        assert!(model.is_ok());

        // Empty name
        let model = Model::builder("").build();
        assert!(matches!(model, Err(ModelValidationError::EmptyName)));

        // No fields
        let model = Model::builder("User").build();
        assert!(matches!(model, Err(ModelValidationError::NoFields)));

        // No primary key
        let field = Field::builder("name", FieldType::String).build();
        let model = Model::builder("User").field(field).build();
        assert!(matches!(model, Err(ModelValidationError::NoPrimaryKey)));
    }

    #[test]
    fn test_duplicate_field_validation() {
        let field1 = Field::builder("name", FieldType::String).primary_key().build();
        let field2 = Field::builder("name", FieldType::String).build();

        let model = Model::builder("User").field(field1).field(field2).build();
        assert!(matches!(
            model,
            Err(ModelValidationError::DuplicateField(_))
        ));
    }
}

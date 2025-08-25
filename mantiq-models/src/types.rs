//! Core data types for Mantiq models

use serde::{Deserialize, Serialize};

/// Represents the different field types supported by Mantiq models
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    /// String/text field
    String,
    /// Integer field
    Integer,
    /// Floating point number
    Float,
    /// Boolean field
    Boolean,
    /// UUID field
    Uuid,
    /// Date and time field
    DateTime,
    /// Date only field
    Date,
    /// Time only field
    Time,
    /// JSON field for structured data
    Json,
    /// Binary data field
    Binary,
    /// File reference field
    File,
    /// Array of another type
    Array(Box<FieldType>),
    /// Optional/nullable version of another type
    Optional(Box<FieldType>),
}

impl FieldType {
    /// Check if this field type is nullable
    pub fn is_nullable(&self) -> bool {
        matches!(self, FieldType::Optional(_))
    }

    /// Get the inner type if this is an Optional or Array
    pub fn inner_type(&self) -> Option<&FieldType> {
        match self {
            FieldType::Optional(inner) => Some(inner),
            FieldType::Array(inner) => Some(inner),
            _ => None,
        }
    }

    /// Make this field type optional
    pub fn optional(self) -> Self {
        FieldType::Optional(Box::new(self))
    }

    /// Make this field type an array
    pub fn array(self) -> Self {
        FieldType::Array(Box::new(self))
    }
}

impl std::fmt::Display for FieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FieldType::String => write!(f, "string"),
            FieldType::Integer => write!(f, "integer"),
            FieldType::Float => write!(f, "float"),
            FieldType::Boolean => write!(f, "boolean"),
            FieldType::Uuid => write!(f, "uuid"),
            FieldType::DateTime => write!(f, "datetime"),
            FieldType::Date => write!(f, "date"),
            FieldType::Time => write!(f, "time"),
            FieldType::Json => write!(f, "json"),
            FieldType::Binary => write!(f, "binary"),
            FieldType::File => write!(f, "file"),
            FieldType::Array(inner) => write!(f, "array<{}>", inner),
            FieldType::Optional(inner) => write!(f, "optional<{}>", inner),
        }
    }
}

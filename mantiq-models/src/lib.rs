//! # Mantiq Models
//! 
//! A data source agnostic library for defining data models with fields and types.
//! This library provides the foundational building blocks for the Mantiq framework.

pub mod field;
pub mod model;
pub mod types;
pub mod relationships;

pub use field::{Field, FieldBuilder};
pub use model::{Model, ModelBuilder};
pub use types::FieldType;
pub use relationships::{Relationship, RelationshipType};

/// Re-export commonly used types
pub use serde::{Deserialize, Serialize};
pub use uuid::Uuid;
pub use chrono::{DateTime, Utc};

//! Relationship definitions for Mantiq models

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a relationship between models
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    /// The name of the relationship
    pub name: String,
    /// The type of relationship
    #[serde(rename = "type")]
    pub relationship_type: RelationshipType,
    /// The target model name
    pub target_model: String,
    /// The foreign key field name (optional, can be inferred)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_key: Option<String>,
    /// The target field name (optional, usually primary key)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_key: Option<String>,
    /// Whether this relationship is required
    #[serde(default)]
    pub required: bool,
    /// Additional metadata for the relationship
    #[serde(flatten)]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Types of relationships between models
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    /// One-to-one relationship
    HasOne,
    /// One-to-many relationship (this model has many of the target)
    HasMany,
    /// Many-to-one relationship (this model belongs to the target)
    BelongsTo,
    /// Many-to-many relationship
    ManyToMany {
        /// The junction table name
        through: String,
        /// The foreign key in the junction table for this model
        foreign_key: String,
        /// The foreign key in the junction table for the target model
        target_key: String,
    },
}

impl Relationship {
    /// Create a new relationship
    pub fn new(
        name: impl Into<String>,
        relationship_type: RelationshipType,
        target_model: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            relationship_type,
            target_model: target_model.into(),
            foreign_key: None,
            target_key: None,
            required: false,
            metadata: HashMap::new(),
        }
    }

    /// Create a has-one relationship
    pub fn has_one(name: impl Into<String>, target_model: impl Into<String>) -> Self {
        Self::new(name, RelationshipType::HasOne, target_model)
    }

    /// Create a has-many relationship
    pub fn has_many(name: impl Into<String>, target_model: impl Into<String>) -> Self {
        Self::new(name, RelationshipType::HasMany, target_model)
    }

    /// Create a belongs-to relationship
    pub fn belongs_to(name: impl Into<String>, target_model: impl Into<String>) -> Self {
        Self::new(name, RelationshipType::BelongsTo, target_model)
    }

    /// Create a many-to-many relationship
    pub fn many_to_many(
        name: impl Into<String>,
        target_model: impl Into<String>,
        through: impl Into<String>,
        foreign_key: impl Into<String>,
        target_key: impl Into<String>,
    ) -> Self {
        Self::new(
            name,
            RelationshipType::ManyToMany {
                through: through.into(),
                foreign_key: foreign_key.into(),
                target_key: target_key.into(),
            },
            target_model,
        )
    }

    /// Set the foreign key for this relationship
    pub fn with_foreign_key(mut self, foreign_key: impl Into<String>) -> Self {
        self.foreign_key = Some(foreign_key.into());
        self
    }

    /// Set the target key for this relationship
    pub fn with_target_key(mut self, target_key: impl Into<String>) -> Self {
        self.target_key = Some(target_key.into());
        self
    }

    /// Mark this relationship as required
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Mark this relationship as optional
    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }

    /// Add metadata to this relationship
    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }

    /// Set metadata for this relationship
    pub fn set_metadata(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.metadata.insert(key.into(), value);
    }

    /// Get metadata for this relationship
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Check if this is a many-to-many relationship
    pub fn is_many_to_many(&self) -> bool {
        matches!(self.relationship_type, RelationshipType::ManyToMany { .. })
    }

    /// Get the inferred foreign key name if not explicitly set
    pub fn inferred_foreign_key(&self) -> String {
        self.foreign_key.clone().unwrap_or_else(|| {
            match &self.relationship_type {
                RelationshipType::BelongsTo => format!("{}_id", self.target_model.to_lowercase()),
                RelationshipType::HasOne | RelationshipType::HasMany => {
                    // These would typically have the foreign key on the target model
                    format!("{}_id", self.name.to_lowercase())
                }
                RelationshipType::ManyToMany { foreign_key, .. } => foreign_key.clone(),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_one_relationship() {
        let rel = Relationship::has_one("profile", "Profile");
        assert_eq!(rel.name, "profile");
        assert_eq!(rel.target_model, "Profile");
        assert!(matches!(rel.relationship_type, RelationshipType::HasOne));
        assert!(!rel.required);
    }

    #[test]
    fn test_has_many_relationship() {
        let rel = Relationship::has_many("posts", "Post");
        assert_eq!(rel.name, "posts");
        assert_eq!(rel.target_model, "Post");
        assert!(matches!(rel.relationship_type, RelationshipType::HasMany));
    }

    #[test]
    fn test_belongs_to_relationship() {
        let rel = Relationship::belongs_to("user", "User")
            .with_foreign_key("user_id")
            .required();
        assert_eq!(rel.name, "user");
        assert_eq!(rel.target_model, "User");
        assert_eq!(rel.foreign_key, Some("user_id".to_string()));
        assert!(rel.required);
        assert!(matches!(rel.relationship_type, RelationshipType::BelongsTo));
    }

    #[test]
    fn test_many_to_many_relationship() {
        let rel = Relationship::many_to_many("tags", "Tag", "post_tags", "post_id", "tag_id");
        assert_eq!(rel.name, "tags");
        assert_eq!(rel.target_model, "Tag");
        assert!(rel.is_many_to_many());
        
        if let RelationshipType::ManyToMany { through, foreign_key, target_key } = &rel.relationship_type {
            assert_eq!(through, "post_tags");
            assert_eq!(foreign_key, "post_id");
            assert_eq!(target_key, "tag_id");
        } else {
            panic!("Expected ManyToMany relationship type");
        }
    }

    #[test]
    fn test_inferred_foreign_key() {
        let belongs_to = Relationship::belongs_to("user", "User");
        assert_eq!(belongs_to.inferred_foreign_key(), "user_id");

        let has_one = Relationship::has_one("profile", "Profile");
        assert_eq!(has_one.inferred_foreign_key(), "profile_id");
    }
}

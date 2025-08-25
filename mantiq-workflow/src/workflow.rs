//! Workflow definition and builder

use crate::block::Block;
use crate::error::{WorkflowError, WorkflowResult};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// A complete workflow definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workflow {
    /// Unique identifier for this workflow
    pub id: String,
    /// Human-readable name for this workflow
    pub name: String,
    /// Description of what this workflow does
    pub description: Option<String>,
    /// Version of this workflow
    pub version: String,
    /// All blocks in this workflow
    pub blocks: HashMap<String, Block>,
    /// ID of the starting block
    pub start_block: Option<String>,
    /// Additional metadata for this workflow
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Workflow {
    /// Create a new empty workflow
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            description: None,
            version: "1.0.0".to_string(),
            blocks: HashMap::new(),
            start_block: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a builder for this workflow
    pub fn builder(name: impl Into<String>) -> WorkflowBuilder {
        WorkflowBuilder::new(name)
    }

    /// Add a block to this workflow
    pub fn add_block(&mut self, block: Block) -> WorkflowResult<()> {
        if self.blocks.contains_key(&block.id) {
            return Err(WorkflowError::ValidationError(
                format!("Block with ID '{}' already exists", block.id)
            ));
        }
        
        block.validate()?;
        self.blocks.insert(block.id.clone(), block);
        Ok(())
    }

    /// Get a block by ID
    pub fn get_block(&self, id: &str) -> Option<&Block> {
        self.blocks.get(id)
    }

    /// Get a mutable reference to a block by ID
    pub fn get_block_mut(&mut self, id: &str) -> Option<&mut Block> {
        self.blocks.get_mut(id)
    }

    /// Remove a block from the workflow
    pub fn remove_block(&mut self, id: &str) -> Option<Block> {
        let removed = self.blocks.remove(id);
        
        // If this was the start block, clear it
        if self.start_block.as_ref() == Some(&id.to_string()) {
            self.start_block = None;
        }
        
        removed
    }

    /// Set the starting block for this workflow
    pub fn set_start_block(&mut self, block_id: impl Into<String>) -> WorkflowResult<()> {
        let block_id = block_id.into();
        if !self.blocks.contains_key(&block_id) {
            return Err(WorkflowError::BlockNotFound(block_id));
        }
        self.start_block = Some(block_id);
        Ok(())
    }

    /// Get all block IDs that this workflow references
    pub fn get_referenced_blocks(&self) -> HashSet<String> {
        let mut referenced = HashSet::new();
        
        for block in self.blocks.values() {
            for next_block in block.get_next_blocks() {
                if let Some(next_id) = next_block {
                    referenced.insert(next_id.clone());
                }
            }
        }
        
        referenced
    }

    /// Find blocks that are not reachable from the start block
    pub fn find_unreachable_blocks(&self) -> HashSet<String> {
        let mut reachable = HashSet::new();
        let mut to_visit = Vec::new();
        
        if let Some(start_id) = &self.start_block {
            to_visit.push(start_id.clone());
        }
        
        while let Some(current_id) = to_visit.pop() {
            if reachable.contains(&current_id) {
                continue;
            }
            
            reachable.insert(current_id.clone());
            
            if let Some(block) = self.blocks.get(&current_id) {
                for next_block in block.get_next_blocks() {
                    if let Some(next_id) = next_block {
                        if !reachable.contains(next_id) {
                            to_visit.push(next_id.clone());
                        }
                    }
                }
            }
        }
        
        self.blocks.keys()
            .filter(|id| !reachable.contains(*id))
            .cloned()
            .collect()
    }

    /// Find blocks that reference non-existent blocks
    pub fn find_broken_references(&self) -> Vec<(String, String)> {
        let mut broken = Vec::new();
        
        for (block_id, block) in &self.blocks {
            for next_block in block.get_next_blocks() {
                if let Some(next_id) = next_block {
                    if !self.blocks.contains_key(next_id) {
                        broken.push((block_id.clone(), next_id.clone()));
                    }
                }
            }
        }
        
        broken
    }

    /// Validate the entire workflow
    pub fn validate(&self) -> WorkflowResult<()> {
        if self.name.is_empty() {
            return Err(WorkflowError::ValidationError("Workflow name cannot be empty".to_string()));
        }

        if self.blocks.is_empty() {
            return Err(WorkflowError::ValidationError("Workflow must have at least one block".to_string()));
        }

        if self.start_block.is_none() {
            return Err(WorkflowError::ValidationError("Workflow must have a start block".to_string()));
        }

        // Validate start block exists
        if let Some(start_id) = &self.start_block {
            if !self.blocks.contains_key(start_id) {
                return Err(WorkflowError::BlockNotFound(start_id.clone()));
            }
        }

        // Validate all blocks
        for block in self.blocks.values() {
            block.validate()?;
        }

        // Check for broken references
        let broken_refs = self.find_broken_references();
        if !broken_refs.is_empty() {
            return Err(WorkflowError::ValidationError(
                format!("Broken references found: {:?}", broken_refs)
            ));
        }

        Ok(())
    }

    /// Set metadata for this workflow
    pub fn set_metadata(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.metadata.insert(key.into(), value);
    }

    /// Get metadata for this workflow
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }
}

/// Builder for creating workflows with a fluent API
#[derive(Debug)]
pub struct WorkflowBuilder {
    workflow: Workflow,
}

impl WorkflowBuilder {
    /// Create a new workflow builder
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            workflow: Workflow::new(name),
        }
    }

    /// Set the workflow ID
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.workflow.id = id.into();
        self
    }

    /// Set the workflow description
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.workflow.description = Some(description.into());
        self
    }

    /// Set the workflow version
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.workflow.version = version.into();
        self
    }

    /// Add a block to the workflow
    pub fn block(mut self, block: Block) -> WorkflowResult<Self> {
        self.workflow.add_block(block)?;
        Ok(self)
    }

    /// Add multiple blocks to the workflow
    pub fn blocks(mut self, blocks: Vec<Block>) -> WorkflowResult<Self> {
        for block in blocks {
            self.workflow.add_block(block)?;
        }
        Ok(self)
    }

    /// Set the starting block
    pub fn start_block(mut self, block_id: impl Into<String>) -> WorkflowResult<Self> {
        self.workflow.set_start_block(block_id)?;
        Ok(self)
    }

    /// Add metadata to the workflow
    pub fn metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.workflow.set_metadata(key, value);
        self
    }

    /// Build the workflow
    pub fn build(self) -> WorkflowResult<Workflow> {
        self.workflow.validate()?;
        Ok(self.workflow)
    }

    /// Build the workflow without validation
    pub fn build_unchecked(self) -> Workflow {
        self.workflow
    }
}

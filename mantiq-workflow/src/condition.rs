//! Condition evaluation for workflow branching

use crate::context::{WorkflowContext, ContextValue};
use crate::error::{WorkflowError, WorkflowResult};
use serde::{Deserialize, Serialize};

/// Result of condition evaluation
#[derive(Debug, Clone, PartialEq)]
pub enum ConditionResult {
    True,
    False,
}

impl ConditionResult {
    pub fn is_true(&self) -> bool {
        matches!(self, ConditionResult::True)
    }

    pub fn is_false(&self) -> bool {
        matches!(self, ConditionResult::False)
    }
}

/// Comparison operators for conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComparisonOperator {
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Contains,
    StartsWith,
    EndsWith,
    IsNull,
    IsNotNull,
}

/// Logical operators for combining conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogicalOperator {
    And,
    Or,
    Not,
}

/// A condition that can be evaluated in a workflow
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Condition {
    /// Simple comparison condition
    Comparison {
        /// Left operand (variable name or literal value)
        left: String,
        /// Comparison operator
        operator: ComparisonOperator,
        /// Right operand (variable name or literal value)
        right: Option<String>,
    },
    /// Logical combination of conditions
    Logical {
        /// Logical operator
        operator: LogicalOperator,
        /// Conditions to combine
        conditions: Vec<Condition>,
    },
    /// Custom condition with JavaScript-like expression
    Expression {
        /// Expression to evaluate
        expression: String,
        /// Variables referenced in the expression
        variables: Vec<String>,
    },
    /// Always true condition
    Always,
    /// Always false condition
    Never,
}

impl Condition {
    /// Create a simple equality condition
    pub fn equal(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self::Comparison {
            left: left.into(),
            operator: ComparisonOperator::Equal,
            right: Some(right.into()),
        }
    }

    /// Create a not equal condition
    pub fn not_equal(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self::Comparison {
            left: left.into(),
            operator: ComparisonOperator::NotEqual,
            right: Some(right.into()),
        }
    }

    /// Create a greater than condition
    pub fn greater_than(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self::Comparison {
            left: left.into(),
            operator: ComparisonOperator::GreaterThan,
            right: Some(right.into()),
        }
    }

    /// Create a less than condition
    pub fn less_than(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self::Comparison {
            left: left.into(),
            operator: ComparisonOperator::LessThan,
            right: Some(right.into()),
        }
    }

    /// Create an is null condition
    pub fn is_null(variable: impl Into<String>) -> Self {
        Self::Comparison {
            left: variable.into(),
            operator: ComparisonOperator::IsNull,
            right: None,
        }
    }

    /// Create an is not null condition
    pub fn is_not_null(variable: impl Into<String>) -> Self {
        Self::Comparison {
            left: variable.into(),
            operator: ComparisonOperator::IsNotNull,
            right: None,
        }
    }

    /// Create a contains condition (for strings and arrays)
    pub fn contains(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self::Comparison {
            left: left.into(),
            operator: ComparisonOperator::Contains,
            right: Some(right.into()),
        }
    }

    /// Create an AND condition
    pub fn and(conditions: Vec<Condition>) -> Self {
        Self::Logical {
            operator: LogicalOperator::And,
            conditions,
        }
    }

    /// Create an OR condition
    pub fn or(conditions: Vec<Condition>) -> Self {
        Self::Logical {
            operator: LogicalOperator::Or,
            conditions,
        }
    }

    /// Create a NOT condition
    pub fn not(condition: Condition) -> Self {
        Self::Logical {
            operator: LogicalOperator::Not,
            conditions: vec![condition],
        }
    }

    /// Create an expression condition
    pub fn expression(expression: impl Into<String>, variables: Vec<String>) -> Self {
        Self::Expression {
            expression: expression.into(),
            variables,
        }
    }

    /// Evaluate this condition against the given context
    pub async fn evaluate(&self, context: &WorkflowContext) -> WorkflowResult<ConditionResult> {
        Box::pin(async move {
            match self {
                Condition::Comparison { left, operator, right } => {
                    self.evaluate_comparison(left, operator, right.as_deref(), context).await
                }
                Condition::Logical { operator, conditions } => {
                    self.evaluate_logical(operator, conditions, context).await
                }
                Condition::Expression { expression, variables } => {
                    self.evaluate_expression(expression, variables, context).await
                }
                Condition::Always => Ok(ConditionResult::True),
                Condition::Never => Ok(ConditionResult::False),
            }
        }).await
    }

    async fn evaluate_comparison(
        &self,
        left: &str,
        operator: &ComparisonOperator,
        right: Option<&str>,
        context: &WorkflowContext,
    ) -> WorkflowResult<ConditionResult> {
        let left_value = self.resolve_value(left, context)?;

        match operator {
            ComparisonOperator::IsNull => {
                Ok(if matches!(left_value, ContextValue::Null) {
                    ConditionResult::True
                } else {
                    ConditionResult::False
                })
            }
            ComparisonOperator::IsNotNull => {
                Ok(if !matches!(left_value, ContextValue::Null) {
                    ConditionResult::True
                } else {
                    ConditionResult::False
                })
            }
            _ => {
                let right = right.ok_or_else(|| {
                    WorkflowError::ConditionError("Right operand required for this operator".to_string())
                })?;
                let right_value = self.resolve_value(right, context)?;
                
                let result = match operator {
                    ComparisonOperator::Equal => left_value == right_value,
                    ComparisonOperator::NotEqual => left_value != right_value,
                    ComparisonOperator::GreaterThan => self.compare_values(&left_value, &right_value)? > 0,
                    ComparisonOperator::GreaterThanOrEqual => self.compare_values(&left_value, &right_value)? >= 0,
                    ComparisonOperator::LessThan => self.compare_values(&left_value, &right_value)? < 0,
                    ComparisonOperator::LessThanOrEqual => self.compare_values(&left_value, &right_value)? <= 0,
                    ComparisonOperator::Contains => self.contains_value(&left_value, &right_value)?,
                    ComparisonOperator::StartsWith => self.starts_with_value(&left_value, &right_value)?,
                    ComparisonOperator::EndsWith => self.ends_with_value(&left_value, &right_value)?,
                    _ => unreachable!(),
                };

                Ok(if result { ConditionResult::True } else { ConditionResult::False })
            }
        }
    }

    async fn evaluate_logical(
        &self,
        operator: &LogicalOperator,
        conditions: &[Condition],
        context: &WorkflowContext,
    ) -> WorkflowResult<ConditionResult> {
        Box::pin(async move {
            match operator {
                LogicalOperator::And => {
                    for condition in conditions {
                        if !condition.evaluate(context).await?.is_true() {
                            return Ok(ConditionResult::False);
                        }
                    }
                    Ok(ConditionResult::True)
                }
                LogicalOperator::Or => {
                    for condition in conditions {
                        if condition.evaluate(context).await?.is_true() {
                            return Ok(ConditionResult::True);
                        }
                    }
                    Ok(ConditionResult::False)
                }
                LogicalOperator::Not => {
                    if conditions.len() != 1 {
                        return Err(WorkflowError::ConditionError(
                            "NOT operator requires exactly one condition".to_string()
                        ));
                    }
                    let result = conditions[0].evaluate(context).await?;
                    Ok(if result.is_true() { ConditionResult::False } else { ConditionResult::True })
                }
            }
        }).await
    }

    async fn evaluate_expression(
        &self,
        _expression: &str,
        _variables: &[String],
        _context: &WorkflowContext,
    ) -> WorkflowResult<ConditionResult> {
        // For now, expression evaluation is not implemented
        // This would require a JavaScript engine or expression parser
        Err(WorkflowError::ConditionError(
            "Expression conditions not yet implemented".to_string()
        ))
    }

    fn resolve_value(&self, value_ref: &str, context: &WorkflowContext) -> WorkflowResult<ContextValue> {
        // First try to get as variable
        if let Some(value) = context.get_variable(value_ref) {
            return Ok(value.clone());
        }

        // Try to parse as literal value
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(value_ref) {
            return Ok(ContextValue::from_json(parsed));
        }

        // If it's a quoted string, remove quotes
        if value_ref.starts_with('"') && value_ref.ends_with('"') {
            let unquoted = &value_ref[1..value_ref.len()-1];
            return Ok(ContextValue::String(unquoted.to_string()));
        }

        // Try as plain string
        Ok(ContextValue::String(value_ref.to_string()))
    }

    fn compare_values(&self, left: &ContextValue, right: &ContextValue) -> WorkflowResult<i32> {
        match (left, right) {
            (ContextValue::Integer(l), ContextValue::Integer(r)) => Ok(l.cmp(r) as i32),
            (ContextValue::Float(l), ContextValue::Float(r)) => Ok(l.partial_cmp(r).unwrap_or(std::cmp::Ordering::Equal) as i32),
            (ContextValue::String(l), ContextValue::String(r)) => Ok(l.cmp(r) as i32),
            (ContextValue::DateTime(l), ContextValue::DateTime(r)) => Ok(l.cmp(r) as i32),
            _ => Err(WorkflowError::ConditionError(
                format!("Cannot compare {:?} and {:?}", left, right)
            )),
        }
    }

    fn contains_value(&self, left: &ContextValue, right: &ContextValue) -> WorkflowResult<bool> {
        match (left, right) {
            (ContextValue::String(l), ContextValue::String(r)) => Ok(l.contains(r)),
            (ContextValue::Array(l), r) => Ok(l.contains(r)),
            _ => Err(WorkflowError::ConditionError(
                format!("Cannot check contains for {:?} and {:?}", left, right)
            )),
        }
    }

    fn starts_with_value(&self, left: &ContextValue, right: &ContextValue) -> WorkflowResult<bool> {
        match (left, right) {
            (ContextValue::String(l), ContextValue::String(r)) => Ok(l.starts_with(r)),
            _ => Err(WorkflowError::ConditionError(
                format!("Cannot check starts_with for {:?} and {:?}", left, right)
            )),
        }
    }

    fn ends_with_value(&self, left: &ContextValue, right: &ContextValue) -> WorkflowResult<bool> {
        match (left, right) {
            (ContextValue::String(l), ContextValue::String(r)) => Ok(l.ends_with(r)),
            _ => Err(WorkflowError::ConditionError(
                format!("Cannot check ends_with for {:?} and {:?}", left, right)
            )),
        }
    }

    /// Validate this condition
    pub fn validate(&self) -> WorkflowResult<()> {
        match self {
            Condition::Comparison { left, operator, right } => {
                if left.is_empty() {
                    return Err(WorkflowError::ValidationError(
                        "Left operand cannot be empty".to_string()
                    ));
                }
                
                match operator {
                    ComparisonOperator::IsNull | ComparisonOperator::IsNotNull => {
                        if right.is_some() {
                            return Err(WorkflowError::ValidationError(
                                "IsNull and IsNotNull operators should not have right operand".to_string()
                            ));
                        }
                    }
                    _ => {
                        if right.is_none() {
                            return Err(WorkflowError::ValidationError(
                                "Comparison operator requires right operand".to_string()
                            ));
                        }
                    }
                }
            }
            Condition::Logical { operator, conditions } => {
                if conditions.is_empty() {
                    return Err(WorkflowError::ValidationError(
                        "Logical operator requires at least one condition".to_string()
                    ));
                }
                
                if matches!(operator, LogicalOperator::Not) && conditions.len() != 1 {
                    return Err(WorkflowError::ValidationError(
                        "NOT operator requires exactly one condition".to_string()
                    ));
                }

                for condition in conditions {
                    condition.validate()?;
                }
            }
            Condition::Expression { expression, .. } => {
                if expression.is_empty() {
                    return Err(WorkflowError::ValidationError(
                        "Expression cannot be empty".to_string()
                    ));
                }
            }
            Condition::Always | Condition::Never => {
                // Always valid
            }
        }

        Ok(())
    }
}

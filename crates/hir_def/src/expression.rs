use la_arena::Idx;
use syntax::ast;
pub use syntax::ast::operators::*;
use wgsl_types::inst::LiteralInstance;

use crate::{
    attributes::{AttributeId, AttributeList},
    body::BindingId,
    item_tree::Name,
    type_specifier::{IdentExpression, TypeSpecifierId},
};

pub type ExpressionId = Idx<Expression>;

/// Wrapper until `wgsl_types` releases a new version with <https://github.com/webgpu-tools/wesl-rs/pull/365>.
#[derive(Debug, Clone)]
pub struct Literal(pub LiteralInstance);

#[expect(
    clippy::min_ident_chars,
    reason = "this is temporary code that is due to be removed"
)]
#[expect(clippy::match_same_arms, reason = "code clarity")]
impl PartialEq for Literal {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        match (&self.0, &other.0) {
            (LiteralInstance::Bool(a), LiteralInstance::Bool(b)) => a == b,
            (LiteralInstance::AbstractInt(a), LiteralInstance::AbstractInt(b)) => a == b,
            (LiteralInstance::AbstractFloat(a), LiteralInstance::AbstractFloat(b)) => {
                f64::total_cmp(a, b) == std::cmp::Ordering::Equal
            },
            (LiteralInstance::I32(a), LiteralInstance::I32(b)) => a == b,
            (LiteralInstance::U32(a), LiteralInstance::U32(b)) => a == b,
            (LiteralInstance::F32(a), LiteralInstance::F32(b)) => {
                f32::total_cmp(a, b) == std::cmp::Ordering::Equal
            },
            (LiteralInstance::F16(a), LiteralInstance::F16(b)) => {
                wgsl_types::f16::total_cmp(a, b) == std::cmp::Ordering::Equal
            },
            (LiteralInstance::I64(a), LiteralInstance::I64(b)) => a == b,
            (LiteralInstance::U64(a), LiteralInstance::U64(b)) => a == b,
            (LiteralInstance::F64(a), LiteralInstance::F64(b)) => {
                f64::total_cmp(a, b) == std::cmp::Ordering::Equal
            },
            _ => false,
        }
    }
}
impl Eq for Literal {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Missing,
    BinaryOperation {
        left_side: ExpressionId,
        right_side: ExpressionId,
        operation: BinaryOperation,
    },
    UnaryOperator {
        expression: ExpressionId,
        operator: UnaryOperator,
    },
    Field {
        expression: ExpressionId,
        name: Name,
    },
    Call {
        ident_expression: IdentExpression,
        arguments: Box<[ExpressionId]>,
    },
    Index {
        left_side: ExpressionId,
        index: ExpressionId,
    },
    Literal(Literal),
    IdentExpression(IdentExpression),
}

pub type StatementId = Idx<Statement>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Missing,
    Compound {
        attributes: AttributeList,
        statements: Box<[StatementId]>,
    },
    ConditionalCompound {
        statements: Box<[StatementId]>,
    },
    Let {
        binding_id: BindingId,
        type_ref: Option<TypeSpecifierId>,
        initializer: Option<ExpressionId>,
    },
    Const {
        binding_id: BindingId,
        type_ref: Option<TypeSpecifierId>,
        initializer: Option<ExpressionId>,
    },
    Variable {
        binding_id: BindingId,
        type_ref: Option<TypeSpecifierId>,
        initializer: Option<ExpressionId>,
        template_parameters: Box<[ExpressionId]>,
    },
    Return {
        expression: Option<ExpressionId>,
    },
    Assignment {
        left_side: ExpressionId,
        right_side: ExpressionId,
    },
    CompoundAssignment {
        left_side: ExpressionId,
        right_side: ExpressionId,
        operator: AssignmentOperator,
    },
    PhonyAssignment {
        right_side: ExpressionId,
    },
    IncrDecr {
        expression: ExpressionId,
        operator: IncrementDecrement,
    },
    If {
        attributes: AttributeList,
        condition: ExpressionId,
        block: StatementId,
        else_if_blocks: Box<[StatementId]>,
        else_block: Option<StatementId>,
    },
    For {
        attributes: AttributeList,
        initializer: Option<StatementId>,
        condition: Option<ExpressionId>,
        continuing_part: Option<StatementId>,
        block: StatementId,
    },
    While {
        attributes: AttributeList,
        condition: ExpressionId,
        block: StatementId,
    },
    Switch {
        attributes: AttributeList,
        expression: ExpressionId,
        case_blocks: Box<[(Box<[SwitchCaseSelector]>, StatementId)]>,
    },
    Loop {
        attributes: AttributeList,
        block: StatementId,
    },
    Discard,
    Break,
    Continue,
    Continuing {
        block: StatementId,
    },
    BreakIf {
        condition: ExpressionId,
    },
    Assert {
        expression: ExpressionId,
    },
    FunctionCall {
        expression: ExpressionId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchCaseSelector {
    Expression(ExpressionId),
    Default,
}

impl Expression {
    pub fn walk_child_expressions<Function>(
        &self,
        mut function: Function,
    ) where
        Function: FnMut(ExpressionId),
    {
        match self {
            Self::BinaryOperation {
                left_side,
                right_side,
                operation: _,
            } => {
                function(*left_side);
                function(*right_side);
            },
            Self::UnaryOperator {
                expression,
                operator: _,
            }
            | Self::Field {
                expression,
                name: _,
            } => {
                function(*expression);
            },
            Self::Call {
                ident_expression,
                arguments,
            } => {
                ident_expression
                    .template_parameters
                    .iter()
                    .copied()
                    .chain(arguments.iter().copied())
                    .for_each(function);
            },
            Self::Index { left_side, index } => {
                function(*left_side);
                function(*index);
            },
            Self::IdentExpression(IdentExpression {
                template_parameters,
                path: _,
            }) => {
                template_parameters.iter().copied().for_each(function);
            },
            Self::Missing | Self::Literal(_) => {},
        }
    }
}

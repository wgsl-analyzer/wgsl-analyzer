use la_arena::Idx;
pub use syntax::ast::operators::*;
use wgsl_types::inst::LiteralInstance;

use crate::{
    attributes::AttributeList,
    body::BindingId,
    item_tree::Name,
    type_specifier::{IdentExpressionId, TypeSpecifierId},
};

pub type ExpressionId = Idx<Expression>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// This is produced if the syntax tree does not have a required expression piece.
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
        identifier: IdentExpressionId,
        arguments: Box<[ExpressionId]>,
    },
    Index {
        left_side: ExpressionId,
        index: ExpressionId,
    },
    Literal(LiteralInstance),
    Ident(IdentExpressionId),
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
        initializer: ExpressionId,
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
        then_block: StatementId,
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

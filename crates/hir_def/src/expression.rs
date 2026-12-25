use la_arena::Idx;
use syntax::ast;
pub use syntax::ast::operators::*;
use wgsl_types::inst::LiteralInstance;

use crate::{
    body::BindingId,
    item_tree::Name,
    type_specifier::{IdentExpression, TypeSpecifierId},
};

pub type ExpressionId = Idx<Expression>;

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
        arguments: Vec<ExpressionId>,
    },
    Index {
        left_side: ExpressionId,
        index: ExpressionId,
    },
    Literal(LiteralInstance),
    IdentExpression(IdentExpression),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpressionOrType {
    Expression(ExpressionId),
    Type(TypeSpecifierId),
}

impl From<ExpressionId> for ExpressionOrType {
    fn from(expression: ExpressionId) -> Self {
        ExpressionOrType::Expression(expression)
    }
}

impl From<TypeSpecifierId> for ExpressionOrType {
    fn from(r#type: TypeSpecifierId) -> Self {
        ExpressionOrType::Type(r#type)
    }
}

pub type StatementId = Idx<Statement>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Missing,
    Compound {
        statements: Vec<StatementId>,
    },
    ConditionalCompound {
        statements: Vec<StatementId>,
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
        template_parameters: Vec<ExpressionId>,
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
        condition: ExpressionId,
        then_block: StatementId,
        else_block: Option<StatementId>,
    },
    For {
        initializer: Option<StatementId>,
        condition: Option<ExpressionId>,
        continuing_part: Option<StatementId>,
        block: StatementId,
    },
    While {
        condition: ExpressionId,
        block: StatementId,
    },
    Switch {
        expression: ExpressionId,
        case_blocks: Vec<(Vec<SwitchCaseSelector>, StatementId)>,
    },
    Loop {
        body: StatementId,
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

use la_arena::Idx;

use crate::{expression::ExpressionId, expression_store::path::Path};

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct TypeSpecifier {
    pub path: Path,
    pub template_parameters: Box<[ExpressionId]>,
}

pub type TypeSpecifierId = Idx<TypeSpecifier>;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct IdentExpression {
    pub path: Path,
    pub template_parameters: Box<[ExpressionId]>,
}

pub type IdentExpressionId = Idx<IdentExpression>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentOrTypeId {
    Ident(IdentExpressionId),
    Type(TypeSpecifierId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpressionOrTypeId {
    Expression(ExpressionId),
    Type(TypeSpecifierId),
}

use syntax::ast::operators::{ArithmeticOperation, BinaryOperation, LogicOperation};

/// Encodes the groups that have separate precedence rules.
/// <https://www.w3.org/TR/WGSL/#operator-precedence-associativity>.
#[derive(PartialEq, Eq, Debug)]
enum OperatorGroup {
    BinaryXor,
    BinaryOr,
    BinaryAnd,
    Multiplicative,
    Additive,
    Shift,
    Relational,
    ShortCircuitAnd,
    ShortCircuitOr,
}

impl OperatorGroup {
    const fn new(op: BinaryOperation) -> Self {
        match op {
            BinaryOperation::Logical(LogicOperation::ShortCircuitAnd) => Self::ShortCircuitAnd,
            BinaryOperation::Logical(LogicOperation::ShortCircuitOr) => Self::ShortCircuitOr,
            BinaryOperation::Arithmetic(ArithmeticOperation::BitwiseXor) => Self::BinaryXor,
            BinaryOperation::Arithmetic(ArithmeticOperation::BitwiseOr) => Self::BinaryOr,
            BinaryOperation::Arithmetic(ArithmeticOperation::BitwiseAnd) => Self::BinaryAnd,
            BinaryOperation::Arithmetic(
                ArithmeticOperation::Multiplication
                | ArithmeticOperation::Division
                | ArithmeticOperation::Remainder,
            ) => Self::Multiplicative,
            BinaryOperation::Arithmetic(
                ArithmeticOperation::Addition | ArithmeticOperation::Subtraction,
            ) => Self::Additive,
            BinaryOperation::Arithmetic(
                ArithmeticOperation::ShiftLeft | ArithmeticOperation::ShiftRight,
            ) => Self::Shift,
            BinaryOperation::Comparison(_) => Self::Relational,
        }
    }

    #[expect(
        clippy::match_same_arms,
        reason = "matching the specification as clearly as possible"
    )]
    fn associates_with(
        &self,
        other: &Self,
    ) -> bool {
        match self {
            Self::BinaryXor => other == &Self::BinaryXor,
            Self::BinaryOr => other == &Self::BinaryOr,
            Self::BinaryAnd => other == &Self::BinaryAnd,
            Self::Multiplicative => other == &Self::Multiplicative,
            Self::Additive => other == &Self::Additive || other == &Self::Multiplicative,
            Self::Shift => false,
            Self::Relational => other == &Self::Additive || other == &Self::Multiplicative,
            Self::ShortCircuitAnd => {
                other == &Self::ShortCircuitAnd
                    || other == &Self::Relational
                    || other == &Self::Additive
                    || other == &Self::Multiplicative
            },
            Self::ShortCircuitOr => {
                other == &Self::ShortCircuitOr
                    || other == &Self::Relational
                    || other == &Self::Additive
                    || other == &Self::Multiplicative
            },
        }
    }
}

pub(crate) fn associates_with_parent(
    self_operator: BinaryOperation,
    parent_operator: BinaryOperation,
) -> bool {
    let self_group = OperatorGroup::new(self_operator);
    let parent_group = OperatorGroup::new(parent_operator);
    parent_group.associates_with(&self_group)
}

#[cfg(test)]
mod tests {
    use wgsl_types::{Type, builtin::type_binary_op, syntax::BinaryOperator};

    #[test]
    fn adding_and_subtracting_non_square_matrices_keeps_the_shape() {
        for columns in 2..=4 {
            for rows in 2..=4 {
                let matrix = Type::Mat(columns, rows, Box::new(Type::F32));
                for operator in [BinaryOperator::Addition, BinaryOperator::Subtraction] {
                    assert_eq!(
                        type_binary_op(operator, &matrix, &matrix).ok(),
                        Some(matrix.clone()),
                        "mat{columns}x{rows}"
                    );
                }
            }
        }
    }
}

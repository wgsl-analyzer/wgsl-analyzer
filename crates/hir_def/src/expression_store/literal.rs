use base_db::EditionedFileId;
use std::str::FromStr as _;
use syntax::{FloatLiteralText, IntLiteralText, ast, pointer::AstPointer};
use wgsl_types::inst::LiteralInstance;

use crate::{InFile, expression::Literal, expression_store::ExpressionStoreDiagnostic};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ParseLiteralError {
    Overflow,
    Inexact,
}

#[must_use]
pub(crate) fn parse_int(mut text: &str) -> (Literal, Option<ParseLiteralError>) {
    let (value, error) = match IntLiteralText::parse_int(text) {
        IntLiteralText::I32(value) => match i32::from_str(value) {
            Ok(value) => (LiteralInstance::I32(value), None),
            Err(_) => (LiteralInstance::I32(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::U32(value) => match u32::from_str(value) {
            Ok(value) => (LiteralInstance::U32(value), None),
            Err(_) => (LiteralInstance::U32(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::I64(value) => match i64::from_str(value) {
            Ok(value) => (LiteralInstance::I64(value), None),
            Err(_) => (LiteralInstance::I64(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::U64(value) => match u64::from_str(value) {
            Ok(value) => (LiteralInstance::U64(value), None),
            Err(_) => (LiteralInstance::U64(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::AbstractInt(value) => match i64::from_str(value) {
            Ok(value) => (LiteralInstance::AbstractInt(value), None),
            Err(_) => (
                LiteralInstance::AbstractInt(0),
                Some(ParseLiteralError::Overflow),
            ),
        },
    };
    (Literal(value), error)
}

#[must_use]
pub(crate) fn parse_hex_int(mut text: &str) -> (Literal, Option<ParseLiteralError>) {
    let (value, error) = match IntLiteralText::parse_hex_int(text) {
        IntLiteralText::I32(value) => match i32::from_str_radix(value, 16) {
            Ok(value) => (LiteralInstance::I32(value), None),
            Err(_) => (LiteralInstance::I32(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::U32(value) => match u32::from_str_radix(value, 16) {
            Ok(value) => (LiteralInstance::U32(value), None),
            Err(_) => (LiteralInstance::U32(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::I64(value) => match i64::from_str_radix(value, 16) {
            Ok(value) => (LiteralInstance::I64(value), None),
            Err(_) => (LiteralInstance::I64(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::U64(value) => match u64::from_str_radix(value, 16) {
            Ok(value) => (LiteralInstance::U64(value), None),
            Err(_) => (LiteralInstance::U64(0), Some(ParseLiteralError::Overflow)),
        },
        IntLiteralText::AbstractInt(value) => match i64::from_str_radix(value, 16) {
            Ok(value) => (LiteralInstance::AbstractInt(value), None),
            Err(_) => (
                LiteralInstance::AbstractInt(0),
                Some(ParseLiteralError::Overflow),
            ),
        },
    };

    (Literal(value), error)
}

#[must_use]
pub(crate) fn parse_float(mut text: &str) -> (Literal, Option<ParseLiteralError>) {
    let value = match FloatLiteralText::parse_float(text) {
        FloatLiteralText::F16(value) => {
            let result = wgsl_types::f16::from_str(value).expect("Invalid decimal float");
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::F16(wgsl_types::f16::ZERO)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::F16(result)
        },
        FloatLiteralText::F32(value) => {
            let result = f32::from_str(value).expect("Invalid decimal float");
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::F32(0.0)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::F32(result)
        },
        FloatLiteralText::F64(value) => {
            let result = f64::from_str(value).expect("Invalid decimal float");
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::F64(0.0)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::F64(result)
        },
        FloatLiteralText::AbstractFloat(value) => {
            let result = f64::from_str(value).expect("Invalid decimal float");
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::AbstractFloat(0.0)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::AbstractFloat(result)
        },
    };
    (Literal(value), None)
}

#[must_use]
pub(crate) fn parse_hex_float(mut text: &str) -> (Literal, Option<ParseLiteralError>) {
    let value = match FloatLiteralText::parse_hex_float(text) {
        FloatLiteralText::F16(value) => {
            let result = parse_hex_float_str(value);
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::F16(wgsl_types::f16::ZERO)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::F16(wgsl_types::f16::from_f64(result))
        },
        #[expect(
            clippy::cast_possible_truncation,
            reason = "hex float parsing is still suboptimal, see https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1092"
        )]
        #[expect(
            clippy::as_conversions,
            reason = "hex float parsing is still suboptimal, see https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1092"
        )]
        FloatLiteralText::F32(value) => {
            let result = parse_hex_float_str(value);
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::F32(0.0)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::F32(result as f32)
        },
        FloatLiteralText::F64(value) => {
            let result = parse_hex_float_str(value);
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::F64(0.0)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::F64(result)
        },
        FloatLiteralText::AbstractFloat(value) => {
            let result = parse_hex_float_str(value);
            if !result.is_finite() {
                return (
                    Literal(LiteralInstance::AbstractFloat(0.0)),
                    Some(ParseLiteralError::Overflow),
                );
            }
            LiteralInstance::AbstractFloat(result)
        },
    };
    (Literal(value), None)
}

/// Parses a hex float string (without the type suffix).
///
/// Accepts formats like:
/// - `a.fp+2` (whole.fraction p exponent)
/// - `1p9` (whole p exponent, no fraction)
/// - `.3` (no whole, fraction only, no exponent)
/// - `ff.13p13` (multi-digit whole and fraction)
///
/// # Panics
///
/// Panics if the input is malformed.
fn parse_hex_float_str(hex: &str) -> f64 {
    let hex = hex
        .strip_prefix("0x")
        .or_else(|| hex.strip_prefix("0X"))
        .unwrap_or(hex);

    // Split on 'p' or 'P' to get mantissa and exponent parts
    let (mantissa_str, exponent) = match hex.find(['p', 'P']) {
        Some(position) => {
            let exp: i32 = hex[position + 1..]
                .parse()
                .expect("invalid hex float exponent");
            (&hex[..position], exp)
        },
        None => (hex, 0),
    };

    // Split mantissa on '.' to get whole and fractional parts
    let (whole_str, frac_str) = match mantissa_str.find('.') {
        Some(position) => (&mantissa_str[..position], &mantissa_str[position + 1..]),
        None => (mantissa_str, ""),
    };

    // Parse the whole part
    #[expect(
        clippy::as_conversions,
        reason = "if this is incorrect, please open an issue"
    )]
    let whole: f64 = if whole_str.is_empty() {
        0.0
    } else {
        u64::from_str_radix(whole_str, 16).expect("invalid hex float whole part") as f64
    };

    // Parse the fractional part: each hex digit is worth 1/16 of the previous
    let mut frac = 0_f64;
    let mut place = 1_f64 / 16.0;
    for ch in frac_str.chars() {
        let digit = ch.to_digit(16).expect("invalid hex float fraction digit");
        frac = f64::mul_add(f64::from(digit), place, frac);
        place /= 16.0;
    }

    (whole + frac) * f64::exp2(f64::from(exponent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_int() {
        assert_eq!(
            parse_int("42"),
            (Literal(LiteralInstance::AbstractInt(42)), None)
        );
        assert_eq!(
            parse_int("0"),
            (Literal(LiteralInstance::AbstractInt(0)), None)
        );
        assert_eq!(
            parse_int("123u"),
            (Literal(LiteralInstance::U32(123)), None)
        );
        assert_eq!(
            parse_int("123i"),
            (Literal(LiteralInstance::I32(123)), None)
        );
        assert_eq!(
            parse_int("999999999999999999999999999999i"),
            (
                Literal(LiteralInstance::I32(0)),
                Some(ParseLiteralError::Overflow)
            )
        );
    }

    #[test]
    fn hex_int() {
        assert_eq!(
            parse_hex_int("0x1"),
            (Literal(LiteralInstance::AbstractInt(1)), None)
        );
        assert_eq!(
            parse_hex_int("0xf2fu"),
            (Literal(LiteralInstance::U32(0xf2f)), None)
        );
        assert_eq!(
            parse_hex_int("0x00fi"),
            (Literal(LiteralInstance::I32(0xf)), None)
        );
        assert_eq!(
            parse_hex_int("0x9999999999999999999999i"),
            (
                Literal(LiteralInstance::I32(0)),
                Some(ParseLiteralError::Overflow)
            )
        );
    }

    #[test]
    fn decimal_float() {
        assert_eq!(
            parse_float("0.e+4f"),
            (Literal(LiteralInstance::F32(0.0)), None)
        );
        assert_eq!(
            parse_float("01."),
            (Literal(LiteralInstance::AbstractFloat(1.0)), None)
        );
        assert_eq!(
            parse_float(".01"),
            (Literal(LiteralInstance::AbstractFloat(0.01)), None)
        );
        assert_eq!(
            parse_float(".0f"),
            (Literal(LiteralInstance::F32(0.0)), None)
        );
        assert_eq!(
            parse_float("0h"),
            (
                Literal(LiteralInstance::F16(wgsl_types::f16::from_f32(0.0))),
                None
            )
        );
        assert_eq!(
            parse_float("1e-3"),
            (Literal(LiteralInstance::AbstractFloat(1e-3)), None)
        );
        assert_eq!(
            parse_float("123.456e99lf"),
            (Literal(LiteralInstance::F64(123.456e99)), None)
        );
    }

    #[test]
    fn hex_float() {
        assert_eq!(
            parse_hex_float("0x0f"),
            (Literal(LiteralInstance::AbstractFloat(15.0)), None)
        );
        assert_eq!(
            parse_hex_float("0x0fp0f"),
            (Literal(LiteralInstance::F32(15.0)), None)
        );
        assert_eq!(
            parse_hex_float("0x0fp1f"),
            (Literal(LiteralInstance::F32(30.0)), None)
        );
    }

    #[test]
    fn simple_whole() {
        assert_eq!(parse_hex_float_str("1p0"), 1.0);
        assert_eq!(parse_hex_float_str("ap0"), 10.0);
        assert_eq!(parse_hex_float_str("ffp0"), 255.0);
    }

    #[test]
    fn with_exponent() {
        assert_eq!(parse_hex_float_str("1p9"), 512.0);
        assert_eq!(parse_hex_float_str("1p+4"), 16.0);
        assert_eq!(parse_hex_float_str("1p-1"), 0.5);
    }

    #[test]
    fn with_fraction() {
        assert_eq!(parse_hex_float_str("0.0"), 0.0);
        assert_eq!(parse_hex_float_str("1.0"), 1.0);
        assert_eq!(parse_hex_float_str("0.8"), 0.5);
        assert_eq!(parse_hex_float_str("0.4"), 0.25);
    }

    #[test]
    fn fraction_and_exponent() {
        // 0xa.fp+2 = (10 + 15/16) * 4 = 43.75
        assert_eq!(parse_hex_float_str("a.fp+2"), 43.75);
        // 0x1.fp-4 = (1 + 15/16) * 2^-4 = 0.12109375
        assert_eq!(parse_hex_float_str("1.fp-4"), 0.121_093_75);
        // 0x3.2p+2 = (3 + 2/16) * 4 = 12.5
        assert_eq!(parse_hex_float_str("3.2p+2"), 12.5);
    }

    #[test]
    fn no_exponent_with_dot() {
        assert_eq!(parse_hex_float_str(".3"), 0.1875);
        assert_eq!(parse_hex_float_str("a."), 10.0);
    }

    #[test]
    fn multi_digit_fraction() {
        // 0xff.13p13 = (255 + 1/16 + 3/256) * 2^13
        let expected = 255.074_218_75 * 8192.0;
        assert_eq!(parse_hex_float_str("ff.13p13"), expected);
    }

    #[test]
    fn uppercase() {
        assert_eq!(parse_hex_float_str("1P+4"), 16.0);
        assert_eq!(parse_hex_float_str("A.FP+2"), 43.75);
    }

    #[test]
    fn wgsl_spec_example() {
        // 0x80.8p-5 = (128 + 8/16) * 2^-5 = 4.015625
        assert_eq!(parse_hex_float_str("80.8p-5"), 4.015_625);
    }
}

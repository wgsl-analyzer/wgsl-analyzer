/// Holds the text of integer literal without the suffix.
///
/// When Rust gets a stable f16 type <https://github.com/rust-lang/rust/issues/116909>
/// then we can switch this to hold the actual values instead of just the text.
/// We do not want to add a dependency on `half` here,
/// since `half` depends on `syn` and takes excessively long to compile.
pub enum IntLiteralText<'source> {
    AbstractInt(&'source str),
    I32(&'source str),
    U32(&'source str),
    I64(&'source str),
    U64(&'source str),
}

#[must_use]
impl<'source> IntLiteralText<'source> {
    /// Parses a decimal integer literal from the given text.
    /// Intended to be used after lexing.
    ///
    /// # Panics
    /// Panics if the input text is invalid.
    #[must_use]
    pub fn parse_int(mut text: &'source str) -> Self {
        let digits = parse_decimal_digits(&mut text).expect("Invalid digits");
        let suffix = parse_int_suffix(&mut text);
        parse_eof(text).expect("Invalid literal");

        match suffix {
            IntSuffix::I32 => Self::I32(digits),
            IntSuffix::U32 => Self::U32(digits),
            IntSuffix::I64 => Self::I64(digits),
            IntSuffix::U64 => Self::U64(digits),
            IntSuffix::Abstract => Self::AbstractInt(digits),
        }
    }

    /// Parses a hexadecimal integer literal from the given text.
    /// Intended to be used after lexing.
    ///
    /// # Panics
    /// Panics if the input text is invalid.
    #[must_use]
    pub fn parse_hex_int(mut text: &'source str) -> Self {
        parse_hex_prefix(&mut text).expect("Invalid hex int");
        let digits = parse_hex_digits(&mut text).expect("Invalid digits");
        let suffix = parse_int_suffix(&mut text);
        parse_eof(text).expect("Invalid literal");

        match suffix {
            IntSuffix::I32 => Self::I32(digits),
            IntSuffix::U32 => Self::U32(digits),
            IntSuffix::I64 => Self::I64(digits),
            IntSuffix::U64 => Self::U64(digits),
            IntSuffix::Abstract => Self::AbstractInt(digits),
        }
    }
}

/// Holds the text of floating-point literal without the suffix.
#[derive(Debug)]
pub enum FloatLiteralText<'source> {
    AbstractFloat(&'source str),
    F16(&'source str),
    F32(&'source str),
    F64(&'source str),
}

impl<'source> FloatLiteralText<'source> {
    /// Parses a decimal floating point literal from the given text.
    /// Intended to be used after lexing.
    ///
    /// # Panics
    /// Panics if the input text is invalid.
    #[must_use]
    pub fn parse_float(mut text: &'source str) -> Self {
        let all_digits = Checkpoint::new(text);
        let _whole_digits = parse_decimal_digits(&mut text).unwrap_or("");
        let period = parse_period(&mut text);
        let _frac_digits = if period.is_ok() {
            parse_decimal_digits(&mut text).ok()
        } else {
            None
        };
        let _exponent = parse_decimal_exponent(&mut text).expect("Invalid exponent");

        let all_digits = all_digits.until(text);
        let suffix = parse_float_suffix(&mut text);
        parse_eof(text).expect("Invalid float");

        match suffix {
            FloatSuffix::F16 => Self::F16(all_digits),
            FloatSuffix::F32 => Self::F32(all_digits),
            FloatSuffix::F64 => Self::F64(all_digits),
            FloatSuffix::Abstract => Self::AbstractFloat(all_digits),
        }
    }

    /// Parses a hexadecimal floating point literal from the given text.
    /// Intended to be used after lexing.
    ///
    /// # Panics
    /// Panics if the input text is invalid.
    #[must_use]
    pub fn parse_hex_float(mut text: &'source str) -> Self {
        let all_digits = Checkpoint::new(text);
        parse_hex_prefix(&mut text).unwrap();
        let _whole_digits = parse_hex_digits(&mut text).unwrap_or("");
        let period = parse_period(&mut text);
        let _frac_digits = if period.is_ok() {
            parse_hex_digits(&mut text).ok()
        } else {
            None
        };
        let exponent = parse_hex_exponent(&mut text).expect("Invalid exponent");

        let all_digits = all_digits.until(text);
        // Hex floats only have a suffix if there is an exponent
        let suffix = if exponent.is_some() {
            parse_float_suffix(&mut text)
        } else {
            FloatSuffix::Abstract
        };
        parse_eof(text).expect("Invalid hex float");

        match suffix {
            FloatSuffix::F16 => Self::F16(all_digits),
            FloatSuffix::F32 => Self::F32(all_digits),
            FloatSuffix::F64 => Self::F64(all_digits),
            FloatSuffix::Abstract => Self::AbstractFloat(all_digits),
        }
    }
}

fn parse_hex_prefix(text: &mut &str) -> Result<(), ()> {
    if text.starts_with("0x") || text.starts_with("0X") {
        *text = &text[2..];
        Ok(())
    } else {
        Err(())
    }
}

/// Parse at least one decimal digit.
fn parse_decimal_digits<'source>(text: &mut &'source str) -> Result<&'source str, ()> {
    let end = text.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return Err(());
    }
    let (digits, rest) = text.split_at(end);
    *text = rest;
    Ok(digits)
}

/// Parse at least one hexadecimal digit.
fn parse_hex_digits<'source>(text: &mut &'source str) -> Result<&'source str, ()> {
    let end = text.bytes().take_while(u8::is_ascii_hexdigit).count();
    if end == 0 {
        return Err(());
    }
    let (digits, rest) = text.split_at(end);
    *text = rest;
    Ok(digits)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum IntSuffix {
    I32,
    U32,
    // SHADER_INT64
    I64,
    U64,
    Abstract,
}

/// Parse an int suffix if there is one.
fn parse_int_suffix(text: &mut &str) -> IntSuffix {
    // future reference: naga has li and lu suffix for 64bit literals.
    if let Some(remainder) = text.strip_prefix("lu") {
        *text = remainder;
        IntSuffix::U64
    } else if let Some(remainder) = text.strip_prefix("li") {
        *text = remainder;
        IntSuffix::I64
    } else if let Some(remainder) = text.strip_prefix('u') {
        *text = remainder;
        IntSuffix::U32
    } else if let Some(remainder) = text.strip_prefix('i') {
        *text = remainder;
        IntSuffix::I32
    } else {
        IntSuffix::Abstract
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum FloatSuffix {
    F16,
    F32,
    F64,
    Abstract,
}

/// Parse a float suffix if there is one.
fn parse_float_suffix(text: &mut &str) -> FloatSuffix {
    // future reference: naga has lf suffix for 64bit literals.
    if let Some(remainder) = text.strip_prefix("lf") {
        *text = remainder;
        FloatSuffix::F64
    } else if let Some(remainder) = text.strip_prefix('f') {
        *text = remainder;
        FloatSuffix::F32
    } else if let Some(remainder) = text.strip_prefix('h') {
        *text = remainder;
        FloatSuffix::F16
    } else {
        FloatSuffix::Abstract
    }
}

fn parse_period(text: &mut &str) -> Result<(), ()> {
    if let Some(remainder) = text.strip_prefix('.') {
        *text = remainder;
        Ok(())
    } else {
        Err(())
    }
}

/// Parse a decimal exponent, if there is one.
fn parse_decimal_exponent<'source>(text: &mut &'source str) -> Result<Option<&'source str>, ()> {
    let Some(mut remainder) = text.strip_prefix(['e', 'E']) else {
        return Ok(None); // No exponent
    };
    let exponent = Checkpoint::new(remainder);

    remainder = remainder.trim_prefix(['+', '-']);
    let _digits = parse_decimal_digits(&mut remainder)?;
    *text = remainder;
    Ok(Some(exponent.until(remainder)))
}

/// Parse a exponent of a hexadecimal float, if there is one.
fn parse_hex_exponent<'source>(text: &mut &'source str) -> Result<Option<&'source str>, ()> {
    let Some(mut remainder) = text.strip_prefix(['p', 'P']) else {
        return Ok(None); // No exponent
    };
    let exponent = Checkpoint::new(remainder);

    remainder = remainder.trim_prefix(['+', '-']);
    let _digits = parse_decimal_digits(&mut remainder)?;
    *text = remainder;
    Ok(Some(exponent.until(remainder)))
}

const fn parse_eof(text: &str) -> Result<(), ()> {
    if text.is_empty() { Ok(()) } else { Err(()) }
}

struct Checkpoint<'source> {
    text: &'source str,
}
impl<'source> Checkpoint<'source> {
    const fn new(text: &'source str) -> Self {
        Self { text }
    }

    fn until(
        self,
        other: &str,
    ) -> &'source str {
        &self.text[..(self.text.len() - other.len())]
    }
}

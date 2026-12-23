macro_rules! sc {
    ($value:literal) => {{
        const STRING_CONTAINER: dprint_core::formatting::StringContainer =
            crate::print_item_buffer::string_container::sc_const($value);
        &STRING_CONTAINER
    }};
}

pub(crate) use sc;

#[expect(clippy::as_conversions, reason = "This must be a const fn.")]
#[expect(clippy::cast_possible_truncation, reason = "This must be a const fn.")]
pub(crate) const fn sc_const(value: &'static str) -> dprint_core::formatting::StringContainer {
    assert!(
        value.is_ascii(),
        "Unsupported character. Only ASCII characters are known to have a Unicode width of 1. Don't use this macro in this case."
    );
    dprint_core::formatting::StringContainer::proc_macro_new_with_char_count(
        value,
        value.len() as u32,
    )
}

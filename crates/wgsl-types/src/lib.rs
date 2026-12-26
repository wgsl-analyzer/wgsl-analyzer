#![cfg_attr(doc, doc = include_str!("../README.md"))]
#![expect(clippy::min_ident_chars, reason = "inherited from wesl-rs")]
#![expect(clippy::missing_const_for_fn, reason = "inherited from wesl-rs")]
#![expect(clippy::must_use_candidate, reason = "inherited from wesl-rs")]
#![expect(clippy::disallowed_names, reason = "inherited from wesl-rs")]
#![expect(clippy::wildcard_enum_match_arm, reason = "inherited from wesl-rs")]
#![expect(clippy::as_conversions, reason = "inherited from wesl-rs")]
#![expect(clippy::cast_possible_truncation, reason = "inherited from wesl-rs")]
#![expect(clippy::cast_possible_wrap, reason = "inherited from wesl-rs")]
#![expect(clippy::cast_sign_loss, reason = "inherited from wesl-rs")]
#![expect(clippy::cast_lossless, reason = "inherited from wesl-rs")]
#![expect(clippy::missing_panics_doc, reason = "inherited from wesl-rs")]
#![expect(clippy::single_char_lifetime_names, reason = "inherited from wesl-rs")]
#![expect(clippy::trivially_copy_pass_by_ref, reason = "inherited from wesl-rs")]
#![expect(clippy::match_same_arms, reason = "inherited from wesl-rs")]
#![expect(clippy::enum_variant_names, reason = "inherited from wesl-rs")]
#![expect(clippy::little_endian_bytes, reason = "inherited from wesl-rs")]
#![expect(clippy::unseparated_literal_suffix, reason = "inherited from wesl-rs")]
#![expect(clippy::assert_is_empty, reason = "inherited from wesl-rs")]
#![expect(clippy::or_fun_call, reason = "inherited from wesl-rs")]
#![expect(clippy::impl_trait_in_params, reason = "inherited from wesl-rs")]
#![expect(clippy::return_self_not_must_use, reason = "inherited from wesl-rs")]
#![expect(clippy::unnecessary_box_returns, reason = "inherited from wesl-rs")]
#![expect(clippy::definition_in_module_root, reason = "inherited from wesl-rs")]
#![expect(clippy::unnecessary_safety_comment, reason = "inherited from wesl-rs")]
#![expect(clippy::unnecessary_wraps, reason = "inherited from wesl-rs")]
#![expect(clippy::if_not_else, reason = "inherited from wesl-rs")]
#![expect(
    clippy::map_with_unused_argument_over_ranges,
    reason = "inherited from wesl-rs"
)]
#![expect(
    clippy::decimal_literal_representation,
    reason = "inherited from wesl-rs"
)]
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "inherited from wesl-rs"
)]
#![expect(
    clippy::doc_paragraphs_missing_punctuation,
    reason = "inherited from wesl-rs"
)]
#![expect(clippy::todo, reason = "oh no, but inherited from wesl-rs")]
#![expect(clippy::clone_on_ref_ptr, reason = "oh no, but inherited from wesl-rs")]
#![expect(clippy::mod_module_files, reason = "oh no, but inherited from wesl-rs")]
#![expect(
    clippy::partial_pub_fields,
    reason = "unsure, but inherited from wesl-rs"
)]
#![expect(clippy::use_debug, reason = "unsure, but inherited from wesl-rs")]
#![expect(
    clippy::integer_division,
    reason = "unsure, but inherited from wesl-rs"
)]
#![expect(clippy::map_err_ignore, reason = "unsure, but inherited from wesl-rs")]
#![expect(
    clippy::suboptimal_flops,
    reason = "unsure, but inherited from wesl-rs"
)]
#![expect(clippy::float_cmp, reason = "unsure, but inherited from wesl-rs")]
#![expect(
    clippy::modulo_arithmetic,
    reason = "unsure, but inherited from wesl-rs"
)]
mod display;
mod error;
mod mem;

pub mod builtin;
pub mod conv;
pub mod idents;
pub mod inst;
pub mod syntax;
pub mod tplt;
pub mod ty;

pub use error::Error;
pub use inst::Instance;
pub use ty::Type;

pub use half::f16;

use tplt::TpltParam;

/// Function call signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallSignature {
    pub name: String,
    pub tplt: Option<Vec<TpltParam>>,
    pub args: Vec<Type>,
}

/// Shader compilation stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage {
    /// Shader module creation.
    Const,
    /// Pipeline creation.
    Override,
    /// Shader execution.
    Exec,
}

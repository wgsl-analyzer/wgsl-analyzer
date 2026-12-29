use std::{fmt, hash, iter, mem};

use ast::{Expression as AstExpression, IdentExpression as AstIdentExpression};
use base_db::{EditionedFileId, FileId, FileRange, Intern as _, Lookup as _, TextRange};
use hir::{AddressSpace, Field, HasSource as _, Semantics};
use hir_def::{
    InFile,
    db::Location,
    item_tree::{ItemTree, Name},
    signature::FieldId,
};
use hir_ty::{
    function::FunctionDetails,
    infer::StructInference,
    layout::FieldLayout,
    lower::ResolvedCall,
    ty::pretty::{TypeVerbosity, pretty_type_with_verbosity},
};
use ide_db::text_edit::TextEdit;
use itertools::Itertools as _;
use rowan::NodeOrToken;
use rustc_hash::FxHashSet;
use smallvec::{SmallVec, smallvec};
use syntax::{AstChildren, AstNode as _, HasName as _, SyntaxNode, ast};

use crate::RootDatabase;

#[derive(Clone, Debug, Default)]
pub struct InlayHintsConfig {
    pub render_colons: bool,
    pub enabled: bool,
    pub type_hints: bool,
    pub parameter_hints: bool,
    pub struct_layout_hints: Option<StructLayoutHints>,
    pub type_verbosity: TypeVerbosity,
    pub fields_to_resolve: InlayFieldsToResolve,
}

#[derive(Clone, Copy, Debug)]
pub enum StructLayoutHints {
    Offset,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InlayKind {
    Type,
    Parameter,
    StructLayout,
}

#[derive(Debug, Hash)]
pub enum InlayHintPosition {
    Before,
    After,
}

#[derive(Debug)]
pub struct InlayHint {
    /// The text range this inlay hint applies to.
    pub range: TextRange,
    pub position: InlayHintPosition,
    pub pad_left: bool,
    pub pad_right: bool,
    /// The kind of this inlay hint.
    pub kind: InlayKind,
    /// The actual label to show in the inlay hint.
    pub label: InlayHintLabel,
    /// Text edit to apply when "accepting" this inlay hint.
    pub text_edit: Option<LazyProperty<TextEdit>>,
    /// Range to recompute inlay hints when trying to resolve for this hint. If this is none, the
    /// hint does not support resolving.
    pub resolve_parent: Option<TextRange>,
}

/// A type signaling that a value is either computed, or is available for computation.
#[derive(Clone, Debug)]
pub enum LazyProperty<T> {
    Computed(T),
    Lazy,
}

impl<T> LazyProperty<T> {
    pub fn computed(self) -> Option<T> {
        match self {
            Self::Computed(value) => Some(value),
            Self::Computed(_) | Self::Lazy => None,
        }
    }

    pub const fn is_lazy(&self) -> bool {
        matches!(self, Self::Lazy)
    }
}

impl hash::Hash for InlayHint {
    fn hash<Hasher>(
        &self,
        state: &mut Hasher,
    ) where
        Hasher: hash::Hasher,
    {
        self.range.hash(state);
        self.position.hash(state);
        self.pad_left.hash(state);
        self.pad_right.hash(state);
        // self.kind.hash(state);
        self.label.hash(state);
        mem::discriminant(&self.text_edit).hash(state);
    }
}

impl InlayHint {
    fn closing_paren_after(
        kind: InlayKind,
        range: TextRange,
    ) -> Self {
        Self {
            range,
            position: InlayHintPosition::After,
            pad_left: false,
            pad_right: false,
            kind,
            label: InlayHintLabel::from(")"),
            text_edit: None,
            resolve_parent: None,
        }
    }
}
#[derive(Debug, Hash)]
pub enum InlayTooltip {
    String(String),
    Markdown(String),
}

#[derive(Default, Hash)]
pub struct InlayHintLabel {
    pub parts: SmallVec<[InlayHintLabelPart; 1]>,
}

impl InlayHintLabel {
    pub fn simple<Stringy>(
        stringy: Stringy,
        tooltip: Option<LazyProperty<InlayTooltip>>,
        linked_location: Option<LazyProperty<FileRange>>,
    ) -> Self
    where
        Stringy: Into<String>,
    {
        Self {
            parts: smallvec![InlayHintLabelPart {
                text: stringy.into(),
                linked_location,
                tooltip
            }],
        }
    }

    pub fn prepend_str(
        &mut self,
        string: &str,
    ) {
        match &mut *self.parts {
            [
                InlayHintLabelPart {
                    text,
                    linked_location: None,
                    tooltip: None,
                },
                ..,
            ] => text.insert_str(0, string),
            _ => self.parts.insert(
                0,
                InlayHintLabelPart {
                    text: string.into(),
                    linked_location: None,
                    tooltip: None,
                },
            ),
        }
    }

    pub fn append_str(
        &mut self,
        string: &str,
    ) {
        match &mut *self.parts {
            [
                ..,
                InlayHintLabelPart {
                    text,
                    linked_location: None,
                    tooltip: None,
                },
            ] => text.push_str(string),
            _ => self.parts.push(InlayHintLabelPart {
                text: string.into(),
                linked_location: None,
                tooltip: None,
            }),
        }
    }

    pub fn append_part(
        &mut self,
        part: InlayHintLabelPart,
    ) {
        if part.linked_location.is_none()
            && part.tooltip.is_none()
            && let Some(InlayHintLabelPart {
                text,
                linked_location: None,
                tooltip: None,
            }) = self.parts.last_mut()
        {
            text.push_str(&part.text);
            return;
        }
        self.parts.push(part);
    }
}

impl From<String> for InlayHintLabel {
    fn from(value: String) -> Self {
        Self {
            parts: smallvec![InlayHintLabelPart {
                text: value,
                linked_location: None,
                tooltip: None
            }],
        }
    }
}

impl From<&str> for InlayHintLabel {
    fn from(value: &str) -> Self {
        Self {
            parts: smallvec![InlayHintLabelPart {
                text: value.into(),
                linked_location: None,
                tooltip: None
            }],
        }
    }
}

impl fmt::Display for InlayHintLabel {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            formatter,
            "{}",
            self.parts.iter().map(|part| &part.text).format("")
        )
    }
}

impl fmt::Debug for InlayHintLabel {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        formatter.debug_list().entries(&self.parts).finish()
    }
}

pub struct InlayHintLabelPart {
    pub text: String,
    /// Source location represented by this label part. The client will use this to fetch the part's
    /// hover tooltip, and Ctrl+Clicking the label part will navigate to the definition the location
    /// refers to (not necessarily the location itself).
    /// When setting this, no tooltip must be set on the containing hint, or VS Code will display
    /// them both.
    pub linked_location: Option<LazyProperty<FileRange>>,
    /// The tooltip to show when hovering over the inlay hint, this may invoke other actions like
    /// hover requests to show.
    pub tooltip: Option<LazyProperty<InlayTooltip>>,
}

impl hash::Hash for InlayHintLabelPart {
    fn hash<Hasher>(
        &self,
        state: &mut Hasher,
    ) where
        Hasher: hash::Hasher,
    {
        self.text.hash(state);
        self.linked_location.is_some().hash(state);
        self.tooltip.is_some().hash(state);
    }
}

impl fmt::Debug for InlayHintLabelPart {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self {
                text,
                linked_location: None,
                tooltip: None | Some(LazyProperty::Lazy),
            } => text.fmt(formatter),
            Self {
                text,
                linked_location,
                tooltip,
            } => formatter
                .debug_struct("InlayHintLabelPart")
                .field("text", text)
                .field("linked_location", linked_location)
                .field(
                    "tooltip",
                    &tooltip.as_ref().map_or("", |property| match property {
                        LazyProperty::Computed(
                            InlayTooltip::String(text) | InlayTooltip::Markdown(text),
                        ) => text,
                        LazyProperty::Lazy => "",
                    }),
                )
                .finish(),
        }
    }
}

pub(crate) fn inlay_hints(
    db: &RootDatabase,
    file_id: FileId,
    range_limit: Option<TextRange>,
    config: &InlayHintsConfig,
) -> Vec<InlayHint> {
    let semantics = Semantics::new(db);
    let file_id = EditionedFileId::from_file(db, file_id);
    let file = semantics.parse(file_id);

    let mut hints = Vec::new();

    if let Some(range_limit) = range_limit {
        match file.syntax().covering_element(range_limit) {
            NodeOrToken::Token(_) => return hints,
            NodeOrToken::Node(node) => {
                for inner_child_node in node
                    .descendants()
                    .filter(|descendant| range_limit.contains_range(descendant.text_range()))
                {
                    get_hints(&mut hints, file_id, &semantics, config, &inner_child_node);
                }

                get_struct_layout_hints(&mut hints, file_id, &semantics, config);
            },
        }
    } else {
        for node in file.syntax().descendants() {
            get_hints(&mut hints, file_id, &semantics, config, &node);
        }

        get_struct_layout_hints(&mut hints, file_id, &semantics, config);
    }

    hints
}

fn get_struct_layout_hints(
    hints: &mut Vec<InlayHint>,
    file_id: EditionedFileId,
    semantics: &Semantics<'_>,
    config: &InlayHintsConfig,
) -> Option<()> {
    let display_kind = config.struct_layout_hints?;

    let module_info = ItemTree::of(semantics.db, file_id);

    for r#struct in module_info.structs() {
        let r#struct = Location::new(file_id, r#struct).intern(semantics.db);
        let field_types = &StructInference::of(semantics.db, r#struct).fields;

        // TODO check uniform_buffer_standard_layout extension here
        // https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1358
        let address_space = if semantics.db.struct_is_used_in_uniform(r#struct, file_id) {
            AddressSpace::Uniform
        } else {
            AddressSpace::Storage
        };

        hir_ty::layout::struct_member_layout(
            field_types,
            semantics.db,
            address_space,
            |field, _, field_layout| {
                let FieldLayout {
                    offset,
                    align: _,
                    size: _,
                } = field_layout;
                let field = Field {
                    id: FieldId { r#struct, field },
                };

                let source = field.source(semantics.db)?.value;

                // this is only necessary because the field syntax nodes include the whitespace to the next line...
                let actual_last_token =
                    iter::successors(source.syntax().last_token(), rowan::SyntaxToken::prev_token)
                        .find(|token| !token.kind().is_trivia())?;
                let range = TextRange::new(
                    source.syntax().text_range().start(),
                    actual_last_token.text_range().end(),
                );

                hints.push(InlayHint {
                    range,
                    position: InlayHintPosition::After,
                    pad_left: false,
                    pad_right: false,
                    kind: InlayKind::StructLayout,
                    label: match display_kind {
                        StructLayoutHints::Offset => format!("{offset}").into(),
                    },
                    text_edit: None,
                    resolve_parent: Some(range),
                });

                Some(())
            },
        );
    }

    Some(())
}

fn get_hints(
    hints: &mut Vec<InlayHint>,
    file_id: EditionedFileId,
    semantics: &Semantics<'_>,
    config: &InlayHintsConfig,
    node: &SyntaxNode,
) -> Option<()> {
    if let Some(expression) = AstExpression::cast(node.clone()) {
        match &expression {
            AstExpression::FunctionCall(function_call_expression) => {
                if !config.parameter_hints {
                    return None;
                }
                function_hints(
                    hints,
                    file_id,
                    semantics,
                    config,
                    node,
                    &function_call_expression.ident_expression()?,
                    function_call_expression.parameters()?.arguments(),
                )?;
            },
            AstExpression::InfixExpression(_)
            | AstExpression::PrefixExpression(_)
            | AstExpression::Literal(_)
            | AstExpression::ParenthesisExpression(_)
            | AstExpression::FieldExpression(_)
            | AstExpression::IndexExpression(_)
            | AstExpression::IdentExpression(_) => {},
        }
    } else if let Some((binding, r#type)) = ast::LetDeclaration::cast(node.clone())
        .and_then(|statement| Some((statement.name()?, statement.r#type())))
        .or_else(|| {
            let statement = ast::ConstantDeclaration::cast(node.clone())?;
            Some((statement.name()?, statement.r#type()))
        })
        .or_else(|| {
            let statement = ast::VariableDeclaration::cast(node.clone())?;
            Some((statement.name()?, statement.r#type()))
        })
        .or_else(|| {
            let statement = ast::OverrideDeclaration::cast(node.clone())?;
            Some((statement.name()?, statement.r#type()))
        })
    {
        if !config.type_hints {
            return None;
        }

        declaration_type_hints(
            hints,
            file_id,
            semantics,
            config,
            node,
            &binding,
            r#type.as_ref(),
        )?;
    }

    Some(())
}

fn declaration_type_hints(
    hints: &mut Vec<InlayHint>,
    file_id: EditionedFileId,
    semantics: &Semantics<'_>,
    config: &InlayHintsConfig,
    node: &SyntaxNode,
    binding: &ast::Name,
    r#type: Option<&ast::TypeSpecifier>,
) -> Option<()> {
    // Don't display the hint if the user wrote a type
    if r#type.is_some() {
        return None;
    }
    let container = semantics.find_container(file_id, node)?;
    let r#type = semantics
        .analyze(container.as_def_with_body_id()?)
        .type_of_binding(binding)?;

    let mut label = InlayHintLabel::from(pretty_type_with_verbosity(
        semantics.db,
        r#type,
        config.type_verbosity,
    ));
    if config.render_colons {
        label.prepend_str(": ");
    }
    hints.push(InlayHint {
        range: binding.ident_token()?.text_range(),
        position: InlayHintPosition::After,
        pad_left: !config.render_colons,
        pad_right: false,
        kind: InlayKind::Type,
        label,
        text_edit: None,
        resolve_parent: None,
    });

    Some(())
}

fn function_hints(
    hints: &mut Vec<InlayHint>,
    file_id: EditionedFileId,
    semantics: &Semantics<'_>,
    config: &InlayHintsConfig,
    node: &SyntaxNode,
    expression: &AstIdentExpression,
    parameter_expressions: AstChildren<AstExpression>,
) -> Option<()> {
    let container = semantics.find_container(file_id, expression.syntax())?;
    let analyzed = semantics.analyze(container.as_def_with_body_id()?);
    let expression = analyzed.ident_expression_id(expression)?;
    let resolved = analyzed.infer.call_resolution(expression)?;
    let function = match resolved {
        ResolvedCall::Function(function) => function.lookup(analyzed.db),
        ResolvedCall::OtherTypeInitializer(_) => return None,
    };
    let param_hints = function
        .parameter_names()
        .zip(parameter_expressions)
        .filter(|&(name, _)| !Name::is_missing(name))
        .filter(|(parameter_name, expression)| {
            !should_hide_param_name_hint(function, parameter_name, expression)
        })
        .map(|(param_name, expression)| {
            let mut label = InlayHintLabel::from(param_name);
            if config.render_colons {
                label.append_str(":");
            }
            InlayHint {
                range: expression.syntax().text_range(),
                position: InlayHintPosition::Before,
                pad_left: false,
                pad_right: true,
                kind: InlayKind::Parameter,
                label,
                text_edit: None,
                resolve_parent: None,
            }
        });
    hints.extend(param_hints);
    Some(())
}

// taken from https://github.com/rust-lang/rust-analyzer/blob/7308b3ef413cad8c211e239d32c9fab29ae2e664/crates/ide/src/inlay_hints.rs#L422

fn should_hide_param_name_hint(
    function: &FunctionDetails,
    param_name: &str,
    argument: &AstExpression,
) -> bool {
    // These are to be tested in the `parameter_hint_heuristics` test
    // hide when:
    // - the parameter name is a suffix of the function's name
    // - the argument is a qualified constructing or call expression where the qualifier is an ADT
    // - exact argument<->parameter match(ignoring leading and trailing underscore) or
    //   parameter is a prefix/suffix of argument with _ splitting it off
    // - param is a well known name in a unary function

    let param_name = param_name.trim_matches('_');
    if param_name.is_empty() {
        return true;
    }

    if function.parameters.len() == 1 {
        if is_param_name_suffix_of_fn_name(param_name, function.name.as_str()) {
            return true;
        }
        if is_obvious_parameter(param_name) {
            return true;
        }
    }

    is_argument_similar_to_parameter_name(argument, param_name)
}

/// Hide the parameter name of a unary function if it is a `_` - prefixed suffix of the function's name, or equal.
///
/// `fn strip_suffix(suffix)` will be hidden.
/// `fn stripsuffix(suffix)` will not be hidden.
fn is_param_name_suffix_of_fn_name(
    param_name: &str,
    fn_name: &str,
) -> bool {
    fn_name == param_name
        || fn_name
            .len()
            .checked_sub(param_name.len())
            .and_then(|at| fn_name.is_char_boundary(at).then(|| fn_name.split_at(at)))
            .is_some_and(|(prefix, suffix)| {
                suffix.eq_ignore_ascii_case(param_name) && prefix.ends_with('_')
            })
}

fn is_argument_similar_to_parameter_name(
    expression: &AstExpression,
    param_name: &str,
) -> bool {
    let Some(argument) = get_string_representation(expression) else {
        return false;
    };

    // std is honestly too panic happy...
    let str_split_at = |str: &str, index| {
        str.is_char_boundary(index)
            .then(|| argument.split_at(index))
    };

    let param_name = param_name.trim_start_matches('_');
    let argument = argument.trim_start_matches('_');

    // prefix match
    match str_split_at(argument, param_name.len()) {
        Some((prefix, rest)) if prefix.eq_ignore_ascii_case(param_name) => {
            return rest.is_empty() || rest.starts_with('_');
        },
        _ => (),
    }
    // postfix match
    match argument
        .len()
        .checked_sub(param_name.len())
        .and_then(|at| str_split_at(argument, at))
    {
        Some((rest, suffix)) if param_name.eq_ignore_ascii_case(suffix) => {
            return rest.is_empty() || rest.ends_with('_');
        },
        _ => (),
    }

    // mixed camelCase/snake_case
    compare_ignore_case_convention(argument, param_name)
}

fn is_obvious_parameter(param_name: &str) -> bool {
    let is_obvious_param_name = matches!(param_name, "predicate" | "value");
    param_name.len() == 1 || is_obvious_param_name
}

fn compare_ignore_case_convention(
    argument: &str,
    param_name: &str,
) -> bool {
    argument
        .chars()
        .filter(|&character| character != '_')
        .zip(param_name.chars().filter(|&character| character != '_'))
        .all(|(argument, param_name)| argument.eq_ignore_ascii_case(&param_name))
}

fn get_string_representation(expression: &AstExpression) -> Option<String> {
    match expression {
        AstExpression::IdentExpression(expression) => {
            Some(expression.path()?.segments().last()?.text().to_owned())
        },
        AstExpression::FunctionCall(expression) => Some(
            expression
                .ident_expression()?
                .path()?
                .segments()
                .last()?
                .text()
                .to_owned(),
        ),
        AstExpression::PrefixExpression(expression) => {
            get_string_representation(&expression.expression()?)
        },
        AstExpression::IndexExpression(expression) => {
            get_string_representation(&expression.expression()?)
        },
        AstExpression::FieldExpression(expression) => Some(expression.field()?.text().to_owned()),
        AstExpression::InfixExpression(_)
        | AstExpression::Literal(_)
        | AstExpression::ParenthesisExpression(_) => None,
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct InlayFieldsToResolve {
    pub resolve_text_edits: bool,
    pub resolve_hint_tooltip: bool,
    pub resolve_label_tooltip: bool,
    pub resolve_label_location: bool,
    pub resolve_label_command: bool,
}

impl InlayFieldsToResolve {
    #[must_use]
    pub fn from_client_capabilities(client_capability_fields: &FxHashSet<&str>) -> Self {
        Self {
            resolve_text_edits: client_capability_fields.contains("textEdits"),
            resolve_hint_tooltip: client_capability_fields.contains("tooltip"),
            resolve_label_tooltip: client_capability_fields.contains("label.tooltip"),
            resolve_label_location: client_capability_fields.contains("label.location"),
            resolve_label_command: client_capability_fields.contains("label.command"),
        }
    }

    #[must_use]
    pub const fn empty() -> Self {
        Self {
            resolve_text_edits: false,
            resolve_hint_tooltip: false,
            resolve_label_tooltip: false,
            resolve_label_location: false,
            resolve_label_command: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use base_db::EditionedFileId;
    use expect_test::expect;
    use hir::Semantics;
    use stdx::itertools::Itertools as _;

    use crate::{
        InlayHintsConfig, fixture,
        inlay_hints::{StructLayoutHints, get_struct_layout_hints},
    };

    #[expect(
        clippy::needless_pass_by_value,
        reason = "easier to use with expect! macro"
    )]
    fn check(
        source: &str,
        expect: expect_test::Expect,
    ) {
        let (analysis, file_id) = fixture::single_file_db(source);
        let mut buffer = Vec::new();
        let semantics = Semantics::new(&analysis.db);
        let file_id = EditionedFileId::from_file(&analysis.db, file_id);
        get_struct_layout_hints(
            &mut buffer,
            file_id,
            &semantics,
            &InlayHintsConfig {
                struct_layout_hints: Some(StructLayoutHints::Offset),
                ..Default::default()
            },
        )
        .unwrap();
        let lines = buffer
            .iter()
            .map(|inlay_hint| format!("{inlay_hint:?}"))
            .join("\n");
        expect.assert_eq(&lines);
    }

    #[test]
    fn struct_layout_hints() {
        check(
            "
struct Foo { foo1: bool, foo2: array<u32, 3>, foo3: bool, foo4: bool }
var<uniform> x: Foo;

struct Bar { bar1: bool, bar2: array<u32, 3>, bar3: bool, bar4: bool }
var<storage> x: Bar;
            ",
            expect![[r#"
                InlayHint { range: 13..23, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["0"], text_edit: None, resolve_parent: Some(13..23) }
                InlayHint { range: 25..44, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["4"], text_edit: None, resolve_parent: Some(25..44) }
                InlayHint { range: 46..56, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["64"], text_edit: None, resolve_parent: Some(46..56) }
                InlayHint { range: 58..68, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["68"], text_edit: None, resolve_parent: Some(58..68) }
                InlayHint { range: 106..116, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["0"], text_edit: None, resolve_parent: Some(106..116) }
                InlayHint { range: 118..137, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["4"], text_edit: None, resolve_parent: Some(118..137) }
                InlayHint { range: 139..149, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["16"], text_edit: None, resolve_parent: Some(139..149) }
                InlayHint { range: 151..161, position: After, pad_left: false, pad_right: false, kind: StructLayout, label: ["20"], text_edit: None, resolve_parent: Some(151..161) }"#]],
        );
    }
}

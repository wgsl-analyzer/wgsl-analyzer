use itertools::Itertools as _;
use rowan::{NodeOrToken, SyntaxToken};
use syntax::{
    AstNode as _, SyntaxKind,
    ast::{self, ImportTree},
};

use crate::{
    FormattingOptions,
    ast_parse::{
        DiscardBlankspace, DiscardBraces, DiscardComma, NoTrivia, StopAtNewline, Succeeding,
        parse_end, parse_many_nodes_with, parse_node_with, syntax_iter,
    },
    context_policies::statement_needs_semicolon_policy,
    generators::node::gen_node_with_trivia,
    multiline_group::MultilineGroup,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::FormatDocumentResult,
};

// TODO(MonaMayrhofer,post-1.0) Collapse imports
// import bevy:a;
// import bevy:b;
// import bevy:{a,b};
//
// This is best done using a ParsedImports struct with a parse_imports() function (similar to how comments are handled)
// then a ParsedImports::simplify that collapses them.
// Vec<Comment> are either attached to after import items (or a the end of an import collection {a, b, /*hi*/})

pub(crate) fn gen_import_package_relative(
    #[expect(unused, reason = "no config is necessary here (yet)")] options: &FormattingOptions,
    node: &ast::ImportPackageRelative,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(node.syntax());
    parse_node_with(&mut syntax, NoTrivia).expect_kind(ast::SyntaxKind::Package)?;
    parse_node_with(&mut syntax, NoTrivia).expect_kind(ast::SyntaxKind::ColonColon)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.push_sc(sc!("package"));
    formatted.push_sc(sc!("::"));
    Ok(formatted)
}
pub(crate) fn gen_import_super_relative(
    options: &FormattingOptions,
    node: &ast::ImportSuperRelative,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(node.syntax());

    let items = parse_many_nodes_with(
        &mut syntax,
        (DiscardBlankspace, DiscardComma, DiscardBlankspace),
    )
    .filter(|node| !node.is_whitespace())
    .collect::<Vec<_>>();

    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();

    for item in items {
        formatted.extend(gen_node_with_trivia(options, &item)?);
    }
    Ok(formatted)
}
pub(crate) fn gen_import_item(
    options: &FormattingOptions,
    node: &ast::ImportItem,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(node.syntax());
    let item_name =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Name)?;
    let item_as = parse_node_with(&mut syntax, NoTrivia).only_if_kind(SyntaxKind::As, &mut syntax);
    let item_alias = if item_as.is_some() {
        Some(parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Name)?)
    } else {
        None
    };
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.extend(gen_node_with_trivia(options, &item_name)?);
    if let Some(item_alias) = item_alias {
        formatted.request(Request::expect(RequestItem::Space));
        formatted.push_sc(sc!("as"));
        formatted.request(Request::expect(RequestItem::Space));
        formatted.extend(gen_node_with_trivia(options, &item_alias)?);
    }
    Ok(formatted)
}
pub(crate) fn gen_import_path(
    options: &FormattingOptions,
    node: &ast::ImportPath,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(node.syntax());
    let item_name =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Name)?;
    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::ColonColon)?;
    let item_path_rest = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ImportPath, &mut syntax);
    let item_collection_rest = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ImportCollection, &mut syntax);
    let item_item = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ImportItem, &mut syntax);
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();

    formatted.extend(gen_node_with_trivia(options, &item_name)?);
    formatted.push_sc(sc!("::"));

    if let Some(path) = item_path_rest {
        formatted.extend(gen_node_with_trivia(options, &path)?);
    }
    if let Some(collection) = item_collection_rest {
        formatted.extend(gen_node_with_trivia(options, &collection)?);
    }
    if let Some(item) = item_item {
        formatted.extend(gen_node_with_trivia(options, &item)?);
    }

    Ok(formatted)
}

pub(crate) struct CmpImportTree<'tree>(pub(crate) &'tree ImportTree);
impl PartialEq for CmpImportTree<'_> {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        self.partial_cmp(other) == Some(std::cmp::Ordering::Equal)
    }
}
impl Eq for CmpImportTree<'_> {}
impl PartialOrd for CmpImportTree<'_> {
    #[expect(
        clippy::min_ident_chars,
        reason = "A and B are good names for comparing things and keep code terse"
    )]
    fn partial_cmp(
        &self,
        other: &Self,
    ) -> Option<std::cmp::Ordering> {
        let a = self;
        let b = other;

        match (a.0, b.0) {
            (ImportTree::ImportItem(a), ImportTree::ImportItem(b)) => {
                let a = a.name().and_then(|name| name.ident_token());
                let b = b.name().and_then(|name| name.ident_token());
                let a = a.as_ref().map(SyntaxToken::text);
                let b = b.as_ref().map(SyntaxToken::text);
                Some(a.cmp(&b))
            },
            (ImportTree::ImportPath(a_path), ImportTree::ImportPath(b_path)) => {
                let a = a_path.name().and_then(|name| name.ident_token());
                let b = b_path.name().and_then(|name| name.ident_token());
                let a = a.as_ref().map(SyntaxToken::text);
                let b = b.as_ref().map(SyntaxToken::text);
                match a.cmp(&b) {
                    std::cmp::Ordering::Equal => {
                        let a = a_path.item();
                        let a = a.as_ref().map(CmpImportTree);
                        let b = b_path.item();
                        let b = b.as_ref().map(CmpImportTree);
                        a.partial_cmp(&b)
                    },
                    order @ (std::cmp::Ordering::Less | std::cmp::Ordering::Greater) => Some(order),
                }
            },

            (ImportTree::ImportCollection(_), ImportTree::ImportCollection(_)) => None,

            (ImportTree::ImportItem(_), _) => Some(std::cmp::Ordering::Less),
            #[expect(clippy::match_same_arms, reason = "Order of matches is important")]
            (_, ImportTree::ImportItem(_)) => Some(std::cmp::Ordering::Greater),
            (ImportTree::ImportCollection(_), _) => Some(std::cmp::Ordering::Greater),
            (_, ImportTree::ImportCollection(_)) => Some(std::cmp::Ordering::Less),
        }
    }
}

/// Generate an import collection.
///
/// # Panics
/// If there are two import collections immediately nested within another import collection.
/// ```wgsl
/// import aa::bb::{{a}, {b}};
/// ```
///
/// This should be enforced by the unit test below.
pub(crate) fn gen_import_collection(
    options: &FormattingOptions,
    node: &ast::ImportCollection,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(node.syntax());

    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::BraceLeft)?;

    let mut items = parse_many_nodes_with(
        &mut syntax,
        (
            Succeeding(StopAtNewline),
            DiscardBlankspace,
            DiscardComma,
            DiscardBraces,
        ),
    )
    .filter(|item| !item.is_whitespace())
    .map(|item| {
        let import_tree = item
            .content()
            .and_then(NodeOrToken::into_node)
            .and_then(ImportTree::cast);
        (item, import_tree)
    })
    .collect::<Vec<_>>();

    parse_end(&mut syntax)?;

    items.sort_by(|(_, tree_a), (_, tree_b)| {
        let tree_a = tree_a.as_ref().map(CmpImportTree);
        let tree_b = tree_b.as_ref().map(CmpImportTree);
        tree_a.partial_cmp(&tree_b).expect(
            "There should not be two ImportCollections immediately within an ImportCollection.",
        )
    });

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();

    let mut group = MultilineGroup::new_before_requests(&mut formatted);
    group.push_sc(sc!("{"));

    group.start_indent_before_requests();
    group.grouped_possible_newline();
    group.request(Request::discourage(RequestItem::EmptyLine));
    group.request(Request::discourage(RequestItem::Space));

    for (position, (item, _)) in items.iter().with_position() {
        group.extend(gen_node_with_trivia(options, item)?);
        if item.has_content() {
            group.request(Request::discourage(RequestItem::Space));
            if !position.is_last && !position.is_exactly_one() {
                group.push_sc(sc!(","));
                group.grouped_newline_or_space();
            }
        }
    }

    group.finish_indent_before_requests();
    group.request(Request::discourage(RequestItem::Space));
    group.grouped_possible_newline();

    group.push_sc(sc!("}"));

    group.end_before_requests();

    Ok(formatted)
}

pub(crate) fn gen_import_statement(
    options: &FormattingOptions,
    node: &ast::ImportStatement,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(node.syntax());
    let item_visibility =
        parse_node_with(&mut syntax, NoTrivia).only_if_kind(SyntaxKind::Visibility, &mut syntax);
    let item_import_token =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(ast::SyntaxKind::Import)?;

    let item_package_relative = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ImportPackageRelative, &mut syntax);
    let item_super_relative = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::ImportSuperRelative, &mut syntax);
    let item_entity =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_ast_node::<ast::ImportTree>()?;

    parse_node_with(&mut syntax, NoTrivia).expect_kind(ast::SyntaxKind::Semicolon)?;
    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    if let Some(item_visibility) = item_visibility {
        formatted.extend(gen_node_with_trivia(options, &item_visibility)?);
        formatted.request(Request::expect(RequestItem::Space));
    }
    formatted.extend(gen_node_with_trivia(options, &item_import_token)?);
    formatted.request(Request::expect(RequestItem::Space));

    if let Some(package_relative) = item_package_relative {
        formatted.extend(gen_node_with_trivia(options, &package_relative)?);
    }
    if let Some(super_relative) = item_super_relative {
        formatted.extend(gen_node_with_trivia(options, &super_relative)?);
    }
    formatted.extend(gen_node_with_trivia(options, &item_entity)?);

    if statement_needs_semicolon_policy(node.syntax()) {
        formatted.request(Request::discourage(RequestItem::Space));
        formatted.push_sc(sc!(";"));
    }

    Ok(formatted)
}

#[cfg(test)]
mod tests {
    use crate::test_util::assert_out_of_scope;

    #[test]
    pub(crate) fn immediately_nested_import_collections_dont_parse() {
        // The logic for sorting imports relies on this not parsing.
        assert_out_of_scope(
            "
            import a::{{a::a, b::b}, {c::c, d::d}};
            ",
            "ImportCollections immediately within ImportCollections are not supported.",
        );

        assert_out_of_scope(
            "
            import a::{{b}, {c}};
            ",
            "ImportCollections immediately within ImportCollections are not supported.",
        );
    }
}

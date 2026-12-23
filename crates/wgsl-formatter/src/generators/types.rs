use dprint_core::formatting::PrintItems;
use itertools::Itertools as _;
use syntax::{AstNode as _, SyntaxKind, ast};

use crate::{
    FormattingOptions,
    ast_parse::{
        DiscardBlankspace, DiscardComma, DiscardTemplateDelimiters, NoTrivia, StopAtNewline,
        Succeeding, parse_end, parse_many_nodes_with, parse_node_with, syntax_iter,
    },
    context_policies,
    generators::node::{
        gen_node_content, gen_node_preceding_trivia, gen_node_succeeding_trivia,
        gen_node_with_trivia,
    },
    multiline_group::MultilineGroup,
    print_item_buffer::{
        PrintItemBuffer,
        spacing_request::{Request, RequestItem},
        string_container::sc,
    },
    reporting::FormatDocumentResult,
};

pub(crate) fn gen_type_specifier(
    options: &FormattingOptions,
    type_specifier: &ast::TypeSpecifier,
) -> FormatDocumentResult<PrintItemBuffer> {
    // ==== Parse ====
    let mut syntax = syntax_iter(type_specifier.syntax());

    let item_path =
        parse_node_with(&mut syntax, DiscardBlankspace).expect_kind(SyntaxKind::Path)?;

    let item_template = parse_node_with(&mut syntax, DiscardBlankspace)
        .only_if_kind(SyntaxKind::TemplateList, &mut syntax);

    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();
    formatted.extend(gen_node_with_trivia(options, &item_path)?);
    if let Some(template) = item_template {
        formatted.extend(gen_node_with_trivia(options, &template)?);
    }
    Ok(formatted)
}

pub(crate) fn gen_template_list(
    options: &FormattingOptions,
    template_list: &ast::TemplateList,
) -> FormatDocumentResult<PrintItemBuffer> {
    let must_be_oneline =
        context_policies::template_must_be_one_line_policy(template_list.syntax());

    // ==== Parse ====
    let mut syntax = syntax_iter(template_list.syntax());
    parse_node_with(&mut syntax, NoTrivia).expect_kind(SyntaxKind::TemplateStart)?;

    let item_arguments = parse_many_nodes_with(
        &mut syntax,
        (
            Succeeding(StopAtNewline),
            DiscardBlankspace,
            DiscardComma,
            DiscardTemplateDelimiters,
        ),
    )
    .filter(|node| !node.is_whitespace())
    .map(|node| node.expect_ast_node_optional::<ast::Expression>())
    .collect::<Result<Vec<_>, _>>()?;

    parse_end(&mut syntax)?;

    // ==== Format ====
    let mut formatted = PrintItemBuffer::default();

    let mut multiline_group = MultilineGroup::new_before_requests(&mut formatted);
    multiline_group.push_sc(sc!("<"));
    multiline_group.request(Request::discourage(RequestItem::Space));

    // If its blank we do not give the formatter the option to break within the <>
    if !item_arguments.is_empty() {
        multiline_group.start_indent_before_requests();

        if !must_be_oneline {
            // Really discourage a newline here - but break into newlines if we are multiline anyways.
            // This keeps single-argument templates as one line. We could simply not offer a newline,
            // but then a long chain of one-arg templates would overflow
            multiline_group.start_new_line_group_before_requests();
            multiline_group.grouped_newline_or_space();
            multiline_group.finish_new_line_group_after_requests();
        }

        for (position, item) in item_arguments.into_iter().with_position() {
            if !position.is_first && !position.is_exactly_one() {
                if must_be_oneline {
                    multiline_group.request(Request::expect(RequestItem::Space));
                } else {
                    multiline_group.grouped_newline_or_space();
                }
            }

            multiline_group.extend(gen_node_preceding_trivia(options, &item)?);
            if item.has_content() {
                multiline_group.extend(gen_node_content(options, &item)?);
                multiline_group.request(Request::discourage(RequestItem::Space));
                if position.is_last || position.is_exactly_one() {
                    multiline_group.extend_if_multi_line({
                        let mut pi = PrintItems::default();
                        pi.push_sc(sc!(","));
                        pi
                    });
                } else {
                    multiline_group.push_sc(sc!(","));
                }
            }
            multiline_group.extend(gen_node_succeeding_trivia(options, &item)?);
        }

        multiline_group.request(Request::discourage(RequestItem::Space));
        multiline_group.finish_indent_before_requests();
        if !must_be_oneline {
            multiline_group.grouped_possible_newline();
        }
    }
    multiline_group.push_sc(sc!(">"));
    multiline_group.end_before_requests();

    Ok(formatted)
}

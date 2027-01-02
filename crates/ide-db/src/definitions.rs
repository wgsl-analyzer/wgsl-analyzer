use std::borrow::Cow;

use arrayvec::ArrayVec;
use base_db::EditionedFileId;
use either::Either;
use hir::{
    Field, Function, GlobalConstant, GlobalVariable, Local, ModPath, Module, ModuleDefinition,
    Name, Override, ResolveKind, Resolver, Semantics, Struct, TypeAlias,
};
use stdx::{format_to, impl_from};
use syntax::{AstNode as _, SyntaxKind, SyntaxNode, SyntaxToken, ast, match_ast};

use crate::RootDatabase;

// FIXME: a more precise name would probably be `Symbol`?
// FIXME: after implementing intern and using a different `Name`, this should be Copy
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum Definition {
    // Package(Package),
    Module(Module),
    Local(Local),
    Field(Field),
    // Function(Function),
    // GlobalVariable(GlobalVariable),
    // GlobalConstant(GlobalConstant),
    // Override(Override),
    // Struct(Struct),
    // TypeAlias(TypeAlias),
    // GlobalAssertStatement(GlobalAssertStatement),
    ModuleDefinition(ModuleDefinition),
    BuiltinFunction(Name),
    BuiltinType(Name),
    BuiltinTypeGenerator(Name),
    BuiltinTypeConstructor(Name),
    BuiltinEnumerant(Name),
    BuiltinDeclaration(Name),
}

impl Definition {
    // pub fn canonical_module_path(
    //     &self,
    //     db: &RootDatabase,
    // ) -> Option<impl Iterator<Item = Module>> {
    //     self.module(db)
    //         .map(|module| module.path_to_root(db).into_iter().rev())
    // }

    // pub fn package(
    //     &self,
    //     db: &RootDatabase,
    // ) -> Option<Package> {
    //     Some(match self {
    //         Definition::Module(module) => module.package(db),
    //         &Definition::Package(package) => package,
    //         _ => self.module(db)?.package(db),
    //     })
    // }

    // /// Returns the module this definition resides in.
    // ///
    // /// As such, for modules themselves this will return the parent module.
    // pub fn module(
    //     &self,
    //     db: &RootDatabase,
    // ) -> Option<Module> {
    //     let module = match self {
    //         // Definition::Package(_) => return None,
    //         Definition::Field(field) => field.parent_definition(db).module(db),
    //         Definition::Module(module) => module,
    //         // Definition::Function(it) => it.module(db),
    //         // Definition::GlobalVariable(it) => it.module(db),
    //         // Definition::GlobalConstant(it) => it.module(db),
    //         // Definition::Override(it) => it.module(db),
    //         // Definition::Struct(it) => it.module(db),
    //         // Definition::TypeAlias(it) => it.module(db),
    //         // Definition::GlobalAssertStatement(it) => it.module(db),
    //         Definition::ModuleDefinition(module_definition) => module_definition.parent(db)?,
    //         Definition::Local(local) => local.module(db),
    //         Definition::BuiltinDeclaration(_)
    //         | Definition::BuiltinEnumerant(_)
    //         | Definition::BuiltinFunction(_)
    //         | Definition::BuiltinType(_)
    //         | Definition::BuiltinTypeConstructor(_)
    //         | Definition::BuiltinTypeGenerator(_) => return None,
    //     };
    //     Some(module)
    // }
}

#[derive(Debug)]
pub enum NameOrOperator {
    Name(Definition),
    // Operator(Operator),
}

impl NameOrOperator {
    pub fn classify_node(
        semantics: &Semantics<'_, RootDatabase>,
        node: &SyntaxNode,
    ) -> Option<Self> {
        return match_ast! {
            match node {
                ast::Name(name) => name_to_definition(semantics, &name).map(NameOrOperator::Name),
                // ast::InfixExpression(infix_expression) => Operator::classify_infix(semantics, &infix_expression).map(NameOrOperator::Operator),
                // ast::IndexExpression(index_expr) => Operator::classify_index(semantics, &index_expr).map(NameOrOperator::Operator),
                // ast::PrefixExpression(prefix_expr) => Operator::classify_prefix(semantics, &prefix_expr).map(NameOrOperator::Operator),
                _ => None,
            }
        };

        fn name_to_definition(
            semantics: &Semantics<'_, RootDatabase>,
            name: &ast::Name,
        ) -> Option<Definition> {
            let parent = name.syntax().parent()?;
            match_ast! {
                match parent {
                    // ast::Item(item) => classify_item(semantics, item),
                    _ => None,
                }
            }
        }

        // fn classify_item(
        //     semantics: &Semantics<'_, RootDatabase>,
        //     item: ast::Item,
        // ) -> Option<Definition> {
        //     Module { file_id: todo!() }.definitions(semantics.db).iter().find(|module_def| module_def.)
        //     let definition = match item {
        //         ast::Item::ConstantDeclaration(declaration) => {
        //             // todo local constants already handled by Definition::Local?
        //             Definition::ModuleDefinition(ModuleDefinition::GlobalConstant())
        //         },
        //         ast::Item::FunctionDeclaration(declaration) => {
        //             Definition::ModuleDefinition(ModuleDefinition::Function(semantics.re))
        //         },
        //         ast::Item::OverrideDeclaration(declaration) => Definition::Static(semantics.to_def(&declaration)?),
        //         ast::Item::TypeAliasDeclaration(declaration) => {
        //             Definition::ModuleDefinition(ModuleDefinition::TypeAlias(semantics.to_def(&declaration)?))
        //         },
        //         ast::Item::StructDeclaration(declaration) => {
        //             Definition::ModuleDefinition(ModuleDefinition::TypeAlias(hir::Struct(semantics to_def(&declaration)?)))
        //         },
        //         ast::Item::VariableDeclaration(declaration) => Definition::ModuleDefinition(semantics.to_def(&declaration)?),
        //         _ => return None,
        //     };
        //     Some(definition)
        // }
    }

    #[must_use]
    pub fn classify_token(
        semantics: &Semantics<'_, RootDatabase>,
        token: &SyntaxToken,
    ) -> Option<Self> {
        let parent = token.parent()?;
        Self::classify_node(semantics, &parent)
    }

    #[must_use]
    #[expect(
        clippy::unnecessary_wraps,
        reason = "TODO: collect operators into definitions?"
    )]
    pub fn definition(self) -> Option<Definition> {
        match self {
            Self::Name(name) => Some(name),
            // NameOrOperator::Operator(
            //     Operator::Prefix(item) | Operator::Infix(item) | Operator::Index(item),
            // ) => {
            //     // Definition::BuiltinOperator(item)
            //     None
            // },
        }
    }

    #[must_use]
    #[expect(
        clippy::unnecessary_wraps,
        reason = "TODO: collect operators into definitions?"
    )]
    pub fn definition_name(self) -> Option<Definition> {
        match self {
            Self::Name(name) => Some(name),
            // NameOrOperator::Operator(_) => None,
        }
    }
}

// TODO: definitions for operators
// #[derive(Debug)]
// pub enum Operator {
//     Prefix(PrefixOperator),
//     Index(IndexOperator),
//     Infix(InfixOperator),
// }

// impl Operator {
//     pub fn classify_prefix(
//         semantics: &Semantics<'_, RootDatabase>,
//         prefix_expr: &ast::PrefixExpression,
//     ) -> Option<Operator> {
//         semantics
//             .resolve_prefix_expression(prefix_expr)
//             .map(Operator::Prefix)
//     }

//     pub fn classify_index(
//         semantics: &Semantics<'_, RootDatabase>,
//         index_expr: &ast::IndexExpression,
//     ) -> Option<Operator> {
//         semantics
//             .resolve_index_expression(index_expr)
//             .map(Operator::Index)
//     }

//     pub fn classify_infix(
//         semantics: &Semantics<'_, RootDatabase>,
//         infix_expression: &ast::InfixExpression,
//     ) -> Option<Operator> {
//         semantics
//             .resolve_infix_expression(infix_expression)
//             .map(Operator::Infix)
//     }
// }

// BuiltinFunction(Name),
// BuiltinType(Name),
// BuiltinTypeGenerator(Name),
// BuiltinTypeConstructor(Name),
// BuiltinEnumerant(Name),
// BuiltinDeclaration(Name),
impl_from!(
    ModuleDefinition,
    Module,
    Field,
    Local
    for Definition
);

impl Definition {
    #[must_use]
    pub fn from_token(
        semantics: &Semantics<'_, RootDatabase>,
        file_id: EditionedFileId,
        token: &SyntaxToken,
    ) -> Option<Self> {
        let parent = token.parent()?;
        Self::from_node(semantics, file_id, &parent)
    }

    pub fn from_node(
        semantics: &Semantics<'_, RootDatabase>,
        file_id: EditionedFileId,
        node: &SyntaxNode,
    ) -> Option<Self> {
        match_ast! {
            match node {
                ast::Path(name_ref) => {
                    resolve_path(semantics, file_id, &name_ref)
                },
                ast::FieldExpression(field_expression) => {
                    resolve_field(semantics, file_id, &field_expression)
                },
                _ => {
                    tracing::warn!("attempted to go to definition {:?}", node);
                    None
                }
            }
        }
    }
}

impl From<ResolveKind> for Definition {
    fn from(value: ResolveKind) -> Self {
        match value {
            ResolveKind::Local(binding, parent) => Self::Local(Local { parent, binding }),
            ResolveKind::GlobalVariable(id) => {
                Self::ModuleDefinition(ModuleDefinition::GlobalVariable(GlobalVariable::from(id)))
            },
            ResolveKind::GlobalConstant(id) => {
                Self::ModuleDefinition(ModuleDefinition::GlobalConstant(GlobalConstant::from(id)))
            },
            ResolveKind::Override(id) => {
                Self::ModuleDefinition(ModuleDefinition::Override(Override::from(id)))
            },
            ResolveKind::Struct(id) => {
                Self::ModuleDefinition(ModuleDefinition::Struct(Struct::from(id)))
            },
            ResolveKind::TypeAlias(id) => {
                Self::ModuleDefinition(ModuleDefinition::TypeAlias(TypeAlias::from(id)))
            },
            ResolveKind::Function(id) => {
                Self::ModuleDefinition(ModuleDefinition::Function(Function::from(id)))
            },
            ResolveKind::BuiltinFunction(name) => Self::BuiltinFunction(name),
            ResolveKind::BuiltinType(name) => Self::BuiltinType(name),
            ResolveKind::BuiltinTypeGenerator(name) => Self::BuiltinTypeGenerator(name),
            ResolveKind::BuiltinTypeConstructor(name) => Self::BuiltinTypeConstructor(name),
            ResolveKind::BuiltinEnumerant(name) => Self::BuiltinEnumerant(name),
            ResolveKind::BuiltinDeclaration(name) => Self::BuiltinDeclaration(name),
        }
    }
}

fn resolve_path(
    semantics: &Semantics<'_, RootDatabase>,
    file_id: EditionedFileId,
    path: &ast::Path,
) -> Option<Definition> {
    let parent = path.syntax().parent()?;

    if ast::IdentExpression::can_cast(parent.kind()) || ast::TypeSpecifier::can_cast(parent.kind())
    {
        semantics
            .resolver(file_id, path.syntax())
            .resolve_path(semantics.db, &hir::Path(ModPath::from_src(path)))
            .ok()
            .map(Definition::from)
    } else if let Some(expression) = ast::FieldExpression::cast(parent) {
        resolve_field(semantics, file_id, &expression)
    } else {
        None
    }
}

fn resolve_field(
    semantics: &Semantics<'_, RootDatabase>,
    file_id: EditionedFileId,
    field_expression: &ast::FieldExpression,
) -> Option<Definition> {
    let field = semantics
        .analyze(field_expression.syntax(), file_id)
        .unwrap()
        .resolve_field(field_expression)?;
    Some(Definition::Field(field))
}

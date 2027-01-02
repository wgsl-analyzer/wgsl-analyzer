use base_db::{
    EditionedFileId, Package, SourceDatabase, builtin_package, file_package, input::PackageId,
};
use triomphe::Arc;
use wgsl_types::syntax::{AccessMode, AddressSpace};

use crate::{
    body::{
        BindingId,
        scope::{ExprScopes, ScopeId},
    },
    db::{
        FunctionId, GlobalConstantId, GlobalVariableId, ModuleDefinitionId, OverrideId, StructId,
        TypeAliasId,
    },
    expression::ExpressionId,
    expression_store::path::Path,
    item_scope::ItemScope,
    item_tree::Name,
    mod_path::{AbsoluteModPath, PathKind},
    name_resolution::resolve_module,
    type_specifier::TypeSpecifierId,
    visibility::Visibility,
};

#[derive(Clone, Debug)]
pub enum Scope<'db> {
    /// Local bindings. Expression scopes point at their parent expression scopes, thus only the innermost scope needs to be added to the resolver.
    Function(FunctionScope<'db>),
    /// The items inside a module.
    Module(ModuleScope),
    /// Predeclared WGSL items.
    Builtin,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VariableOrValueDeclaration {
    Let(Option<TypeSpecifierId>, Option<ExpressionId>),
    Variable(
        Option<TypeSpecifierId>,
        Option<ExpressionId>,
        AddressSpace,
        AccessMode,
    ),
}

#[derive(Clone, Debug)]
pub struct FunctionScope<'db> {
    owner: FunctionId,
    expression_scopes: &'db ExprScopes,
    scope_id: ScopeId,
}

#[derive(Clone, Debug)]
pub struct ModuleScope {
    module_info: Arc<ItemScope>,
    file_id: EditionedFileId,
}

#[derive(Debug)]
pub enum ResolveKind {
    Local(BindingId, FunctionId),
    Struct(StructId),
    TypeAlias(TypeAliasId),
    GlobalVariable(GlobalVariableId),
    GlobalConstant(GlobalConstantId),
    Override(OverrideId),
    Function(FunctionId),
    BuiltinFunction(Name),
    BuiltinType(Name),
    BuiltinTypeGenerator(Name),
    BuiltinTypeConstructor(Name),
    BuiltinEnumerant(Name),
    BuiltinDeclaration(Name),
}

impl TryFrom<ModuleDefinitionId> for ResolveKind {
    type Error = ();

    fn try_from(value: ModuleDefinitionId) -> Result<Self, ()> {
        Ok(match value {
            ModuleDefinitionId::Function(id) => Self::Function(id),
            ModuleDefinitionId::GlobalVariable(id) => Self::GlobalVariable(id),
            ModuleDefinitionId::GlobalConstant(id) => Self::GlobalConstant(id),
            ModuleDefinitionId::GlobalAssertStatement(_) => return Err(()),
            ModuleDefinitionId::Override(id) => Self::Override(id),
            ModuleDefinitionId::Struct(id) => Self::Struct(id),
            ModuleDefinitionId::TypeAlias(id) => Self::TypeAlias(id),
        })
    }
}

pub enum ScopeDef {
    Local(BindingId),
    ModuleDefinition(ModuleDefinitionId),
    BuiltIn(BuiltInKind),
    Module,
}

pub enum BuiltInKind {
    Alias(Name),
    Constructor(Name),
    Declaration(Name),
    Enumerant(Name),
    Function(Name),
    Struct(Name),
    TypeGenerator(Name),
    Type(Name),
}

// pub fn resolver_for_scope(
//     db: &dyn SourceDatabase,
//     owner: impl Into<ExpressionStoreOwnerId>,
//     scope_id: Option<ScopeId>,
// ) -> Resolver<'_> {
//     let store_owner = owner.into();
//     let resolver = match store_owner {
//         ExpressionStoreOwnerId::Signature(module_definition_id) => module_definition_id.resolver(db),
//         ExpressionStoreOwnerId::Body(definition_with_body_id) => definition_with_body_id.resolver(db),
//     }
//     let scopes = match store_owner {
//         ExpressionStoreOwnerId::Signature(module_definition_id) => todo!(),
//         ExpressionStoreOwnerId::Body(definition_with_body_id) => ExprScopes::of(db, definition_with_body_id),
//     };
//     resolver_for_scope_(db, scopes, scope_id, resolver, store_owner)
// }

// fn resolver_for_scope_<'db>(
//     db: &'db dyn SourceDatabase,
//     scopes: &'db ExprScopes,
//     scope_id: Option<ScopeId>,
//     mut r: Resolver<'db>,
//     owner: ExpressionStoreOwnerId,
// ) -> Resolver<'db> {
//     let scope_chain = scopes.scope_chain(scope_id).collect::<Vec<_>>();
//     r.scopes.reserve(scope_chain.len());

//     for scope in scope_chain.into_iter().rev() {
//         if let Some(block) = scopes.block(scope) {
//             let def_map = block_def_map(db, block);
//             let local_def_map = block.module(db).only_local_def_map(db);
//             // Using `DefMap::ROOT` is okay here since inside modules other than the root,
//             // there can't directly be expressions.
//             r = r.push_block_scope(def_map, local_def_map, def_map.root);
//             // FIXME: This adds as many module scopes as there are blocks, but resolving in each
//             // already traverses all parents, so this is O(n²). I think we could only store the
//             // innermost module scope instead?
//         }
//         r = r.push_expr_scope(owner, scopes, scope);
//     }
//     r
// }

#[derive(Clone, Debug)]
pub struct Resolver<'db> {
    file_id: EditionedFileId,
    scopes: Vec<Scope<'db>>,
}

impl<'db> Resolver<'db> {
    #[must_use]
    pub fn builtin(file_id: EditionedFileId) -> Self {
        Self {
            file_id,
            scopes: vec![Scope::Builtin],
        }
    }

    #[must_use]
    pub fn module(
        db: &'db dyn SourceDatabase,
        file_id: EditionedFileId,
    ) -> Self {
        let mut scopes = Vec::with_capacity(3);
        scopes.push(Scope::Builtin);

        #[expect(
            clippy::missing_panics_doc,
            reason = "The builtin module is always present and should not cause panics"
        )]
        if let Some(package) = builtin_package(db) {
            let root_file_id = resolve_module(db, package, &[])
                .expect("Builtin package should have a root module");
            let module_info = ItemScope::of(db, root_file_id);
            scopes.push(Scope::Module(ModuleScope {
                module_info,
                file_id: root_file_id,
            }));
        }

        let module_info = ItemScope::of(db, file_id);
        scopes.push(Scope::Module(ModuleScope {
            module_info,
            file_id,
        }));

        Self { file_id, scopes }
    }

    #[must_use]
    pub fn push_scope(
        mut self,
        scope: Scope<'db>,
    ) -> Self {
        self.scopes.push(scope);
        self
    }

    #[must_use]
    pub fn push_expression_scope(
        mut self,
        owner: FunctionId,
        expression_scopes: &'db ExprScopes,
        scope_id: ScopeId,
    ) -> Self {
        self.scopes.push(Scope::Function(FunctionScope {
            owner,
            expression_scopes,
            scope_id,
        }));
        self
    }

    pub fn scopes(&self) -> impl Iterator<Item = &Scope<'db>> {
        self.scopes.iter().rev()
    }

    #[must_use]
    pub fn body_owner(&self) -> Option<FunctionId> {
        self.scopes().find_map(|scope| match scope {
            Scope::Function(scope) => Some(scope.owner),
            Scope::Module(_) | Scope::Builtin => None,
        })
    }

    #[must_use]
    pub const fn file_id(&self) -> EditionedFileId {
        self.file_id
    }

    /// Calls the passed closure `callback` on all names in scope.
    pub fn process_all_names<Callback>(
        &self,
        mut callback: Callback,
    ) where
        Callback: FnMut(&Name, ScopeDef),
    {
        self.scopes().for_each(|scope| match scope {
            Scope::Function(expression_scope) => {
                expression_scope
                    .expression_scopes
                    .scope_chain(Some(expression_scope.scope_id))
                    .for_each(|id| {
                        let data = &expression_scope.expression_scopes[id];
                        data.entries.iter().for_each(|entry| {
                            callback(&entry.name, ScopeDef::Local(entry.binding));
                        });
                    });
            },
            Scope::Module(scope) => {
                scope.module_info.items.iter().for_each(|(name, item)| {
                    callback(name, ScopeDef::ModuleDefinition(item.definition));
                });
                scope
                    .module_info
                    .import_paths
                    .iter()
                    .for_each(|(name, _item)| {
                        callback(name, ScopeDef::Module);
                    });
            },
            Scope::Builtin => {
                // Aliases are in the wgsl_std crate, so we don't need to add them here.
                for name in wgsl_types::idents::BUILTIN_CONSTRUCTOR_NAMES {
                    callback(
                        &(*name).into(),
                        ScopeDef::BuiltIn(BuiltInKind::Constructor((*name).into())),
                    );
                }
                for name in wgsl_types::idents::BUILTIN_DECLARATION_NAMES {
                    callback(
                        &(*name).into(),
                        ScopeDef::BuiltIn(BuiltInKind::Declaration((*name).into())),
                    );
                }
                for name in wgsl_types::idents::BUILTIN_ENUMERANT_NAMES {
                    callback(
                        &(*name).into(),
                        ScopeDef::BuiltIn(BuiltInKind::Enumerant((*name).into())),
                    );
                }
                for name in wgsl_types::idents::BUILTIN_FUNCTION_NAMES {
                    callback(
                        &(*name).into(),
                        ScopeDef::BuiltIn(BuiltInKind::Function((*name).into())),
                    );
                }
                // builtin struct names are "unmentionable" in user source code and
                // never need to be processed by name or completed.
                // for name in wgsl_types::idents::BUILTIN_STRUCT_NAMES {
                //     callback(&(*name).into(), ScopeDef::BuiltIn(BuiltInKind::Struct((*name).into())));
                // }
                for name in wgsl_types::idents::BUILTIN_TYPE_GENERATOR_NAMES {
                    callback(
                        &(*name).into(),
                        ScopeDef::BuiltIn(BuiltInKind::TypeGenerator((*name).into())),
                    );
                }
                for name in wgsl_types::idents::BUILTIN_TYPE_NAMES
                    .iter()
                    .filter(|type_name| !type_name.starts_with("__"))
                {
                    callback(
                        &(*name).into(),
                        ScopeDef::BuiltIn(BuiltInKind::Type((*name).into())),
                    );
                }
            },
        });
    }

    /// Resolve an *inline* path. Import statements are already resolved.
    /// Corresponds to `resolve_path_in_type_ns` in rust-analyzer.
    ///
    /// TODO: refactor into `DefMap`
    /// See `rust-analyzer::hir-def::nameres::path_resolution::resolve_path_fp_with_macro_single`.
    pub fn resolve_path(
        &self,
        db: &dyn SourceDatabase,
        path: &Path,
    ) -> Result<ResolveKind, ResolutionDiagnostic> {
        let path = path.mod_path();
        if path.is_empty() {
            return Err(ResolutionDiagnostic::MissingName);
        }
        match path.kind() {
            PathKind::Plain if path.len() == 1 => self.resolve_name(db, &path.segments()[0]),
            PathKind::Plain => {
                let dependency_name = &path.segments()[0];
                // The first segment is either an import or a package name
                let item_scope = ItemScope::of(db, self.file_id);
                if let Some(module_import) = item_scope.import_paths.get(dependency_name) {
                    let mut absolute_path = module_import.path.clone();
                    for segment in &path.segments()[1..] {
                        absolute_path.push_segment(segment.clone());
                    }

                    resolve_path_to_item(db, module_import.package, absolute_path.segments())
                } else {
                    let package = file_package(db, self.file_id.file_id(db))
                        .ok_or(ResolutionDiagnostic::DetachedFile)?;

                    let resolved_dependency = package
                        .data(db)
                        .dependencies
                        .iter()
                        .find(|dep| dep.name.as_str() == dependency_name.as_str())
                        .ok_or(ResolutionDiagnostic::UnresolvedPackage {
                            name: dependency_name.clone(),
                        })?;

                    let dependency_package = resolved_dependency.package(db);

                    resolve_path_to_item(db, dependency_package, &path.segments()[1..])
                }
            },
            PathKind::Super(levels) => {
                let package = file_package(db, self.file_id.file_id(db))
                    .ok_or(ResolutionDiagnostic::DetachedFile)?;

                let mut mod_path = AbsoluteModPath::for_file(db, package, self.file_id)
                    .ok_or(ResolutionDiagnostic::DetachedFile)?;

                for _ in 0..levels {
                    if mod_path.pop_segment().is_none() {
                        return Err(ResolutionDiagnostic::TooManySupers);
                    }
                }

                for segment in path.segments() {
                    mod_path.push_segment(segment.clone());
                }

                resolve_path_to_item(db, package, mod_path.segments())
            },
            PathKind::Package => {
                let package = file_package(db, self.file_id.file_id(db))
                    .ok_or(ResolutionDiagnostic::DetachedFile)?;
                resolve_path_to_item(db, package, path.segments())
            },
        }
    }

    fn resolve_name(
        &self,
        db: &dyn SourceDatabase,
        name: &Name,
    ) -> Result<ResolveKind, ResolutionDiagnostic> {
        self.scopes()
            .find_map(|scope| match scope {
                Scope::Function(scope) => {
                    let entry = scope
                        .expression_scopes
                        .resolve_name_in_scope(scope.scope_id, name)?;
                    Some(ResolveKind::Local(entry.binding, scope.owner))
                },
                Scope::Module(scope) => {
                    let item = scope.module_info.items.get(name)?;
                    ResolveKind::try_from(item.definition).ok()
                },
                Scope::Builtin => {
                    if wgsl_types::idents::BUILTIN_FUNCTION_NAMES.contains(&name.as_str()) {
                        Some(ResolveKind::BuiltinFunction(name.clone()))
                    } else if wgsl_types::idents::BUILTIN_TYPE_NAMES.contains(&name.as_str()) {
                        Some(ResolveKind::BuiltinType(name.clone()))
                    } else if wgsl_types::idents::BUILTIN_TYPE_GENERATOR_NAMES
                        .contains(&name.as_str())
                    {
                        Some(ResolveKind::BuiltinTypeGenerator(name.clone()))
                    } else if wgsl_types::idents::BUILTIN_CONSTRUCTOR_NAMES.contains(&name.as_str())
                    {
                        Some(ResolveKind::BuiltinTypeConstructor(name.clone()))
                    } else if wgsl_types::idents::BUILTIN_ENUMERANT_NAMES.contains(&name.as_str()) {
                        Some(ResolveKind::BuiltinEnumerant(name.clone()))
                    } else if wgsl_types::idents::BUILTIN_DECLARATION_NAMES.contains(&name.as_str())
                    {
                        Some(ResolveKind::BuiltinDeclaration(name.clone()))
                    } else {
                        None
                    }
                },
            })
            .ok_or(ResolutionDiagnostic::UnresolvedName { name: name.clone() })
    }
}

fn resolve_path_to_item(
    db: &dyn SourceDatabase,
    package: Package,
    segments: &[Name],
) -> Result<ResolveKind, ResolutionDiagnostic> {
    let [mod_path_segments @ .., name] = segments else {
        return Err(ResolutionDiagnostic::MissingName);
    };

    let Some(file_id) = resolve_module(db, package, mod_path_segments) else {
        return Err(ResolutionDiagnostic::UnresolvedFile {
            package: package.package_id(db),
            path: AbsoluteModPath::from_segments(mod_path_segments),
        });
    };

    let item_scope = ItemScope::of(db, file_id);
    let Some(item) = item_scope.items.get(name) else {
        return Err(ResolutionDiagnostic::UnresolvedItem {
            file_id,
            name: name.clone(),
        });
    };
    if item.visibility == Visibility::File {
        // TODO: allow importing from self, see https://github.com/wgsl-analyzer/wgsl-analyzer/issues/1192
        return Err(ResolutionDiagnostic::PrivateItem {
            name: name.clone(),
            visibility: item.visibility,
        });
    }

    Ok(ResolveKind::try_from(item.definition)
        .expect("Item scope may only contain items that can be resolved"))
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ResolutionDiagnostic {
    /// Cannot resolve a name in the current file.
    UnresolvedName {
        name: Name,
    },
    UnresolvedFile {
        package: PackageId,
        path: AbsoluteModPath,
    },
    UnresolvedPackage {
        name: Name,
    },
    /// Cannot resolve a name in a different file.
    UnresolvedItem {
        file_id: EditionedFileId,
        name: Name,
    },
    PrivateItem {
        name: Name,
        visibility: Visibility,
    },
    TooManySupers,
    /// Cannot resolve an import statement because the current file is not a part of a package.
    DetachedFile,
    MissingName,
    UnsupportedBuiltin {
        name: Name,
    },
}

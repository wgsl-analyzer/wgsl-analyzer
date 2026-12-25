use std::fmt::Write as _;

use base_db::{EditionedFileId, Package, SourceDatabase};
use rustc_hash::FxHashMap;
use triomphe::Arc;

use crate::{
    db::{ImportId, ModuleDefinitionId},
    item_tree::Name,
    mod_path::AbsoluteModPath,
    name_resolution::{DefDiagnostic, DefDiagnosticKind, collect_module},
    visibility::Visibility,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModuleItem {
    pub definition: ModuleDefinitionId,
    pub visibility: Visibility,
    pub import: Option<ImportId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModuleImportPath {
    pub package: Package,
    pub path: AbsoluteModPath,
    pub import: ImportId,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ItemScope {
    /// An import statement results in one or more import paths being brought into scope.
    /// They live in a different namespace from other items.
    ///
    /// We wait before resolving their modules,
    /// since it's valid for them to not resolve to any module at all.
    ///
    /// For example
    /// ```wesl
    /// import package::foo;
    /// const a = foo::bar::baz;
    /// ```
    pub import_paths: FxHashMap<Name, ModuleImportPath>,

    /// Items visible in this scope. Includes both declarations and imported items.
    pub items: FxHashMap<Name, ModuleItem>,

    /// The items "defined" in the module, including const assertions.
    pub definitions: Vec<ModuleDefinitionId>,

    /// The diagnostics that need to be emitted for this module.
    pub diagnostics: Vec<DefDiagnostic>,
}

#[salsa::tracked]
impl ItemScope {
    #[salsa::tracked(returns(clone))]
    pub fn of(
        db: &dyn SourceDatabase,
        file_id: EditionedFileId,
    ) -> Arc<ItemScope> {
        Arc::new(collect_module(db, file_id))
    }
}

impl ItemScope {
    /// Pushes a named item and returns the old value if there is one.
    #[must_use]
    pub(crate) fn push_item(
        &mut self,
        name: Name,
        definition: ModuleItem,
    ) -> Option<ModuleItem> {
        self.items.insert(name, definition)
    }

    /// Pushes an item and returns the old value if there is one.
    pub(crate) fn push_definition(
        &mut self,
        definition: ModuleDefinitionId,
    ) {
        self.definitions.push(definition);
    }

    /// Pushes an import path and returns the old value if there is one.
    #[must_use]
    pub(crate) fn push_import_path(
        &mut self,
        name: Name,
        definition: ModuleImportPath,
    ) -> Option<ModuleImportPath> {
        self.import_paths.insert(name, definition)
    }

    pub(crate) fn push_diagnostic(
        &mut self,
        diagnostic: DefDiagnostic,
    ) {
        self.diagnostics.push(diagnostic);
    }

    /// Get a name from current module scope.
    #[must_use]
    pub fn get(
        &self,
        name: &Name,
    ) -> Option<ModuleItem> {
        self.items.get(name).copied()
    }

    pub(crate) fn dump(
        &self,
        buffer: &mut String,
    ) {
        let mut import_paths: Vec<_> = self.import_paths.iter().collect();
        import_paths.sort_by_key(|(name, _)| *name);
        for (name, _) in import_paths {
            writeln!(buffer, "- path {} (import)", name.as_str());
        }

        let mut entries: Vec<_> = self.items.iter().collect();
        entries.sort_by_key(|(name, _)| *name);

        for (name, value) in entries {
            let r#type = match value.definition {
                ModuleDefinitionId::Function(_) => "fn",
                ModuleDefinitionId::GlobalVariable(_) => "var",
                ModuleDefinitionId::GlobalConstant(_) => "const",
                ModuleDefinitionId::GlobalAssertStatement(_) => "const_assert",
                ModuleDefinitionId::Override(_) => "override",
                ModuleDefinitionId::Struct(_) => "struct",
                ModuleDefinitionId::TypeAlias(_) => "alias",
            };
            let description = if value.import.is_some() {
                " (import)"
            } else {
                ""
            };
            writeln!(buffer, "- {type} {}{description}", name.as_str());
        }

        for diagnostic in &self.diagnostics {
            buffer.push_str("error: ");
            match &diagnostic.kind {
                DefDiagnosticKind::UnnamedImport { id: _ } => {
                    writeln!(buffer, "import without a name")
                },
                DefDiagnosticKind::UnresolvedPackage { name, id: _ } => {
                    writeln!(buffer, "unresolved package {}", name.as_str())
                },
                DefDiagnosticKind::UnresolvedImport { name, id: _ } => {
                    writeln!(
                        buffer,
                        "import resolved to neither a module nor an item: {}",
                        name.as_str()
                    )
                },
                DefDiagnosticKind::TooManySupers { id: _ } => writeln!(buffer, "too many supers"),
                DefDiagnosticKind::DetachedFile { id: _ } => writeln!(buffer, "detached file"),
                DefDiagnosticKind::NameConflict { previous, item: _ } => {
                    writeln!(buffer, "name conflict for {}", previous.as_str())
                },
            };
        }
    }

    pub(crate) fn shrink_to_fit(&mut self) {
        // Exhaustive match to require handling new fields.
        let Self {
            import_paths,
            items,
            definitions,
            diagnostics,
        } = self;
        import_paths.shrink_to_fit();
        items.shrink_to_fit();
        definitions.shrink_to_fit();
        diagnostics.shrink_to_fit();
    }
}

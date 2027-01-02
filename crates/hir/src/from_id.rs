//! Utility module for converting between `hir_def` ids and `code_model` wrappers.
//!
//! It's unclear if we need this long-term, but it's definitely useful while we
//! are splitting the hir.

use hir_def::ModuleDefinitionId;
use stdx::impl_from;

use crate::ModuleDefinition;

macro_rules! from_id {
    ($(($id:path, $ty:path)),* $(,)?) => {$(
        impl From<$id> for $ty {
            fn from(id: $id) -> $ty {
                $ty { id }
            }
        }
        impl From<$ty> for $id {
            fn from(ty: $ty) -> $id {
                ty.id
            }
        }
    )*}
}

from_id![
    // (base_db::Package, crate::Package),
    // (hir_def::ModuleId, crate::Module),
    (hir_def::StructId, crate::Struct),
    (hir_def::TypeAliasId, crate::TypeAlias),
    (hir_def::OverrideId, crate::Override),
    (hir_def::GlobalConstantId, crate::GlobalConstant),
    (hir_def::FunctionId, crate::Function),
    (hir_def::GlobalVariableId, crate::GlobalVariable),
    (
        hir_def::GlobalAssertStatementId,
        crate::GlobalAssertStatement
    ),
];

impl_from!(
    ModuleDefinitionId {
        Function => Function,
        GlobalVariable => GlobalVariable,
        GlobalConstant => GlobalConstant,
        Override => Override,
        Struct => Struct,
        TypeAlias => TypeAlias,
        GlobalAssertStatement => GlobalAssertStatement,
    }
    for ModuleDefinition
);

impl TryFrom<ModuleDefinition> for ModuleDefinitionId {
    type Error = ();

    fn try_from(definition: ModuleDefinition) -> Result<Self, Self::Error> {
        Ok(match definition {
            ModuleDefinition::GlobalAssertStatement(definition) => {
                Self::GlobalAssertStatement(definition.into())
            },
            ModuleDefinition::Function(definition) => Self::Function(definition.into()),
            ModuleDefinition::Struct(definition) => Self::Struct(definition.into()),
            ModuleDefinition::GlobalConstant(definition) => Self::GlobalConstant(definition.into()),
            ModuleDefinition::Override(definition) => Self::Override(definition.into()),
            ModuleDefinition::TypeAlias(definition) => Self::TypeAlias(definition.into()),
            ModuleDefinition::GlobalVariable(definition) => Self::GlobalVariable(definition.into()),
        })
    }
}

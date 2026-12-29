use std::{iter, ops::Deref, range::Range};

use base_db::{Lookup as _, SourceDatabase};
use either::Either;
use la_arena::{Arena, Idx, IdxRange};
use std::ops::Index;
use syntax::{
    HasAttributes,
    ast::{self, AttributeKind},
};
use triomphe::Arc;

use crate::{
    HasSource as _, InFile,
    db::{FunctionId, GlobalVariableId, StructId},
    expression::ExpressionId,
    expression_store::{
        ExpressionSourceMap, ExpressionStore, ExpressionStoreSource, lower::ExprCollector,
    },
    item_tree::Name,
};

// TODO: Properly model the attributes (not all of them have expressions)
// https://github.com/wgsl-analyzer/wgsl-analyzer/issues/614
// For example, `@builtin(position)`, `@compute`
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Attribute {
    pub name: Name,
    pub parameters: Box<[ExpressionId]>,
}

pub type AttributeId = Idx<Attribute>;
/// Points at a list of attributes for an item (e.g., function, struct, compound statement).
///
/// Arenas do not allow for removing elements, so we can use a range.
/// Wrapper type, until `la_arena` updates to new range types, see: <https://github.com/rust-lang/rust-analyzer/issues/23895>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeList(Range<AttributeId>);

impl AttributeList {
    #[must_use]
    pub const fn new(
        start: AttributeId,
        end: AttributeId,
    ) -> Self {
        Self(Range { start, end })
    }

    pub fn iter(&self) -> impl Iterator<Item = AttributeId> {
        IdxRange::from(*self)
    }

    #[must_use]
    pub fn get_by_name<'store>(
        self,
        name: &str,
        store: &'store ExpressionStore,
    ) -> Option<(AttributeId, &'store Attribute)> {
        self.iter().find_map(|id| {
            let attribute = &store[id];
            (attribute.name.as_str() == name).then_some((id, attribute))
        })
    }
}

impl From<IdxRange<Attribute>> for AttributeList {
    fn from(range: IdxRange<Attribute>) -> Self {
        Self::new(range.start(), range.end())
    }
}

impl From<AttributeList> for IdxRange<Attribute> {
    fn from(list: AttributeList) -> Self {
        Self::new(list.0.into())
    }
}

impl Default for AttributeList {
    fn default() -> Self {
        let zero = Idx::<Attribute>::from_raw(la_arena::RawIdx::from_u32(0));
        Self::new(zero, zero)
    }
}

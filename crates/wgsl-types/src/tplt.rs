//! Built-in type-generator and function templates.

#[cfg(feature = "naga-ext")]
use crate::syntax::AccelerationStructureTag;
use crate::{
    Error,
    inst::{Instance, LiteralInstance},
    syntax::{AccessMode, AddressSpace, Enumerant, SampledType, TexelFormat},
    ty::{TextureType, Ty as _, Type},
};

/// A single template parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TpltParam {
    Type(Type),
    Instance(Instance),
    Enumerant(Enumerant),
}

type E = Error;

// ------------------------
// TYPE-GENERATOR TEMPLATES
// ------------------------

pub struct ArrayTemplate {
    n: Option<usize>,
    ty: Type,
}

impl ArrayTemplate {
    pub fn new(
        ty: Type,
        n: Option<usize>,
    ) -> Self {
        Self { n, ty }
    }

    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let (ty, n) = match tplt {
            [TpltParam::Type(ty)] => Ok((ty.clone(), None)),
            [TpltParam::Type(ty), TpltParam::Instance(n)] => Ok((ty.clone(), Some(n.clone()))),
            _ => Err(E::TemplateArgs("array")),
        }?;
        if let Some(n) = n {
            let n = match n {
                Instance::Literal(LiteralInstance::AbstractInt(n)) => (n > 0).then_some(n as usize),
                Instance::Literal(LiteralInstance::I32(n)) => (n > 0).then_some(n as usize),
                Instance::Literal(LiteralInstance::U32(n)) => (n > 0).then_some(n as usize),
                #[cfg(feature = "naga-ext")]
                Instance::Literal(LiteralInstance::I64(n)) => (n > 0).then_some(n as usize),
                #[cfg(feature = "naga-ext")]
                Instance::Literal(LiteralInstance::U64(n)) => (n > 0).then_some(n as usize),
                _ => None,
            }
            .ok_or(E::Builtin(
                "the array element count must evaluate to a `u32` or a `i32` greater than `0`",
            ))?;
            Ok(Self { n: Some(n), ty })
        } else {
            Ok(Self { n: None, ty })
        }
    }

    pub fn ty(&self) -> Type {
        Type::Array(Box::new(self.ty.clone()), self.n)
    }

    pub fn inner_ty(&self) -> Type {
        self.ty.clone()
    }

    pub fn n(&self) -> Option<usize> {
        self.n
    }
}

#[cfg(feature = "naga-ext")]
pub struct BindingArrayTemplate {
    n: Option<usize>,
    ty: Type,
}

#[cfg(feature = "naga-ext")]
impl BindingArrayTemplate {
    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let (ty, n) = match tplt {
            [TpltParam::Type(ty)] => Ok((ty.clone(), None)),
            [TpltParam::Type(ty), TpltParam::Instance(n)] => Ok((ty.clone(), Some(n.clone()))),
            _ => Err(E::TemplateArgs("binding_array")),
        }?;
        if let Some(n) = n {
            let n = match n {
                Instance::Literal(LiteralInstance::AbstractInt(n)) => (n > 0).then_some(n as usize),
                Instance::Literal(LiteralInstance::I32(n)) => (n > 0).then_some(n as usize),
                Instance::Literal(LiteralInstance::U32(n)) => (n > 0).then_some(n as usize),
                Instance::Literal(LiteralInstance::I64(n)) => (n > 0).then_some(n as usize),
                Instance::Literal(LiteralInstance::U64(n)) => (n > 0).then_some(n as usize),
                _ => None,
            }
            .ok_or(E::Builtin(
                "the binding_array element count must evaluate to a `u32` or a `i32` greater than `0`",
            ))?;
            Ok(Self { n: Some(n), ty })
        } else {
            Ok(Self { n: None, ty })
        }
    }

    pub fn ty(&self) -> Type {
        Type::BindingArray(Box::new(self.ty.clone()), self.n)
    }

    pub fn inner_ty(&self) -> Type {
        self.ty.clone()
    }

    pub fn n(&self) -> Option<usize> {
        self.n
    }
}

pub struct VecTemplate {
    ty: Type,
}

impl VecTemplate {
    pub fn new_unchecked(ty: Type) -> Self {
        Self { ty }
    }

    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let ty = match tplt {
            [TpltParam::Type(ty)] => Ok(ty.clone()),
            _ => Err(E::TemplateArgs("vector")),
        }?;
        if ty.is_scalar() && ty.is_concrete() {
            Ok(Self { ty })
        } else {
            Err(Error::Builtin("vector template type must be a scalar"))
        }
    }

    pub fn ty(
        &self,
        n: u8,
    ) -> Type {
        Type::Vec(n, self.ty.clone().into())
    }

    pub fn inner_ty(&self) -> &Type {
        &self.ty
    }
}

pub struct MatTemplate {
    ty: Type,
}

impl MatTemplate {
    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let ty = match tplt {
            [TpltParam::Type(ty)] => Ok(ty.clone()),
            _ => Err(E::TemplateArgs("matrix")),
        }?;
        if ty.is_float() {
            Ok(Self { ty })
        } else {
            Err(Error::Builtin("matrix template type must be f32 or f16"))
        }
    }

    pub fn ty(
        &self,
        c: u8,
        r: u8,
    ) -> Type {
        Type::Mat(c, r, self.ty.clone().into())
    }

    pub fn inner_ty(&self) -> &Type {
        &self.ty
    }
}

pub struct PtrTemplate {
    pub space: AddressSpace,
    pub ty: Type,
    pub access: AccessMode,
}

impl PtrTemplate {
    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let mut it = tplt.iter();
        match (
            it.next().cloned(),
            it.next().cloned(),
            it.next().cloned(),
            it.next(),
        ) {
            (
                Some(TpltParam::Enumerant(Enumerant::AddressSpace(space))),
                Some(TpltParam::Type(ty)),
                access,
                None,
            ) => {
                if !ty.is_storable() {
                    return Err(Error::Builtin("pointer type must be storable"));
                }
                let access = match access {
                    Some(TpltParam::Enumerant(Enumerant::AccessMode(access))) => Some(access),
                    _ => None,
                };
                // selecting the default access mode per address space.
                // reference: <https://www.w3.org/TR/WGSL/#address-space>
                let access = match (space, access) {
                    (
                        AddressSpace::Function
                        | AddressSpace::Private
                        | AddressSpace::Workgroup
                        | AddressSpace::Storage,
                        Some(access),
                    ) => access,
                    (
                        AddressSpace::Function | AddressSpace::Private | AddressSpace::Workgroup,
                        None,
                    ) => AccessMode::ReadWrite,
                    (AddressSpace::Uniform, Some(AccessMode::Read) | None) => AccessMode::Read,
                    (AddressSpace::Uniform, _) => {
                        return Err(Error::Builtin(
                            "pointer in uniform address space must have a `read` access mode",
                        ));
                    },
                    (AddressSpace::Storage, None) => AccessMode::Read,
                    (AddressSpace::Handle, _) => {
                        panic!("handle address space cannot be spelled")
                    },
                    (AddressSpace::Immediate, _) => {
                        todo!("immediate")
                    },
                    #[cfg(feature = "naga-ext")]
                    (AddressSpace::TaskPayload, _) => {
                        todo!("task_payload")
                    },
                    #[cfg(feature = "naga-ext")]
                    (AddressSpace::RayPayload | AddressSpace::IncomingRayPayload, access) => {
                        access.unwrap_or(AccessMode::ReadWrite)
                    },
                };
                Ok(Self { space, ty, access })
            },
            _ => Err(E::TemplateArgs("pointer")),
        }
    }

    pub fn ty(&self) -> Type {
        Type::Ptr(self.space, self.ty.clone().into(), self.access)
    }
}

pub struct AtomicTemplate {
    pub ty: Type,
}

impl AtomicTemplate {
    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let ty = match tplt {
            [TpltParam::Type(ty)] => Ok(ty.clone()),
            _ => Err(E::TemplateArgs("atomic")),
        }?;
        #[cfg(feature = "naga-ext")]
        if ty.is_f32() || ty.is_i64() || ty.is_u64() {
            return Ok(Self { ty });
        }
        if ty.is_i32() || ty.is_u32() {
            Ok(Self { ty })
        } else {
            Err(Error::Builtin("atomic template type must be an integer"))
        }
    }

    pub fn ty(&self) -> Type {
        Type::Atomic(self.ty.clone().into())
    }

    pub fn inner_ty(&self) -> Type {
        self.ty.clone()
    }
}

pub struct TextureTemplate {
    ty: TextureType,
}

impl TextureTemplate {
    pub fn parse(
        name: &str,
        tplt: &[TpltParam],
    ) -> Result<Self, E> {
        let ty = match name {
            "texture_1d" => TextureType::Sampled1D(Self::sampled_type(tplt)?),
            "texture_2d" => TextureType::Sampled2D(Self::sampled_type(tplt)?),
            "texture_2d_array" => TextureType::Sampled2DArray(Self::sampled_type(tplt)?),
            "texture_3d" => TextureType::Sampled3D(Self::sampled_type(tplt)?),
            "texture_cube" => TextureType::SampledCube(Self::sampled_type(tplt)?),
            "texture_cube_array" => TextureType::SampledCubeArray(Self::sampled_type(tplt)?),
            "texture_multisampled_2d" => TextureType::Multisampled2D(Self::sampled_type(tplt)?),
            "texture_storage_1d" => {
                let (tex, acc) = Self::texel_access(tplt)?;
                TextureType::Storage1D(tex, acc)
            },
            "texture_storage_2d" => {
                let (tex, acc) = Self::texel_access(tplt)?;
                TextureType::Storage2D(tex, acc)
            },
            "texture_storage_2d_array" => {
                let (tex, acc) = Self::texel_access(tplt)?;
                TextureType::Storage2DArray(tex, acc)
            },
            "texture_storage_3d" => {
                let (tex, acc) = Self::texel_access(tplt)?;
                TextureType::Storage3D(tex, acc)
            },
            #[cfg(feature = "naga-ext")]
            "texture_1d_array" => TextureType::Sampled1DArray(Self::sampled_type(tplt)?),
            #[cfg(feature = "naga-ext")]
            "texture_storage_1d_array" => {
                let (tex, acc) = Self::texel_access(tplt)?;
                TextureType::Storage1DArray(tex, acc)
            },
            #[cfg(feature = "naga-ext")]
            "texture_multisampled_2d_array" => {
                TextureType::Multisampled2DArray(Self::sampled_type(tplt)?)
            },
            _ => return Err(E::Builtin("not a templated texture type")),
        };
        Ok(Self { ty })
    }

    fn sampled_type(tplt: &[TpltParam]) -> Result<SampledType, E> {
        match tplt {
            [TpltParam::Type(ty)] => ty.try_into(),
            [_] => Err(Error::Builtin(
                "texture sampled type must be `i32`, `u32` or `f32`",
            )),
            _ => Err(Error::Builtin(
                "sampled texture types take a single template parameter",
            )),
        }
    }

    fn texel_access(tplt: &[TpltParam]) -> Result<(TexelFormat, AccessMode), E> {
        match tplt {
            [
                TpltParam::Enumerant(Enumerant::TexelFormat(texel)),
                TpltParam::Enumerant(Enumerant::AccessMode(access)),
            ] => Ok((*texel, *access)),
            _ => Err(Error::Builtin(
                "storage texture types take two template parameters",
            )),
        }
    }

    pub fn ty(&self) -> TextureType {
        self.ty.clone()
    }
}

pub struct BitcastTemplate {
    ty: Type,
}

impl BitcastTemplate {
    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let ty = match tplt {
            [TpltParam::Type(ty)] => Ok(ty.clone()),
            _ => Err(E::TemplateArgs("bitcast")),
        }?;
        if ty.is_numeric() || ty.is_vec() && ty.inner_ty().is_numeric() {
            Ok(Self { ty })
        } else {
            Err(Error::Builtin(
                "bitcast template type must be a numeric scalar or numeric vector",
            ))
        }
    }

    pub fn ty(&self) -> &Type {
        &self.ty
    }
}

#[cfg(feature = "naga-ext")]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AccelerationStructureTags {
    tags: Vec<AccelerationStructureTag>,
}

#[cfg(feature = "naga-ext")]
impl AccelerationStructureTags {
    pub fn new(tags: Vec<AccelerationStructureTag>) -> Self {
        Self { tags }
    }

    pub fn parse(tplt: &[TpltParam]) -> Result<Self, E> {
        let tags = tplt
            .iter()
            .map(|param| match param {
                TpltParam::Enumerant(Enumerant::AccelerationStructureTag(tag)) => Ok(*tag),
                TpltParam::Instance(_) => Err(Error::Builtin(
                    "expected an acceleration structure tag, not an instance",
                )),
                TpltParam::Type(_) => Err(Error::Builtin(
                    "expected an acceleration structure tag, not a type",
                )),
                TpltParam::Enumerant(_) => {
                    Err(Error::Builtin("unknown acceleration structure tag"))
                },
            })
            .collect::<Result<Vec<_>, E>>()?;
        Ok(Self { tags })
    }

    pub fn tags(&self) -> &[AccelerationStructureTag] {
        &self.tags
    }
}

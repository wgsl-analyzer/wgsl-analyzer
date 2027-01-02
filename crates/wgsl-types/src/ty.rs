//! WGSL [`Type`]s.

use std::str::FromStr;

#[cfg(feature = "naga-ext")]
use crate::tplt::AccelerationStructureTags;
use crate::{
    Error, Instance,
    inst::{
        ArrayInstance, AtomicInstance, LiteralInstance, MatInstance, PtrInstance, RefInstance,
        StructInstance, VecInstance,
    },
    syntax::{AccessMode, AddressSpace, SampledType, TexelFormat},
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StructMemberType {
    pub name: String,
    pub ty: Type,
    pub size: Option<u32>,
    pub align: Option<u32>,
}

impl StructMemberType {
    pub fn new(
        name: String,
        ty: Type,
    ) -> Self {
        Self {
            name,
            ty,
            size: None,
            align: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StructType {
    pub name: String,
    pub members: Vec<StructMemberType>,
}

impl From<StructType> for Type {
    fn from(value: StructType) -> Self {
        Self::Struct(Box::new(value))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TextureType {
    // sampled
    Sampled1D(SampledType),
    Sampled2D(SampledType),
    Sampled2DArray(SampledType),
    Sampled3D(SampledType),
    SampledCube(SampledType),
    SampledCubeArray(SampledType),
    // multisampled
    Multisampled2D(SampledType),
    DepthMultisampled2D,
    // external
    External,
    // storage
    Storage1D(TexelFormat, AccessMode),
    Storage2D(TexelFormat, AccessMode),
    Storage2DArray(TexelFormat, AccessMode),
    Storage3D(TexelFormat, AccessMode),
    // depth
    Depth2D,
    Depth2DArray,
    DepthCube,
    DepthCubeArray,
    #[cfg(feature = "naga-ext")]
    Sampled1DArray(SampledType),
    #[cfg(feature = "naga-ext")]
    Storage1DArray(TexelFormat, AccessMode),
    #[cfg(feature = "naga-ext")]
    Multisampled2DArray(SampledType),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextureDimensions {
    D1,
    D2,
    D3,
}

impl TextureType {
    pub fn dimensions(&self) -> TextureDimensions {
        match self {
            Self::Sampled1D(_) | Self::Storage1D(_, _) => TextureDimensions::D1,
            Self::Sampled2D(_)
            | Self::Sampled2DArray(_)
            | Self::SampledCube(_)
            | Self::SampledCubeArray(_)
            | Self::Multisampled2D(_)
            | Self::Depth2D
            | Self::Depth2DArray
            | Self::DepthCube
            | Self::DepthCubeArray
            | Self::DepthMultisampled2D
            | Self::Storage2D(_, _)
            | Self::Storage2DArray(_, _)
            | Self::External => TextureDimensions::D2,
            Self::Sampled3D(_) | Self::Storage3D(_, _) => TextureDimensions::D3,
            #[cfg(feature = "naga-ext")]
            Self::Sampled1DArray(_) | Self::Storage1DArray(_, _) => TextureDimensions::D1,
            #[cfg(feature = "naga-ext")]
            Self::Multisampled2DArray(_) => TextureDimensions::D2,
        }
    }

    pub fn sampled_type(&self) -> Option<SampledType> {
        match self {
            Self::Sampled1D(st) => Some(*st),
            Self::Sampled2D(st) => Some(*st),
            Self::Sampled2DArray(st) => Some(*st),
            Self::Sampled3D(st) => Some(*st),
            Self::SampledCube(st) => Some(*st),
            Self::SampledCubeArray(st) => Some(*st),
            Self::Multisampled2D(st) => Some(*st),
            Self::DepthMultisampled2D => None,
            Self::External => None,
            Self::Storage1D(_, _) => None,
            Self::Storage2D(_, _) => None,
            Self::Storage2DArray(_, _) => None,
            Self::Storage3D(_, _) => None,
            Self::Depth2D => None,
            Self::Depth2DArray => None,
            Self::DepthCube => None,
            Self::DepthCubeArray => None,
            #[cfg(feature = "naga-ext")]
            Self::Sampled1DArray(st) => Some(*st),
            #[cfg(feature = "naga-ext")]
            Self::Storage1DArray(_, _) => None,
            #[cfg(feature = "naga-ext")]
            Self::Multisampled2DArray(st) => Some(*st),
        }
    }

    pub fn channel_type(&self) -> SampledType {
        match self {
            Self::Sampled1D(st) => *st,
            Self::Sampled2D(st) => *st,
            Self::Sampled2DArray(st) => *st,
            Self::Sampled3D(st) => *st,
            Self::SampledCube(st) => *st,
            Self::SampledCubeArray(st) => *st,
            Self::Multisampled2D(st) => *st,
            Self::DepthMultisampled2D => SampledType::F32,
            Self::External => SampledType::F32,
            Self::Storage1D(f, _) => f.channel_type(),
            Self::Storage2D(f, _) => f.channel_type(),
            Self::Storage2DArray(f, _) => f.channel_type(),
            Self::Storage3D(f, _) => f.channel_type(),
            Self::Depth2D => SampledType::F32,
            Self::Depth2DArray => SampledType::F32,
            Self::DepthCube => SampledType::F32,
            Self::DepthCubeArray => SampledType::F32,
            #[cfg(feature = "naga-ext")]
            Self::Sampled1DArray(st) => *st,
            #[cfg(feature = "naga-ext")]
            Self::Storage1DArray(f, _) => f.channel_type(),
            #[cfg(feature = "naga-ext")]
            Self::Multisampled2DArray(st) => *st,
        }
    }

    /// NOTE: a `texture_depth_multisampled_2d` is *not* considered a depth texture.
    pub fn is_depth(&self) -> bool {
        matches!(
            self,
            Self::Depth2D | Self::Depth2DArray | Self::DepthCube | Self::DepthCubeArray
        )
    }

    pub fn is_storage(&self) -> bool {
        match self {
            Self::Storage1D(_, _)
            | Self::Storage2D(_, _)
            | Self::Storage2DArray(_, _)
            | Self::Storage3D(_, _) => true,
            #[cfg(feature = "naga-ext")]
            Self::Storage1DArray(_, _) => true,
            _ => false,
        }
    }

    pub fn is_sampled(&self) -> bool {
        match self {
            Self::Sampled1D(_)
            | Self::Sampled2D(_)
            | Self::Sampled2DArray(_)
            | Self::Sampled3D(_)
            | Self::SampledCube(_)
            | Self::SampledCubeArray(_) => true,
            #[cfg(feature = "naga-ext")]
            Self::Sampled1DArray(_) => true,
            _ => false,
        }
    }

    pub fn is_arrayed(&self) -> bool {
        match self {
            Self::Sampled2DArray(_)
            | Self::SampledCubeArray(_)
            | Self::Storage2DArray(_, _)
            | Self::Depth2DArray
            | Self::DepthCubeArray => true,
            #[cfg(feature = "naga-ext")]
            Self::Sampled1DArray(_) | Self::Storage1DArray(_, _) | Self::Multisampled2DArray(_) => {
                true
            },
            _ => false,
        }
    }

    pub fn is_multisampled(&self) -> bool {
        match self {
            Self::Multisampled2D(_) | Self::DepthMultisampled2D => true,
            #[cfg(feature = "naga-ext")]
            Self::Multisampled2DArray(_) => true,
            _ => false,
        }
    }

    pub fn is_cube(&self) -> bool {
        matches!(
            self,
            Self::SampledCube(_)
                | Self::SampledCubeArray(_)
                | Self::DepthCube
                | Self::DepthCubeArray
        )
    }
}

impl TryFrom<&Type> for SampledType {
    type Error = Error;

    fn try_from(value: &Type) -> Result<Self, Self::Error> {
        match value {
            Type::I32 => Ok(Self::I32),
            Type::U32 => Ok(Self::U32),
            Type::F32 => Ok(Self::F32),
            _ => Err(Error::SampledType(value.clone())),
        }
    }
}

impl From<SampledType> for Type {
    fn from(value: SampledType) -> Self {
        match value {
            SampledType::I32 => Self::I32,
            SampledType::U32 => Self::U32,
            SampledType::F32 => Self::F32,
            #[cfg(feature = "naga-ext")]
            SampledType::U64 => Self::U64,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SamplerType {
    Sampler,
    SamplerComparison,
}

impl FromStr for SamplerType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "sampler" => Ok(Self::Sampler),
            "sampler_comparison" => Ok(Self::SamplerComparison),
            _ => Err(()),
        }
    }
}

/// WGSL type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Bool,
    AbstractInt,
    AbstractFloat,
    I32,
    U32,
    F32,
    F16,
    Struct(Box<StructType>),
    Array(Box<Self>, Option<usize>),
    Vec(u8, Box<Self>),
    Mat(u8, u8, Box<Self>),
    Atomic(Box<Self>),
    Ptr(AddressSpace, Box<Self>, AccessMode),
    Ref(AddressSpace, Box<Self>, AccessMode),
    Texture(TextureType),
    Sampler(SamplerType),
    /// This variant is used by wgsl-analyzer and other type-checking tools when
    /// a type is unknown. It is not an regular WGSL type.
    Unknown,
    #[cfg(feature = "naga-ext")]
    I64,
    #[cfg(feature = "naga-ext")]
    U64,
    #[cfg(feature = "naga-ext")]
    F64,
    #[cfg(feature = "naga-ext")]
    BindingArray(Box<Self>, Option<usize>),
    #[cfg(feature = "naga-ext")]
    RayQuery(Option<AccelerationStructureTags>),
    #[cfg(feature = "naga-ext")]
    AccelerationStructure(Option<AccelerationStructureTags>),
}

impl Type {
    /// Reference: <https://www.w3.org/TR/WGSL/#scalar>.
    pub fn is_scalar(&self) -> bool {
        match self {
            Self::Bool
            | Self::AbstractInt
            | Self::AbstractFloat
            | Self::I32
            | Self::U32
            | Self::F32
            | Self::F16 => true,
            #[cfg(feature = "naga-ext")]
            Self::I64 | Self::U64 | Self::F64 => true,
            _ => false,
        }
    }

    /// Reference: <https://www.w3.org/TR/WGSL/#numeric-scalar>.
    pub fn is_numeric(&self) -> bool {
        match self {
            Self::AbstractInt
            | Self::AbstractFloat
            | Self::I32
            | Self::U32
            | Self::F32
            | Self::F16 => true,
            #[cfg(feature = "naga-ext")]
            Self::I64 | Self::U64 | Self::F64 => true,
            _ => false,
        }
    }

    /// Reference: <https://www.w3.org/TR/WGSL/#integer-scalar>.
    pub fn is_integer(&self) -> bool {
        match self {
            Self::AbstractInt | Self::I32 | Self::U32 => true,
            #[cfg(feature = "naga-ext")]
            Self::I64 | Self::U64 => true,
            _ => false,
        }
    }

    /// Is a signed numeric type.
    pub fn is_signed(&self) -> bool {
        match self {
            Self::AbstractInt | Self::AbstractFloat | Self::I32 | Self::F32 | Self::F16 => true,
            #[cfg(feature = "naga-ext")]
            Self::I64 | Self::F64 => true,
            _ => false,
        }
    }

    /// Reference: <https://www.w3.org/TR/WGSL/#floating-point-types>.
    pub fn is_float(&self) -> bool {
        match self {
            Self::AbstractFloat | Self::F32 | Self::F16 => true,
            #[cfg(feature = "naga-ext")]
            Self::F64 => true,
            _ => false,
        }
    }

    /// Reference: <https://www.w3.org/TR/WGSL/#abstract-types>.
    pub fn is_abstract(&self) -> bool {
        match self {
            Self::AbstractInt | Self::AbstractFloat => true,
            Self::Array(ty, _) | Self::Vec(_, ty) | Self::Mat(_, _, ty) => ty.is_abstract(),
            // there are a couple internal structs with abstract members:
            // __frexp_result_xxx and __ldexp_result_xxx
            Self::Struct(s) if s.name.starts_with("__") => {
                s.members.iter().any(|m| m.ty.is_abstract())
            },
            _ => false,
        }
    }

    pub fn is_concrete(&self) -> bool {
        match self {
            Self::Unknown => false,
            _ => !self.is_abstract(),
        }
    }

    /// Reference: <https://www.w3.org/TR/WGSL/#storable-types>.
    pub fn is_storable(&self) -> bool {
        self.is_concrete()
            && match self {
                Self::Bool
                | Self::I32
                | Self::U32
                | Self::F32
                | Self::F16
                | Self::Struct(_)
                | Self::Array(_, _)
                | Self::Vec(_, _)
                | Self::Mat(_, _, _)
                | Self::Atomic(_) => true,
                #[cfg(feature = "naga-ext")]
                Self::I64 | Self::U64 | Self::F64 => true,
                _ => false,
            }
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Self::Array(_, _))
    }

    pub fn is_vec(&self) -> bool {
        matches!(self, Self::Vec(_, _))
    }

    pub fn is_i32(&self) -> bool {
        matches!(self, Self::I32)
    }

    pub fn is_u32(&self) -> bool {
        matches!(self, Self::U32)
    }

    pub fn is_f32(&self) -> bool {
        matches!(self, Self::F32)
    }

    #[cfg(feature = "naga-ext")]
    pub fn is_i64(&self) -> bool {
        matches!(self, Self::I64)
    }

    #[cfg(feature = "naga-ext")]
    pub fn is_u64(&self) -> bool {
        matches!(self, Self::U64)
    }

    #[cfg(feature = "naga-ext")]
    pub fn is_f64(&self) -> bool {
        matches!(self, Self::F64)
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Self::Bool)
    }

    pub fn is_mat(&self) -> bool {
        matches!(self, Self::Mat(_, _, _))
    }

    pub fn is_abstract_int(&self) -> bool {
        matches!(self, Self::AbstractInt)
    }

    pub fn unwrap_atomic(self) -> Box<Self> {
        match self {
            Self::Atomic(ty) => ty,
            val => panic!("called `Type::unwrap_atomic()` on a `{val}` value"),
        }
    }

    pub fn unwrap_struct(self) -> Box<StructType> {
        match self {
            Self::Struct(ty) => ty,
            val => panic!("called `Type::unwrap_struct()` on a `{val}` value"),
        }
    }

    pub fn unwrap_vec(self) -> (u8, Box<Self>) {
        match self {
            Self::Vec(size, ty) => (size, ty),
            val => panic!("called `Type::unwrap_vec()` on a `{val}` value"),
        }
    }
}

pub trait Ty {
    /// get the type of an instance.
    fn ty(&self) -> Type;

    /// get the inner type of an instance (not recursive).
    ///
    /// e.g. the inner type of `array<vec3<u32>>` is `vec3<u32>`.
    fn inner_ty(&self) -> Type {
        self.ty()
    }
}

impl Ty for Type {
    fn ty(&self) -> Type {
        self.clone()
    }

    fn inner_ty(&self) -> Type {
        match self {
            Self::Bool => self.clone(),
            Self::AbstractInt => self.clone(),
            Self::AbstractFloat => self.clone(),
            Self::I32 => self.clone(),
            Self::U32 => self.clone(),
            Self::F32 => self.clone(),
            Self::F16 => self.clone(),
            Self::Struct(_) => self.clone(),
            Self::Array(ty, _) => ty.ty(),
            Self::Vec(_, ty) => ty.ty(),
            Self::Mat(_, _, ty) => ty.ty(),
            Self::Atomic(ty) => ty.ty(),
            Self::Ptr(_, ty, _) => ty.ty(),
            Self::Ref(_, ty, _) => ty.ty(),
            Self::Texture(_) => self.clone(),
            Self::Sampler(_) => self.clone(),
            Self::Unknown => self.clone(),
            #[cfg(feature = "naga-ext")]
            Self::I64 => self.clone(),
            #[cfg(feature = "naga-ext")]
            Self::U64 => self.clone(),
            #[cfg(feature = "naga-ext")]
            Self::F64 => self.clone(),
            #[cfg(feature = "naga-ext")]
            Self::BindingArray(ty, _) => ty.ty(),
            #[cfg(feature = "naga-ext")]
            Self::RayQuery(_) => self.clone(),
            #[cfg(feature = "naga-ext")]
            Self::AccelerationStructure(_) => self.clone(),
        }
    }
}

impl Ty for Instance {
    fn ty(&self) -> Type {
        match self {
            Self::Literal(l) => l.ty(),
            Self::Struct(s) => s.ty(),
            Self::Array(a) => a.ty(),
            Self::Vec(v) => v.ty(),
            Self::Mat(m) => m.ty(),
            Self::Ptr(p) => p.ty(),
            Self::Ref(r) => r.ty(),
            Self::Atomic(a) => a.ty(),
            Self::Unknown => Type::Unknown,
        }
    }

    fn inner_ty(&self) -> Type {
        match self {
            Self::Literal(l) => l.inner_ty(),
            Self::Struct(s) => s.inner_ty(),
            Self::Array(a) => a.inner_ty(),
            Self::Vec(v) => v.inner_ty(),
            Self::Mat(m) => m.inner_ty(),
            Self::Ptr(p) => p.inner_ty(),
            Self::Ref(r) => r.inner_ty(),
            Self::Atomic(a) => a.inner_ty(),
            Self::Unknown => Type::Unknown,
        }
    }
}

impl Ty for LiteralInstance {
    fn ty(&self) -> Type {
        match self {
            Self::Bool(_) => Type::Bool,
            Self::AbstractInt(_) => Type::AbstractInt,
            Self::AbstractFloat(_) => Type::AbstractFloat,
            Self::I32(_) => Type::I32,
            Self::U32(_) => Type::U32,
            Self::F32(_) => Type::F32,
            Self::F16(_) => Type::F16,
            #[cfg(feature = "naga-ext")]
            Self::I64(_) => Type::I64,
            #[cfg(feature = "naga-ext")]
            Self::U64(_) => Type::U64,
            #[cfg(feature = "naga-ext")]
            Self::F64(_) => Type::F64,
        }
    }
}

impl Ty for StructInstance {
    fn ty(&self) -> Type {
        self.ty.clone().into()
    }
}

impl Ty for ArrayInstance {
    fn ty(&self) -> Type {
        Type::Array(
            Box::new(self.inner_ty()),
            (!self.runtime_sized).then_some(self.n()),
        )
    }

    fn inner_ty(&self) -> Type {
        self.get(0).unwrap().ty()
    }
}

impl Ty for VecInstance {
    fn ty(&self) -> Type {
        Type::Vec(self.n() as u8, Box::new(self.inner_ty()))
    }

    fn inner_ty(&self) -> Type {
        self.get(0).unwrap().ty()
    }
}

impl Ty for MatInstance {
    fn ty(&self) -> Type {
        Type::Mat(self.c() as u8, self.r() as u8, Box::new(self.inner_ty()))
    }

    fn inner_ty(&self) -> Type {
        self.get(0, 0).unwrap().ty()
    }
}

impl Ty for PtrInstance {
    fn ty(&self) -> Type {
        Type::Ptr(
            self.ptr.space,
            Box::new(self.ptr.ty.clone()),
            self.ptr.access,
        )
    }
}

impl Ty for RefInstance {
    fn ty(&self) -> Type {
        Type::Ref(self.space, Box::new(self.ty.clone()), self.access)
    }
}

impl Ty for AtomicInstance {
    fn ty(&self) -> Type {
        Type::Atomic(self.inner_ty().into())
    }

    fn inner_ty(&self) -> Type {
        self.inner().ty()
    }
}

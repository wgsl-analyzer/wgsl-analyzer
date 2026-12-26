use std::fmt::Display;

use itertools::Itertools as _;

use crate::{
    CallSignature,
    inst::{
        ArrayInstance, AtomicInstance, Instance, LiteralInstance, MatInstance, MemView,
        PtrInstance, RefInstance, StructInstance, VecInstance,
    },
    syntax::Enumerant,
    tplt::TpltParam,
    ty::{SamplerType, TextureType, Ty as _, Type},
};

impl Display for TpltParam {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Type(ty) => write!(f, "{ty}"),
            Self::Instance(inst) => write!(f, "{inst}"),
            Self::Enumerant(name) => write!(f, "{name}"),
        }
    }
}

impl Display for CallSignature {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let name = &self.name;
        let tplt = self.tplt.as_ref().map(|tplt| tplt.iter().format(", "));
        let args = self.args.iter().format(", ");

        if let Some(tplt) = tplt {
            write!(f, "{name}<{tplt}>({args})")
        } else {
            write!(f, "{name}({args})")
        }
    }
}

impl Display for Instance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Literal(inst) => write!(f, "{inst}"),
            Self::Struct(inst) => write!(f, "{inst}"),
            Self::Array(inst) => write!(f, "{inst}"),
            Self::Vec(inst) => write!(f, "{inst}"),
            Self::Mat(inst) => write!(f, "{inst}"),
            Self::Ptr(inst) => write!(f, "{inst}"),
            Self::Ref(inst) => write!(f, "{inst}"),
            Self::Atomic(inst) => write!(f, "{inst}"),
            Self::Opaque(ty) => write!(f, "__opaque<{ty}>"),
        }
    }
}

impl Display for LiteralInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Bool(lit) => write!(f, "{lit}"),
            Self::AbstractInt(lit) => write!(f, "{lit}"),
            Self::AbstractFloat(lit) => write!(f, "{lit:?}"), // using the Debug formatter to print the trailing .0 in floats representing integers. because format!("{}", 3.0f32) == "3"
            Self::I32(lit) => write!(f, "{lit}i"),
            Self::U32(lit) => write!(f, "{lit}u"),
            Self::F32(lit) => write!(f, "{lit}f"),
            Self::F16(lit) => write!(f, "{lit}h"),
            #[cfg(feature = "naga-ext")]
            Self::I64(lit) => write!(f, "{lit}li"),
            #[cfg(feature = "naga-ext")]
            Self::U64(lit) => write!(f, "{lit}lu"),
            #[cfg(feature = "naga-ext")]
            Self::F64(lit) => write!(f, "{lit}lf"),
        }
    }
}

impl Display for StructInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let name = &self.ty.name;
        let comps = self
            .members
            .iter()
            .map(|inst| format!("{inst}"))
            .format(", ");
        write!(f, "{name}({comps})")
    }
}

impl Display for ArrayInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let comps = self.iter().format(", ");
        write!(f, "array({comps})")
    }
}

impl Display for VecInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let n = self.n();
        let comps = self.iter().format(", ");
        write!(f, "vec{n}({comps})")
    }
}

impl Display for MatInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let c = self.c();
        let r = self.r();
        let comps = (0..c).map(|i| self.col(i).unwrap()).format(", ");
        write!(f, "mat{c}x{r}({comps})")
    }
}

impl Display for Enumerant {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::AccessMode(access_mode) => write!(f, "{access_mode}"),
            Self::AddressSpace(address_space) => write!(f, "{address_space}"),
            Self::TexelFormat(texel_format) => write!(f, "{texel_format}"),
            #[cfg(feature = "naga-ext")]
            Self::AccelerationStructureTag(tag) => write!(f, "{tag}"),
        }
    }
}

impl Display for PtrInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let space = &self.ptr.space;
        let ty = &self.ptr.ty;
        let access = &self.ptr.access;
        let val = self.ptr.read().expect("invalid reference");
        write!(f, "ptr<{space}, {ty}, {access}>({val})")
    }
}

impl Display for RefInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let space = &self.space;
        let ty = &self.ty;
        let access = &self.access;
        let val = self.read().expect("invalid reference");
        write!(f, "ref<{space}, {ty}, {access}>({val})")
    }
}

impl Display for MemView {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        fn fmt_view(
            f: &mut std::fmt::Formatter<'_>,
            view: &MemView,
        ) -> std::fmt::Result {
            match view {
                MemView::Whole => Ok(()),
                MemView::Member(m, v) => {
                    write!(f, ":{m}")?;
                    fmt_view(f, v)
                },
                MemView::Index(i, v) => {
                    write!(f, ":{i}")?;
                    fmt_view(f, v)
                },
            }
        }

        fmt_view(f, self)
    }
}

impl Display for AtomicInstance {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let ty = &self.inner_ty();
        let val = self.inner();
        write!(f, "atomic<{ty}>({val})")
    }
}

impl Display for Type {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Bool => write!(f, "bool"),
            Self::AbstractInt => write!(f, "AbstractInt"),
            Self::AbstractFloat => write!(f, "AbstractFloat"),
            Self::I32 => write!(f, "i32"),
            Self::U32 => write!(f, "u32"),
            Self::F32 => write!(f, "f32"),
            Self::F16 => write!(f, "f16"),
            Self::Struct(s) => write!(f, "{}", s.name),
            Self::Array(ty, Some(n)) => write!(f, "array<{ty}, {n}>"),
            Self::Array(ty, None) => write!(f, "array<{ty}>"),
            Self::Vec(n, ty) => write!(f, "vec{n}<{ty}>"),
            Self::Mat(m, n, ty) => write!(f, "mat{m}x{n}<{ty}>"),
            Self::Atomic(ty) => write!(f, "atomic<{ty}>"),
            Self::Ptr(a_s, ty, a_m) => write!(f, "ptr<{a_s}, {ty}, {a_m}>"),
            Self::Ref(a_s, ty, a_m) => write!(f, "ref<{a_s}, {ty}, {a_m}>"),
            Self::Texture(texture_type) => texture_type.fmt(f),
            Self::Sampler(sampler_type) => sampler_type.fmt(f),
            Self::Unknown => write!(f, "unknown"),
            #[cfg(feature = "naga-ext")]
            Self::I64 => write!(f, "i64"),
            #[cfg(feature = "naga-ext")]
            Self::U64 => write!(f, "u64"),
            #[cfg(feature = "naga-ext")]
            Self::F64 => write!(f, "f64"),
            #[cfg(feature = "naga-ext")]
            Self::BindingArray(ty, Some(n)) => write!(f, "binding_array<{ty}, {n}>"),
            #[cfg(feature = "naga-ext")]
            Self::BindingArray(ty, None) => write!(f, "binding_array<{ty}>"),
            #[cfg(feature = "naga-ext")]
            Self::RayQuery(None) => write!(f, "ray_query"),
            #[cfg(feature = "naga-ext")]
            Self::RayQuery(Some(tags)) => {
                write!(f, "ray_query<")?;
                for (index, tag) in tags.tags().iter().enumerate() {
                    if index > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{tag}")?;
                }
                write!(f, ">")?;
                Ok(())
            },
            #[cfg(feature = "naga-ext")]
            Self::AccelerationStructure(None) => write!(f, "acceleration_structure"),
            #[cfg(feature = "naga-ext")]
            Self::AccelerationStructure(Some(tags)) => {
                write!(f, "acceleration_structure<")?;
                for (index, tag) in tags.tags().iter().enumerate() {
                    if index > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{tag}")?;
                }
                write!(f, ">")?;
                Ok(())
            },
        }
    }
}

impl Display for TextureType {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Sampled1D(sampled) => write!(f, "texture_1d<{sampled}>"),
            Self::Sampled2D(sampled) => write!(f, "texture_2d<{sampled}>"),
            Self::Sampled2DArray(sampled) => write!(f, "texture_2d_array<{sampled}>"),
            Self::Sampled3D(sampled) => write!(f, "texture_3d<{sampled}>"),
            Self::SampledCube(sampled) => write!(f, "texture_cube<{sampled}>"),
            Self::SampledCubeArray(sampled) => write!(f, "texture_cube_array<{sampled}>"),
            Self::Multisampled2D(sampled) => write!(f, "texture_multisampled_2d<{sampled}>"),
            Self::DepthMultisampled2D => write!(f, "texture_depth_multisampled_2d"),
            Self::External => write!(f, "texture_external<>"),
            Self::Storage1D(texel, access) => {
                write!(f, "texture_storage_1d<{texel}, {access}>")
            },
            Self::Storage2D(texel, access) => {
                write!(f, "texture_storage_2d<{texel}, {access}>")
            },
            Self::Storage2DArray(texel, access) => {
                write!(f, "texture_storage_2d_array<{texel}, {access}>")
            },
            Self::Storage3D(texel, access) => {
                write!(f, "texture_storage_3d<{texel}, {access}>")
            },
            Self::Depth2D => write!(f, "texture_depth_2d"),
            Self::Depth2DArray => write!(f, "texture_depth_2d_array"),
            Self::DepthCube => write!(f, "texture_depth_cube"),
            Self::DepthCubeArray => write!(f, "texture_depth_cube_array"),
            #[cfg(feature = "naga-ext")]
            Self::Sampled1DArray(sampled) => write!(f, "texture_1d_array<{sampled}>"),
            #[cfg(feature = "naga-ext")]
            Self::Storage1DArray(texel, access) => {
                write!(f, "texture_storage_1d_array<{texel}, {access}>")
            },
            #[cfg(feature = "naga-ext")]
            Self::Multisampled2DArray(sampled) => {
                write!(f, "texture_multisampled_2d_array<{sampled}>")
            },
        }
    }
}

impl Display for SamplerType {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Sampler => write!(f, "sampler"),
            Self::SamplerComparison => write!(f, "sampler_comparison"),
        }
    }
}

//! Renderer backend selection, plugin configuration, error types, and pedantic-safe scalar casts.

use bevy::{asset::Handle, ecs::resource::Resource, image::Image};
use thiserror::Error;

/// Canonical default viewport width (`px`) matching `views.json`.
pub const DEFAULT_RENDER_WIDTH_PX: u32 = 1280;

/// Canonical default viewport height (`px`) matching `views.json`.
pub const DEFAULT_RENDER_HEIGHT_PX: u32 = 720;

/// Target graphics backend profile controlling HDR, bloom, shadow cascades, and light budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderBackend {
    /// Browser `WebGPU` primary target (HDR, `AgX`, subtle Bloom, 3 shadow cascades).
    WebGpu,
    /// Browser `WebGL2` fallback (1 directional light, no HDR/Bloom attachments, 1 shadow cascade).
    WebGl2,
    /// Native Linux offscreen Vulkan (`software_lavapipe` or hardware Vulkan) full-stack renderer.
    #[default]
    NativeVulkanLavapipe,
}

impl RenderBackend {
    /// Selects the compile-time default backend matching target architecture and Cargo features.
    #[must_use]
    pub const fn default_for_target() -> Self {
        if cfg!(all(
            target_arch = "wasm32",
            feature = "webgl2",
            not(feature = "webgpu")
        )) {
            Self::WebGl2
        } else if cfg!(target_arch = "wasm32") {
            Self::WebGpu
        } else {
            Self::NativeVulkanLavapipe
        }
    }

    /// Returns `true` when this backend safely supports linear HDR (`Rgba16Float`) + `Bloom`.
    #[must_use]
    pub const fn supports_hdr(self) -> bool {
        !matches!(self, Self::WebGl2)
    }

    /// Returns a compact lowercase identifier mirrored into `HudSnapshot::renderer_backend`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WebGpu => "webgpu",
            Self::WebGl2 => "webgl2",
            Self::NativeVulkanLavapipe => "vulkan",
        }
    }

    /// Maximum dynamic local `PointLight` pools spawned simultaneously for this backend.
    #[must_use]
    pub const fn max_local_point_lights(self) -> usize {
        match self {
            Self::WebGl2 => 8,
            Self::WebGpu | Self::NativeVulkanLavapipe => 28,
        }
    }
}

/// Device GPU tier controlling shadow-caster culling and local light budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeviceTier {
    /// Desktop / laptop / native Vulkan budgets.
    #[default]
    Desktop,
    /// Phone / tablet budgets (skips crowd shadow passes, caps local point lights).
    Mobile,
}

/// Configuration resource for `BetongoldRenderPlugin`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BetongoldRenderConfig {
    /// Target graphics backend profile (`WebGpu`, `WebGl2`, or `NativeVulkanLavapipe`).
    pub backend: RenderBackend,
    /// When `true`, renders into an offscreen `Rgba8UnormSrgb` [`OffscreenRenderTarget`] image.
    pub headless_offscreen: bool,
    /// Initial / offscreen render width (`px`).
    pub render_width: u32,
    /// Initial / offscreen render height (`px`).
    pub render_height: u32,
    /// Whether primary directional sunlight casts PCF shadows.
    pub enable_shadows: bool,
    /// Directional shadow map edge resolution (`px`, clamped `1024..=4096`).
    pub shadow_map_size: usize,
    /// Whether restrained `Bloom::NATURAL` is attached on HDR-capable backends.
    pub enable_bloom: bool,
    /// Target GPU performance tier (`Desktop` or `Mobile`).
    pub device_tier: DeviceTier,
}

impl Default for BetongoldRenderConfig {
    fn default() -> Self {
        let backend = RenderBackend::default_for_target();
        Self {
            backend,
            headless_offscreen: false,
            render_width: DEFAULT_RENDER_WIDTH_PX,
            render_height: DEFAULT_RENDER_HEIGHT_PX,
            enable_shadows: true,
            shadow_map_size: match backend {
                RenderBackend::NativeVulkanLavapipe => 4096,
                RenderBackend::WebGpu | RenderBackend::WebGl2 => 2048,
            },
            enable_bloom: backend.supports_hdr(),
            device_tier: DeviceTier::Desktop,
        }
    }
}

impl BetongoldRenderConfig {
    /// Returns `true` when configured for mobile GPU budgets.
    #[must_use]
    pub const fn is_mobile(self) -> bool {
        matches!(self.device_tier, DeviceTier::Mobile)
    }

    /// Maximum dynamic local `PointLight` count allowed by this backend & device profile.
    #[must_use]
    pub const fn max_local_point_lights(self) -> usize {
        if self.is_mobile() {
            4
        } else {
            self.backend.max_local_point_lights()
        }
    }

    /// Builds a native headless Vulkan (`software_lavapipe`) capture configuration.
    #[must_use]
    pub const fn native_headless(width: u32, height: u32) -> Self {
        Self {
            backend: RenderBackend::NativeVulkanLavapipe,
            headless_offscreen: true,
            render_width: width,
            render_height: height,
            enable_shadows: true,
            shadow_map_size: 4096,
            enable_bloom: true,
            device_tier: DeviceTier::Desktop,
        }
    }

    /// Builds a browser `WebGPU` primary configuration (`2048` 3-cascade shadows — 5x lighter VRAM).
    #[must_use]
    pub const fn webgpu() -> Self {
        Self {
            backend: RenderBackend::WebGpu,
            headless_offscreen: false,
            render_width: DEFAULT_RENDER_WIDTH_PX,
            render_height: DEFAULT_RENDER_HEIGHT_PX,
            enable_shadows: true,
            shadow_map_size: 2048,
            enable_bloom: true,
            device_tier: DeviceTier::Desktop,
        }
    }

    /// Builds a browser `WebGL2` automatic fallback configuration.
    #[must_use]
    pub const fn webgl2() -> Self {
        Self {
            backend: RenderBackend::WebGl2,
            headless_offscreen: false,
            render_width: DEFAULT_RENDER_WIDTH_PX,
            render_height: DEFAULT_RENDER_HEIGHT_PX,
            enable_shadows: true,
            shadow_map_size: 2048,
            enable_bloom: false,
            device_tier: DeviceTier::Desktop,
        }
    }

    /// Builds a low-VRAM mobile `WebGL2` configuration (`1024` shadow map & trimmed mobile budgets).
    #[must_use]
    pub const fn webgl2_mobile() -> Self {
        Self {
            shadow_map_size: 1024,
            device_tier: DeviceTier::Mobile,
            ..Self::webgl2()
        }
    }
}

/// Handle to the offscreen capture `Image` created when [`BetongoldRenderConfig::headless_offscreen`] is `true`.
#[derive(Resource, Debug, Clone)]
pub struct OffscreenRenderTarget {
    /// `Rgba8UnormSrgb` render target texture handle with `COPY_SRC | TEXTURE_BINDING`.
    pub image: Handle<Image>,
    /// Target width (`px`).
    pub width: u32,
    /// Target height (`px`).
    pub height: u32,
}

/// Errors produced during renderer initialization or shader expansion.
#[derive(Debug, Error)]
pub enum RenderError {
    /// `wgsl-tmpl` failed to expand a shader template.
    #[error("failed to expand shader template `{shader}`: {message}")]
    ShaderExpansion {
        /// Logical shader template stem.
        shader: &'static str,
        /// Human-readable template error text.
        message: String,
    },
}

/// Lossless `u32 -> f32` conversion clamped to `u16::MAX` (avoids clippy `cast_precision_loss`).
#[must_use]
pub fn u32_to_f32_clamped(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// Lossless `usize -> f32` conversion clamped to `u16::MAX`.
#[must_use]
pub fn usize_to_f32_clamped(value: usize) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// Lossless `i32 -> f32` conversion clamped to `i16::MIN..=i16::MAX`.
#[must_use]
pub fn i32_to_f32_clamped(value: i32) -> f32 {
    f32::from(i16::try_from(value).unwrap_or(if value < 0 { i16::MIN } else { i16::MAX }))
}

/// Smoothstep helper on `[edge0, edge1]`.
#[must_use]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() < 1.0e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * 2.0_f32.mul_add(-t, 3.0)
}

/// Exponential frame-rate-independent smoothing factor for half-life rate `lambda` (`1/s`).
#[must_use]
pub fn exp_damp_alpha(lambda: f32, dt: f32) -> f32 {
    if !lambda.is_finite() || !dt.is_finite() || dt <= 0.0 || lambda <= 0.0 {
        return 0.0;
    }
    (1.0 - (-lambda * dt).exp()).clamp(0.0, 1.0)
}

/// Deterministic 32-bit FNV-1a mix step.
#[must_use]
pub const fn fnv1a_mix_u64(hash: u64, value: u64) -> u64 {
    (hash ^ value).wrapping_mul(0x0100_0000_01b3)
}

/// Initial 64-bit FNV-1a offset basis.
pub const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

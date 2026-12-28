//! Self-contained procedural 3D geometry builder and `glTF` 2.0 `.glb` binary packer
//! for `bg_forge`.

pub mod glb;
pub mod math;
pub mod mesh;
pub mod window;

pub use glb::GlbForgeError;

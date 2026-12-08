//! s2fm: read and write Source 2 Filmmaker sessions, bake glTF clips, build shots, render them.
#[cfg(feature = "render")]
pub mod actors;
pub mod bake;
#[cfg(feature = "render")]
mod cloth;
#[cfg(feature = "render")]
pub mod cubemaps;
pub mod dmx;
#[cfg(feature = "render")]
pub mod effects;
#[cfg(feature = "render")]
pub mod fog;
pub mod gltf;
#[cfg(feature = "render")]
pub mod probes;
#[cfg(feature = "render")]
pub mod render;
pub mod shot;
pub mod timeline;
#[cfg(feature = "render")]
pub mod vmat;
pub mod vpk;

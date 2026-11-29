//! GPU and rendering infrastructure.
//!
//! Abstracts GPU device creation, render pipeline management,
//! texture handling, and text rendering. The renderer is
//! platform-agnostic — it receives a surface to draw on from the
//! platform layer.

pub mod compositor;
pub mod gpu;
pub mod pipeline;
pub mod texture;
pub mod typography;

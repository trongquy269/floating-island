//! Blur abstraction and implementations.
//!
//! Provides multiple blur strategies:
//! - Compositor-delegated blur (Hyprland, KWin, etc.).
//! - Custom GPU blur via compute shaders.
//! - Acrylic-style blur with noise and tint layers.
//!
//! The blur manager selects the best available strategy at runtime.

pub mod acrylic;
pub mod compositor;
pub mod custom_gpu;
pub mod manager;

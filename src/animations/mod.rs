//! Animation engine.
//!
//! Provides time-based and physics-based animation primitives.
//! The animation system is renderer-agnostic — it produces
//! interpolated values that the UI and renderer consume.

pub mod easing;
pub mod engine;
pub mod spring;
pub mod transition;

//! Float Island application library.
//!
//! This crate is organized into the following top-level modules:
//!
//! - [`platform`] — OS, compositor, and window-system integration.
//! - [`core`] — Application state, events, IPC, and services.
//! - [`renderer`] — GPU and rendering infrastructure.
//! - [`ui`] — Components, layouts, and scene management.
//! - [`animations`] — Animation engine.
//! - [`blur`] — Blur abstraction and implementations.
//! - [`modules`] — Independent application features (brightness, music, etc.).

pub mod animations;
pub mod blur;
pub mod core;
pub mod modules;
pub mod platform;
pub mod renderer;
pub mod ui;

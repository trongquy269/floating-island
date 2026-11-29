//! Runtime capability detection.
//!
//! Capabilities are detected at runtime from the compositor's advertised
//! protocols and features. Compositor identity alone does not guarantee
//! any particular capability.
//!
//! This module will provide a `Capabilities` struct describing what the
//! current environment supports (layer-shell, blur protocol, fractional
//! scaling, etc.).

//! Application feature modules.
//!
//! Each module is an independent feature that can be enabled or
//! disabled via configuration. Modules communicate with the core
//! through the event system and register their UI components
//! with the island.

pub mod brightness;
pub mod music;
pub mod notifications;
pub mod volume;

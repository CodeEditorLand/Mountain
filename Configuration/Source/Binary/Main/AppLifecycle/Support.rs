//! # LibraryMountain::Binary::Main::AppLifecycle::Support: lifecycle support leaves
//!
//! Router for the disable gate and memento hydration; each child owns one leaf.

/// Land customisation disable gate.
#[path = "Gate.rs"]
pub mod Gate;

/// Global memento path and boot-time hydration.
#[path = "Memento.rs"]
pub mod Memento;

//! # LibraryMountain::Binary::Main::AppLifecycle::Support: lifecycle support leaves
//!
//! Router for the disable gate and memento support leaves (global path and
//! boot hydration, persistence flush hook, workspace memento path and
//! hydration); each child owns one leaf.

/// Land customisation disable gate.
#[path = "Gate.rs"]
pub mod Gate;

/// Global memento path and boot-time hydration.
#[path = "Memento.rs"]
pub mod Memento;

/// Boot-time registration of the memento persistence flush hook.
#[path = "MementoFlush.rs"]
pub mod MementoFlush;

/// Workspace memento path derivation, hydration and reset.
#[path = "MementoWorkSpace.rs"]
pub mod MementoWorkSpace;

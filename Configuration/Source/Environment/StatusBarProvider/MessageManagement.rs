//! # StatusBarProvider::MessageManagement: temporary status-bar messages
//!
//! ## What this is
//!
//! The two operations behind the temporary-message surface: set one, dispose
//! one. Each emits its own Sky event, so the renderer reacts to the same call
//! that changed the state.
//!
//! ## What it refuses
//!
//! - A state change without an event: both operations emit before returning.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Dispose;

pub mod Set;

//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Parameters: dialog and message parameter readers
//!
//! ## Contract
//!
//! - Declares `DialogOptionsOf` and `MessageCommandsOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own option deserialization and
//!   command extraction.

/// Dialog-options deserializer.
#[path = "Parameters/DialogOptionsOf.rs"]
pub mod DialogOptionsOf;

/// Message-commands reader.
#[path = "Parameters/MessageCommandsOf.rs"]
pub mod MessageCommandsOf;

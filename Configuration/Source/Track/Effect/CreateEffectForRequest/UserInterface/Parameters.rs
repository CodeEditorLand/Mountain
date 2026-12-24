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
pub mod DialogOptionsOf;

/// Message-commands reader.
pub mod MessageCommandsOf;

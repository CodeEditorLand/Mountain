//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Invocation: command invocation helpers
//!
//! ## Contract
//!
//! - Declares `IsCommandNotFound`, `CommandInvocationOf` and
//!   `ExecuteCommandOrForward`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own parsing, execution and error
//!   classification.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Command-not-found error classifier.
#[path = "Invocation/IsCommandNotFound.rs"]
pub mod IsCommandNotFound;

/// Command invocation parser.
#[path = "Invocation/CommandInvocationOf.rs"]
pub mod CommandInvocationOf;

/// Command executor with Cocoon fallback.
#[path = "Invocation/ExecuteCommandOrForward.rs"]
pub mod ExecuteCommandOrForward;

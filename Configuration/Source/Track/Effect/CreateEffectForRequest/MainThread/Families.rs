//! # CreateEffectForRequest::MainThread::Families: category router for the MainThread family modules
//!
//! ## Contract
//!
//! - Declares `MainThreadTesting`, `MainThreadNotebooks`, `MainThreadChat`,
//!   `MainThreadLanguageModels`, `MainThreadEditors` and `MainThreadServices`,
//!   each read from its `<Root>/<Name>.rs` file beside this router.
//! - `MUST` keep each family file at `<Root>/<Name>.rs`: the family router's
//!   children live under `<Root>/<Name>/`, and callers address a family through
//!   `MainThread::Families::<Name>`.
//!
//! ## Limits
//!
//! - This router holds no logic; the family modules own their predicates,
//!   handlers and state.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Stateful testing family (controllers, items, runs, profiles, coverage).
#[path = "MainThreadTesting.rs"]
pub mod MainThreadTesting;

/// Stateful notebook family (documents, editors, kernels, executions).
#[path = "MainThreadNotebooks.rs"]
pub mod MainThreadNotebooks;

/// Stateful chat family (agents, sessions, context, debug, status, quotas).
#[path = "MainThreadChat.rs"]
pub mod MainThreadChat;

/// Stateful language-model and tool family.
#[path = "MainThreadLanguageModels.rs"]
pub mod MainThreadLanguageModels;

/// Stateful editor, tab and inset family.
#[path = "MainThreadEditors.rs"]
pub mod MainThreadEditors;

/// Stateful power, tunnel, MCP, speech, timeline, localization, logger and
/// comment/automation service family.
#[path = "MainThreadServices.rs"]
pub mod MainThreadServices;

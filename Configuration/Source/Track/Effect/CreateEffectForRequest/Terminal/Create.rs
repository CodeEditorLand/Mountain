//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Create: terminal creation payload helpers
//!
//! ## Contract
//!
//! - Declares `TerminalCreateArgumentsOf` and `WithExtHostTerminalId`: extract
//!   `(extHostTerminalId, options)` from a terminal creation payload and
//!   inject `extHostTerminalId` into the launch-config object passed to the
//!   provider.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the normalization.

/// Terminal creation argument extractor.
#[path = "Create/TerminalCreateArgumentsOf.rs"]
pub mod TerminalCreateArgumentsOf;

/// Ext host terminal id injector.
#[path = "Create/WithExtHostTerminalId.rs"]
pub mod WithExtHostTerminalId;

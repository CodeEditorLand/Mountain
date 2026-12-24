//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::TerminalID: terminal id helpers
//!
//! ## Contract
//!
//! - Declares `TerminalIDOf` and `TerminalIDParamOf`: parse a terminal id from
//!   a raw value and read it from a payload's named or positional field.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the parsing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Raw terminal id parser.
#[path = "TerminalID/TerminalIDOf.rs"]
pub mod TerminalIDOf;

/// Terminal id payload reader.
#[path = "TerminalID/TerminalIDParamOf.rs"]
pub mod TerminalIDParamOf;

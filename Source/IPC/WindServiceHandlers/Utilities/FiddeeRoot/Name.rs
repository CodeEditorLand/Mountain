//! # FiddeeRoot::Name: the dotfile directory name
//!
//! ## What this is
//!
//! The leaf directory name every user-scope path hangs off: `.fcd`.
//!
//! ## Why it exists
//!
//! Centralised so a future rename touches one line. Public so TypeScript-side
//! callers that mirror the value can import it through a generated header if
//! that wiring lands.
//!
//! ## What it refuses
//!
//! - A second spelling: every sub-path resolves from this constant rather than
//!   hard-coding the leaf string.

pub const Const:&str = ".fcd";

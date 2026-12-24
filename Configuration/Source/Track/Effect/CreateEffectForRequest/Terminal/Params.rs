//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Params: terminal payload readers
//!
//! ## Contract
//!
//! - Declares `OptionsParamOf` and `MatchResultParamOf`: read the terminal
//!   callback options object and quick-fix match result from their named field
//!   or positional index `1`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the reads.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Options payload reader.
#[path = "Params/OptionsParamOf.rs"]
pub mod OptionsParamOf;

/// Quick-fix match result reader.
#[path = "Params/MatchResultParamOf.rs"]
pub mod MatchResultParamOf;

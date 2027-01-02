//! # Protocol::Wire::Dispatch: the channels Mountain's IPC table actually matches
//!
//! ## Contract
//!
//! - `Fn::Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: parses
//!   `DispatchMatch.rs` through `Track::Syntax::Read`, visits every match and
//!   every `Compositional::Trigger!`/`Compositional::Lookup!` macro token
//!   group, keeps the `namespace:name` literal arm patterns, resolves every
//!   `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const` arm pattern
//!   through the `Substrate/Store/Source/Foundation/Vocabulary` module tree, and
//!   returns the set
//!   from the table with the most such patterns.
//! - `MUST` choose the largest table by extracted channel-pattern count; a tie
//!   keeps the first table in source order. The caller can compare its size
//!   with `Protocol::Wire::Channel::Scanned`.
//! - Refuses an unreadable or unparseable file (`Track::Syntax::Read` `Result`)
//!   and no channel-shaped literal or vocabulary-constant arm (mechanism:
//!   `match` on the empty set).
//!
//! ## Limits
//!
//! - Only `namespace:name` shapes without spaces are kept; other patterns are
//!   ignored. Prefix guards (`command.starts_with("terminal:")`) are not
//!   extracted, only exact literal arm patterns.
//! - Macro rows are read only from `Compositional::Trigger!`/`Lookup!`
//!   invocations; a dispatch table outside those macros is read only where
//!   `syn` sees a real `match`.
//! - Vocabulary constants are resolved by module path through the `IPC` module
//!   tree under `Vocabulary/`; a missing or unparseable vocabulary leaves the
//!   constant arms unresolved rather than failing the read, and an alias or
//!   computed wire is ignored, never guessed. A constant that resolves to a
//!   wire without a `namespace:name` shape is ignored.
//! - Does not validate the chosen match against Common's channel table and does
//!   not prove which match is the dispatch beyond its size.

pub mod Source;

mod Vocabulary;

pub mod Fn;

pub mod Collector;

pub mod Read;

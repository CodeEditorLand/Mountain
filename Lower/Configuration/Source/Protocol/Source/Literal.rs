//! # Protocol::Source::Literal: every static value in one file or directory, with its owner
//! with its owner
//!
//! ## Contract
//!
//! - `Fn::Fn(Root, Relative) -> Result<Vec<Struct::SourceLiteral>,
//!   Vec<String>>`: parses `<Root>/<Relative>` when it is a file, or every
//!   `.rs` file under it recursively in sorted path order when it is a
//!   directory, and returns every literal token in source order with its file,
//!   line, owning function, kind and value.
//! - `Kind` MUST be one of `Str`, `Int`, `Float`, `Bool`, `Char` or `Byte`; a
//!   byte string and a byte are both `Byte` (mechanism: `match` on `syn::Lit`).
//! - `MUST` attribute a literal to its enclosing `fn` or impl `fn`; a literal
//!   outside any function is attributed to the file (mechanism: the `Owner`
//!   field's initial value).
//! - Refuses an unreadable or unparseable file by returning `Err` (mechanism:
//!   `Result` from `Track::Syntax::Read`).
//!
//! ## Limits
//!
//! - Records literal tokens only; a `concat!` or a constant fold is not a
//!   literal and stays outside the inventory.
//! - A literal kind outside the six above is skipped.
//! - Reads only the named file or directory, so an empty result means "nothing
//!   found here", never that the tree is clean.
//! - Does not classify a literal by authority; the inventory is the whole
//!   output.
//!
//! Implementation detail: `Collector` is private and used by `Fn` alone.

pub mod Struct;

pub mod Fn;

pub mod Collector;

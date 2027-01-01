//! # Protocol::Source::FileType: the `IStat` type bits, from their declaration
//!
//! ## Contract
//!
//! - `Fn::Fn(Editor) -> Result<Vec<Struct::SourceFileType>, Vec<String>>`: reads the
//!   `export enum FileType` block of `vscode.d.ts` under `Editor` and returns
//!   each `Name = <u32>` member in source order.
//! - `MUST` locate the enum by its declaration and read to its closing brace,
//!   not by matching a member name: the same file declares `File = 0` in one
//!   enum and `File = 16` in another.
//! - Refuses an enum with no readable member, and an unreadable declaration
//!   file, by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - States the declared numbers only; whether Mountain's encoder emits them is
//!   a separate comparison.
//! - A member whose value does not parse as `u32`, or whose name contains a
//!   space, is skipped rather than reported.

pub mod Source;

pub mod Struct;

pub mod Fn;

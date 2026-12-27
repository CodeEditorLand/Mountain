//! # LibraryMountain::IPC::ReactorCommands::Descriptor::All: static command descriptor table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [CommandDescriptor::Struct]` returns the twelve
//!   descriptors for `file:cloneFile`, `file:copy`, `file:delete`,
//!   `file:exists`, `file:mkdir`, `file:move`, `file:readFile`, `file:readdir`,
//!   `file:realpath`, `file:rename`, `file:stat` and `file:writeFile`, in
//!   strict ascending wire order so `Find::Fn` can binary-search the table.
//! - The rows are authored once as compact `Row::Struct` policy in `Rows::ROWS`
//!   and expanded by `Expand::All` at compile time: each descriptor's `wire` is
//!   `channel.AsStr()`, its `lane` is
//!   `Lane::From_Priority(channel.Priority())`, `result` is always
//!   `ResultKind::Json`, `cancel` is always `CancelPolicy::None`,
//!   `feature_gate` is always `Some("ReactorCommands")` and `fallback` is
//!   always `Fallback::Legacy`. No derived column is hand-declared per row, so
//!   the metadata cannot drift from `Common::IPC::Channel::Priority`.
//!
//! ## Limits
//!
//! - A `static` array evaluated at compile time; no runtime initialization or
//!   allocation.
//! - Rows MUST stay sorted by `channel.AsStr()`; `Expand::Valid` checks strict
//!   ascending order by const evaluation, so a mis-sorted or duplicate wire is
//!   a compile error rather than a binary-search miss.
//! - `Expand::Valid` also const-evaluates non-empty metadata, the capability
//!   naming policy and the argument-shape invariants.
//! - The managed binary wires `file:readBinary` and `file:writeBinary` are not
//!   listed because their handlers need `RunTime.Environment`'s `Reader` /
//!   `Writer`; `file:renameFileAtomic` has no vocabulary constant here.

/// The descriptor table expanded from `Rows::ROWS` at compile time.
static EXPANDED:[CommandDescriptor::Struct; Expand::ROW_COUNT] = Expand::All();

/// The static descriptor slice returned by `Fn()`.
pub static DESCRIPTORS:&[CommandDescriptor::Struct] = &EXPANDED;

/// The descriptor table, sorted by wire.
pub fn Fn() -> &'static [CommandDescriptor::Struct] { DESCRIPTORS }

/// The authored row invariants are checked by const evaluation: a mis-sorted
/// row, a duplicate wire, an empty or drifting capability, a malformed
/// argument spec or a missing derived field is a compile error, not a test
/// failure.
const _:() = assert!(Expand::Valid(Rows::ROWS));

use super::{CommandDescriptor, Expand, Rows};

//! # LibraryMountain::Binary::Host::DebugREPL::Forms::EffectLedger: runtime effect ledger snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok
//!   {"schema":"land.effect-ledger/1","capacity":N,
//!   "entries":[{kind,requestId,id,count}],"counters":[{kind,requestId,count}],
//!   "duplicates":[{kind,requestId,id,count}],"evicted":N}` from the one
//!   process-wide `Common::Effect::Ledger` snapshot.
//! - The form is read-only: it never mutates the ledger and never contacts the
//!   renderer. The scenario contract reaches it through a `repl-request` step
//!   with `payload = "effects"`; the parsed `value` is the observation.
//!
//! ## Limits
//!
//! - In-process Mountain records only (commands executed, workspace edits,
//!   files staged, providers registered); Sky/Cocoon effects live in their own
//!   runtime ledger (`globalThis.__LAND_CONFORMANCE__.effects`).
//! - At most 1024 retained entries; the oldest are evicted first and counted in
//!   `evicted`.

/// Answers the `effects` / `effect-ledger` form.
pub fn Fn() -> String { Reply::Ok(Common::Effect::Ledger::Snapshot()) }

use super::super::Reply;

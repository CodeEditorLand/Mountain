//! # LibraryMountain::RPC::Generated::Gate: generated RPC route gate
//!
//! ## Contract
//!
//! - Declares four category routers: `Contract` (`ExpectedDispatch`,
//!   `ExpectedGaps`, `Summary`, `Lookup`, `Input`), `Verification` (`Evaluate`
//!   and the private `Generated_Lookup`), `Scanning` (`Route_Classified`,
//!   `Rust_Files`, `Scan_Tree`) and `Reporting` (`Report`, `Check`).
//! - `Contract::Summary::Struct`: route-gate report with `Dispatch_Total`,
//!   `Dispatch_Resolved`, `Dispatch_Unresolved`, `Gap_Total`, `Gap_Expected`,
//!   `Gap_Missing`, `Passthrough_Total`, `Passthrough_Classified`,
//!   `Passthrough_Unclassified` and `Silent`; `Passed` and `Detail` live in
//!   `Contract::Summary::Passed::Fn` and `Contract::Summary::Detail::Fn`.
//! - `Contract::Lookup::Trait`: resolution port over a generated table set; the
//!   production `Verification::Generated_Lookup::Struct` resolves dispatch rows
//!   through `Find_Dispatch`, `Dispatch_Method`, `Dispatch::Resolve::Fn` and
//!   `Dispatch::Resolve_Method::Fn`, and gap rows through `Find_Gap`,
//!   `Gap_Shape`, `Gap_Known` and the same adapter.
//! - `Verification::Evaluate::Fn(Input, Lookup) -> Summary`: counts every
//!   dispatch row that resolves, checks the three explicit gap shapes
//!   (`MainThreadInteractiveShape`, `MainThreadMeteredConnectionShape`,
//!   `MainThreadThemingShape`), counts every `Provider: "Passthrough"` row
//!   against the Water route partition, and records the silent-null scan.
//! - `Reporting::Report::Fn(MountainRoot, WaterDir) -> Result<Summary, String>`:
//!   builds the input from the compiled `Generated::RPC` and
//!   `Generated::Index::Surfaces` tables, reads the Water route partition
//!   (`<WaterDir>/Coverage.json` `route`: `observed` union `policySkipped`
//!   union `unobservable` union `control`) as the single classification owner,
//!   scans every `*.rs` under `Configuration/Source` with
//!   `Store::Foundation::Discard::Scan_Source::Fn`, and evaluates the gate.
//! - `Reporting::Check::Fn(MountainRoot, WaterDir) -> Result<String, String>`:
//!   hard gate; returns the exact counts on success and refuses with the same
//!   counts when any dispatch row is unresolved, any gap shape is missing, any
//!   `Passthrough` row is unclassified, or `Silent != 0`.
//! - `MUST NOT` hand-parse generated Rust tables: rows come from the compiled
//!   generated modules, the classification comes from the Water route
//!   partition, and silent nulls come from
//!   `Store::Foundation::Discard::Scan_Source::Fn`.
//!
//! ## Limits
//!
//! - Classification is per surface name and reads the Water route partition;
//!   Mountain keeps no local classification ledger.
//! - `Silent` covers `Configuration/Source` only, not
//!   `Configuration/Generated/Surface` (Water-owned) or `Configuration/Build.rs`.
//! - Only compiled with `Surface_Generated`; the module is absent otherwise.

pub mod Contract;

pub mod Scanning;

pub mod Verification;

pub mod Reporting;

pub use Contract::*;

pub use Scanning::*;

pub use Verification::*;

pub use Reporting::*;

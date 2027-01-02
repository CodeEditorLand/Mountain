//! # LibraryMountain::RPC::Generated::Gate: generated RPC route gate
//!
//! ## Contract
//!
//! - Declares four category routers: `Contract` (`ExpectedDispatch`,
//!   `ExpectedGaps`, `Summary`, `Lookup`, `Input`), `Verification` (`Evaluate`
//!   and the private `Generated_Lookup`), `Scanning` (`Rust_Files`,
//!   `Scan_Tree`) and `Reporting` (`Report`, `Check`).
//! - `Contract::Summary::ContractSummaryRow`: route-gate report with `Dispatch_Total`,
//!   `Dispatch_Resolved`, `Dispatch_Unresolved`, `Gap_Total`, `Gap_Expected`,
//!   `Gap_Missing`, `Passthrough_Total` and `Silent`; `Passed` and `Detail` live in
//!   `Contract::Summary::Passed::Fn` and `Contract::Summary::Detail::Fn`.
//! - `Contract::Lookup::ContractLookup`: resolution port over a generated table set; the
//!   production `Verification::Generated_Lookup::VerificationGenerated_Lookup` resolves dispatch rows
//!   through `Find_Dispatch`, `Dispatch_Method`, `Dispatch::Resolve::Fn` and
//!   `Dispatch::Resolve_Method::Fn`, and gap rows through `Find_Gap`,
//!   `Gap_Shape`, `Gap_Known` and the same adapter.
//! - `Verification::Evaluate::Fn(Input, Lookup) -> Summary`: counts every
//!   dispatch row that resolves, checks the three explicit gap shapes
//!   (`MainThreadInteractiveShape`, `MainThreadMeteredConnectionShape`,
//!   `MainThreadThemingShape`), counts every `Provider: "Passthrough"` row of
//!   the canonical `SurfaceDescriptor` `Surface` family rows, records the
//!   `Generated::RPC::GAPS` count and records the silent-null scan.
//! - `Reporting::Report::Fn(MountainRoot) -> Result<Summary, String>`: builds
//!   the input from the compiled `Generated::RPC` table and
//!   `Surface::Projection::Surfaces::Rows()`, scans every `*.rs` under
//!   `Configuration/Source` with
//!   `Store::Foundation::Discard::Scan_Source::Fn`, and evaluates the gate.
//! - `Reporting::Check::Fn(MountainRoot) -> Result<String, String>`:
//!   hard gate; returns the exact counts on success and refuses with the same
//!   counts when any dispatch row is unresolved, any gap shape is missing, or
//!   `Silent != 0`.
//! - `MUST NOT` hand-parse generated Rust tables: rows come from the compiled
//!   generated modules, and silent nulls come from
//!   `Store::Foundation::Discard::Scan_Source::Fn`.
//!
//! ## Limits
//!
//! - `Maintain.Codegen.Transport` owns the generated `SurfaceDescriptor`
//!   transport rows and `Maintain.Codegen.Protocol` owns the generated RPC
//!   row sets; Mountain keeps no local classification ledger and reads no
//!   Water route partition.
//! - `Silent` covers `Configuration/Source` only, not
//!   `Configuration/Generated/Surface` (Maintain-owned) or
//!   `Configuration/Build.rs`; expression-macro bodies are outside the AST
//!   visitor and intentional nulls inside them use `Discard::Ack` by convention.
//! - Only compiled with `Surface_Generated`; the module is absent otherwise.

pub mod Contract;

pub mod Scanning;

pub mod Verification;

pub mod Reporting;

pub use Contract::*;

pub use Scanning::*;

pub use Verification::*;

pub use Reporting::*;

//! # LibraryMountain::IPC::ReactorCoverage::Plan: runtime coverage plan
//!
//! ## Contract
//!
//! - `Available::Fn()` MUST list the implementation ids available at compile
//!   time: `"alias"` and `"delegate"` always; `"native:reactor-commands"` only
//!   with `ReactorCommands`; `"native:generated-rpc"` only with `Surface_Generated`.
//!   `"native"`, `"generic"`, `"native:dispatch"` and `"native:predicate"` are
//!   intentionally absent.
//! - `Build::Fn()` MUST build a `Reactor::Coverage::CoveragePlan` from
//!   `Rules::Build::Fn()` with fallback `Decision::Unavailable`, fallback
//!   reason `"no coverage rule matched"` and `Confidence::Speculative`.
//! - `Current::Fn()` MUST return the same process-wide plan on every call.
//!
//! ## Limits
//!
//! - The plan is built once on first use and is immutable afterwards.
//! - Availability reflects compiled features, not live connection state; the
//!   delegate dispatch checks the Vine connection at call time.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Available;

pub mod Build;

pub mod Current;

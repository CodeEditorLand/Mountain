//! # LibraryMountain::IPC::ReactorDomainCommands::Plan: runtime capability plan for the non-file command table
//!
//! ## Contract
//!
//! - `Available::Fn()` returns the `Reactor::Capability::CapabilitySet` of
//!   capability ids whose native implementations are compiled and wired into
//!   `Runtime::Execute` in this build.
//! - `Requirements::Fn()` maps every `Descriptor::All::Fn()` row to a
//!   `Reactor::Capability::Requirement { capability, fallback }`, so the
//!   descriptor table is the single source of truth for required capability ids
//!   and fallback policies.
//! - `Current::Fn()` lazily assembles the process-wide default plan from those
//!   requirements and the currently available capability set and returns the
//!   same `&'static Reactor::Capability::Plan` on every call.
//!
//! ## Compile time versus runtime
//!
//! Cargo features decide what code is compiled: with `ReactorDomainCommands`
//! off this module is absent and the fast path does not exist. With
//! `ReactorDomainCommands` on all 120 descriptor-backed native implementations
//! are compiled and registered, so the default plan selects `Route::Native` for
//! all 120. A runtime plan decides which compiled implementation is used and
//! automatically selects the declared fallback when a capability is absent; it
//! never synthesizes missing code.
//!
//! Whether a native row can actually run also depends on the dispatch context:
//! the 26 `Detached` rows run without any handle, the 73 `Runtime` rows need
//! `ExecutionContext::Struct::RunTime`, the 13 `ApplicationHandle` rows need
//! only `ApplicationHandle`, and the eight `RuntimeAndHandle` rows need both
//! `RunTime` and `ApplicationHandle`. `Dispatch::TryWithContext`
//! returns `None` for a native row whose context need is not satisfied, leaving
//! the wire on the existing dispatcher.
//!
//! ## Limits
//!
//! - The default plan is immutable for the process lifetime. Tests assemble
//!   their own `Reactor::Capability::Plan` from `Requirements::Fn()` and a
//!   cloned `Available::Fn()` with one capability removed, then pass it to
//!   `Dispatch::TryWithPlan::Fn`; no environment variable or global mutation is
//!   needed.
//! - This slice registers every compiled descriptor row; there is no partial
//!   registration yet.
//! - The plan does not model runtime handle availability; `Available` is the
//!   compile-time capability set and context satisfaction is checked per
//!   dispatch.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Available;

pub mod Current;

pub mod Requirements;

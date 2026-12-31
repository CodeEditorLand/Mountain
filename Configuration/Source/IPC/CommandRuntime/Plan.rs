//! # LibraryMountain::IPC::CommandRuntime::Plan: runtime capability plan for a descriptor slice
//!
//! ## Contract
//!
//! - `Available::Fn::<S>()` returns the `Reactor::Capability::CapabilitySet` of
//!   capability ids whose native implementations are compiled and wired into
//!   `Runtime::Execute` for slice `S`.
//! - `Requirements::Fn::<S>()` maps every descriptor row of slice `S` to a
//!   `Reactor::Capability::Requirement { capability, fallback }`, so the
//!   descriptor table is the single source of truth for required capability ids
//!   and fallback policies.
//! - `Current::Fn::<S>()` lazily assembles the process-wide default plan from
//!   those requirements and the available capability set and returns the same
//!   `&'static Reactor::Capability::Plan` on every call for that slice.
//!
//! ## Compile time versus runtime
//!
//! Cargo features decide what code is compiled: `ReactorCommands` compiles the
//! file slice, `ReactorDomainCommands` the domain slice. With a slice on, all of
//! its descriptor-backed native implementations are compiled and registered, so
//! the default plan selects `Route::Native` for every row. A runtime plan
//! decides which compiled implementation is used and automatically selects the
//! declared fallback when a capability is absent; it never synthesizes missing
//! code.
//!
//! ## Limits
//!
//! - The default plan is immutable for the process lifetime. Tests assemble
//!   their own `Reactor::Capability::Plan` from `Requirements::Fn::<S>()` and a
//!   cloned `Available::Fn::<S>()` with one capability removed, then pass it to
//!   `Dispatch::TryWithPlan::Fn::<S>`; no environment variable or global
//!   mutation is needed.
//! - This slice registers every compiled descriptor row; there is no partial
//!   registration.
//! - The plan does not model runtime handle availability; `Available` is the
//!   compile-time capability set and context satisfaction is checked per
//!   dispatch.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Available;

pub mod Current;

pub mod Requirements;

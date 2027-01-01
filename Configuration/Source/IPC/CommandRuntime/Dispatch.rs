//! # LibraryMountain::IPC::CommandRuntime::Dispatch: plan-gated decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Try::Fn::<S>(wire, arguments)` is `TryWithPlan::Fn::<S>(wire, arguments,
//!   Plan::Current::Fn::<S>())`.
//! - `TryWithPlan::Fn::<S>(wire, arguments, plan)` is
//!   `TryWithContext::Fn::<S>(wire, arguments, plan,
//!   &ExecutionContext::Struct::Detached())`.
//! - `TryWithContext::Fn::<S>(wire, arguments, plan, context)` looks up the
//!   descriptor in slice `S`'s table and consults
//!   `plan.resolve(descriptor.capability)` before decoding or executing:
//!   - `Route::Native` -> admitted only when `S::Admits(descriptor.context,
//!     context)` holds (`Slice::Enum::Admits`), then decoded through
//!     `Decode::Fn::Fn::<S>` and dispatched through `Runtime::Dispatch::Fn`;
//!   - `Route::Legacy` (or a capability absent from the plan) -> `None` so the
//!     caller keeps the existing Echo dispatcher;
//!   - `Route::Unavailable` -> `Some(Err(..))` naming the wire and capability;
//!   - `Route::Degraded` -> `Some(Err(..))` naming the wire and capability
//!     because no degraded handler is registered;
//!   - an unsupported wire or a decode/validation error -> `None` /
//!     `Some(Err(error))` without dispatching.
//!
//! ## Limits
//!
//! - Only `Fallback::Legacy` has a callable alternative; `Fallback::Degraded`
//!   has no registered alternate handler and `Fallback::Unavailable` is a
//!   structured error.
//! - The context gate is slice-specific: the file slice admits detached
//!   contexts (its mutating commands fall back to the detached filesystem
//!   operations), the domain slice returns `None` for every row whose
//!   descriptor context need the carried context does not satisfy.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Try;

pub mod TryWithContext;

pub mod TryWithPlan;

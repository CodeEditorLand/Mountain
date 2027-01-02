//! # LibraryMountain::Environment::Language::ReactorProviders::Test: provider catalog and proactor tests
//!
//! ## Contract
//!
//! - Catalog tests pin the live fact-derived counts, mapped descriptors, plan
//!   coverage and structural gaps without any live extension host.
//! - Proactor tests cover bounded in-flight admission and overload, timeout,
//!   cooperative cancellation, completion routing order, missing
//!   provider/ext-host structured fallback versus legacy delegation, retry
//!   degradation and metrics.
//! - Every test runs on the one shared Tokio runtime
//!   (`ReactorProviders::Proactor::Shared::Get()`), never a per-test runtime;
//!   each proactor runtime is created inside that shared runtime.
//!
//! ## Limits
//!
//! - Tests use fake invokers only; no sidecar, Vine connection or Tauri
//!   application is started.
//! - The process-wide `Proactor::Runtime::Runtime::Shared()` test is monotonic
//!   on its cumulative counters.
//!
//! ## Hierarchy
//!
//! - `Catalog` covers the fact-derived provider catalog, registration wires and
//!   protocol descriptors.
//! - `Proactor` covers bounded in-flight admission, timeout, cancellation,
//!   completion routing, fallback, retries and the shared runtime.
//! - `Protocol` covers protocol wire detection and the protocol proactor path.
//! - `Registration` covers the derived snake-case provider registration wires.
//! - `Support` holds the shared fake invocation, invoker, polling and drop-flag
//!   fixtures.
//! - `Surface` covers the SurfaceDescriptor projection and its negative gate.

pub mod Catalog;

pub mod Proactor;

pub mod Protocol;

pub mod Registration;

pub mod Support;

pub mod Surface;

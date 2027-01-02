//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor: provider proactor runtime tests
//!
//! ## Contract
//!
//! - Covers bounded in-flight admission and overload, the single total timeout,
//! - explicit and drop cancellation, completion routing order, missing
//! - provider/ext-host fallback versus legacy delegation, `FileDecoration`
//! - admission, retry/degrade metrics and the process-wide shared runtime.
//!
//! ## Limits
//!
//! - Tests use fake invokers only; no sidecar, Vine connection or Tauri
//! - application is started.
//! - Every test runs on the one shared Tokio runtime
//! - (`ReactorProviders::Proactor::Shared::Get()`); the process-wide runtime
//!   test
//! - is monotonic on its cumulative counters.

pub mod CancellationByKey;

pub mod CompletionOrder;

pub mod FileDecorationFallback;

pub mod InFlightOverload;

pub mod MissingProviderExtHost;

pub mod RetryDegradeMetrics;

pub mod SharedRuntime;

pub mod TimeoutCancellation;

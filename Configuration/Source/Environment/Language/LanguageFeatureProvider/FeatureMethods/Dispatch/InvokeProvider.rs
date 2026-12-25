//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider: provider invocation over reverse-RPC
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Registration>, <Arguments>) -> Result<Value,
//!   Error_Common::Enum>`: resolves the exact `ExtHostLanguageFeaturesShape`
//!   method from the generated `Provide_Method` table (falling back to
//!   `$provide{ProviderType}` only when the table has no row and the provider
//!   kind has a single vanilla method) and forwards `Arguments` to the
//!   registration's sidecar through `ForwardCancellable`; a non-empty string at
//!   argument index 3 becomes the renderer request id; the task-local
//!   `ForwardRequestIdentifier` bound by the effect layer from the `$provide*`
//!   wire's cancellation token takes precedence.
//! - `MUST` refuse `CallHierarchy`/`TypeHierarchy` with
//!   `Error_Common::Enum::IPCError` when no generated method exists: those
//!   provider kinds have four direction-specific vanilla methods and no single
//!   `$provideCallHierarchy`/`$provideTypeHierarchy` wire name (mechanism:
//!   `ResolveMethod` `match`).
//! - `ForwardCancellable(<SideCarIdentifier>, <Method>, <Arguments>,
//!   <Cancellations>, <RequestIdentifier>) -> Result<Value,
//!   Error_Common::Enum>`: spawns the cancellable send with a 5 s timeout,
//!   registers the cancel sender under the request id when present and removes
//!   it when the forward finishes; dropping the future flips the watch signal
//!   through `CancelOnDrop`.
//! - Refuses a cancelled request, a Vine error and a task join error with
//!   `Error_Common::Enum::IPCError` (mechanism: `match` on the task outcome).
//!
//! ## Limits
//!
//! - Does not validate the reply; the side-car JSON value is returned as-is.
//! - Dropping the future before completion leaves the request-id entry in
//!   `Cancellations`; `CancelOperation` delivery is not guaranteed before the
//!   peer completes.

#[path = "InvokeProvider/Dispatch.rs"]
pub mod Dispatch;

#[path = "InvokeProvider/State.rs"]
pub mod State;

pub(crate) use Dispatch::ForwardCancellable::Fn as ForwardCancellable;

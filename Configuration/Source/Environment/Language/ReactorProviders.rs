//! # LibraryMountain::Environment::Language::ReactorProviders: provider operation proactors
//!
//! ## Contract
//!
//! - `Providers::Catalog` derives one `Descriptor` per provider kind from the
//!   Track registration table (`Registration::Const`), the generated Rest
//!   ownership rows (`MainThreadOwnership::Rows` for the camelCase `$register*`
//!   wires), the generated generated provider maps (`ILanguageFeaturesService`,
//!   `Provide_Method`, `RPC::METHODS`), the manifest-declared relay-only
//!   invocations (`Relay_Providers`, for example `FileDecoration`'s
//!   `$provideFileDecoration` on `ExtHostDecorations`) and the Rest
//!   registration facts (`vscode-api.json` / `vscode-dts.json` rows whose
//!   member is `register*Provider`). It also derives non-`ProviderType`
//!   protocol descriptors from the generated Rest `Proxies` table, the
//!   transport manifest reverse routes and generated `RPC::METHODS`.
//!   `Providers::Summary` reports the counts and every derivable structural
//!   gap; no provider list is hand-maintained.
//! - `Proactor::Runtime` runs provider invocations through
//!   `Reactor::Operation::Operations` on a bounded completion mailbox with
//!   bounded in-flight admission, one total timeout, cooperative cancellation,
//!   structured outcomes (`Delivered`/`Failed`/`Degraded`/`Gap`/`TimedOut`/
//!   `Cancelled`), metrics, a bounded routing ledger and a declared fallback
//!   policy (`Reactor::Capability::Fallback`) for missing providers or a
//!   missing extension host. `Invoke_Protocol` runs non-`ProviderType` protocol
//!   invocations through the same bounded runtime and validation.
//! - `Proactor::Runtime::Runtime::Shared()` owns the process-wide proactor on
//!   one shared Tokio runtime (`Proactor::Shared::Get()`); tests reuse that
//!   same runtime instead of building per-test runtimes.
//! - The opt-in hooks in `LanguageFeatureProvider` route real provider
//!   invocations (`InvokeProvider::Dispatch::Fn`) through the proactor and
//!   report missing-provider lookups in the `Forward` request paths. With the
//!   feature off those paths keep their original implementation unchanged.
//! - The opt-in hooks in `Protocols` route `AuthenticationProvider`'s
//!   `ExtHostAuthentication$*` requests, the language-model helpers'
//!   reverse-request protocol wires (`CollectChatModelIDs`),
//!   `CommentsProvider`'s request senders and the `MainThreadLanguageModels` AI
//!   settings-search `$startSearch` fan-out through `Invoke_Protocol` /
//!   `Invoke_Protocol_Within`; with the feature off those callers keep their
//!   original `ProxyCocoon` / `SendRequest` paths. Fire-and-forget provider
//!   notifications stay off the request proactor; with `ReactorBestEffort`
//!   compiled they are submitted verbatim to the bounded best-effort
//!   notification proactor and non-accepted outcomes are logged.
//! - A missing provider or extension host is either delegated to the existing
//!   provider path (`Fallback::Legacy`/`Degraded`) or returned as a structured
//!   `ProviderGap` error (`Fallback::Unavailable`); no path turns it into a
//!   silent empty-`Ok` reply.
//!
//! ## Limits
//!
//! - Opt-in behind `ReactorProviders`; existing provider paths remain the
//!   default when the feature is off.
//! - Registration API rows need `ReactorSchema` (embedded Rest facts) and
//!   invocation/feature surfaces need `Surface_Generated`; without those
//!   features the catalog still builds with zero rows from that source and
//!   reports the corresponding gaps.
//! - Descriptors are declared metadata derived from facts, not proof that a
//!   provider kind behaves equivalently to VS Code; generated routes stay
//!   `Fidelity::Unverified`.
//! - `InvokeProvider::Dispatch::Fn` (single-method provider invocations),
//!   `InvokeProviderMethod` (explicit-method calls such as hierarchy callbacks
//!   and `$provideFileDecoration`) and the `Forward` missing-provider branches
//!   are hooked for `ProviderType` kinds; resolve/release callbacks and the
//!   `ProvideRawValue` direct arm still use their existing paths. For
//!   non-`ProviderType` protocols only request/response wires are admitted by
//!   the proactor; fire-and-forget notifications keep their notification
//!   semantics (direct `SendNotification` with explicit error/log handling, or
//!   the bounded `ReactorBestEffort` notification proactor when compiled).
//! - Cancellation is cooperative at await points: dropping the `Invoke` future
//!   or the `Pending` handle cancels the operation and drops the provider
//!   future, which triggers the existing `CancelOnDrop` forward cancellation; a
//!   future that never yields cannot be preempted.

/// Provider descriptor catalog derived from Rest/generated facts and existing
/// provider registration tables.
pub mod Providers;

/// Completion-driven bounded provider operation proactor.
pub mod Proactor;

/// Opt-in hooks routing non-`ProviderType` provider protocol requests through
/// the shared proactor.
pub mod Protocols;

#[cfg(test)]
mod Test;

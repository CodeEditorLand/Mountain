//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle: resolve/release and inline-completion lifecycle state
//!
//! ## Contract
//!
//! - Tracks the language-feature provider lifecycle `ProviderRegistered ->
//!   ItemProvided -> ResolveRequested -> Resolved -> Released` in a
//!   process-local registry keyed by `(handle, kind, sessionId)`.
//! - `ProviderRegistered(<handle>, <kind>)` records a provider registration and
//!   clears any stale sessions for that handle;
//!   `ProviderUnregistered(<handle>)` removes the provider and every session
//!   and inline-completion list owned by it.
//! - `Reconcile(<IsRegistered>)` removes every provider, session and
//!   inline-completion list whose handle is no longer present in the live
//!   `LanguageProviders` map. `ProviderLookup::Lookup::ReconcileLifecycle::Fn` supplies the
//!   membership test, and `EnsureProvider` self-heals handles that reached the
//!   provider map through an RPC boundary (gRPC `RegisterProvider`,
//!   generic-notification dispatch, MainThread registration effects) instead of
//!   `Registration::RegisterProvider`.
//! - `RecordItem(<handle>, <kind>, <reply>)` extracts the extHost cache id from
//!   a provide reply (`x`, `cacheId`, `pid` or the first `_cacheId[0]` of an
//!   edit array; hierarchy arrays fall back to each item's `_sessionId`),
//!   records each session in the `ItemProvided` phase and returns the number of
//!   sessions recorded.
//! - `ResolveRequested(<handle>, <kind>, <sessionId>)` returns `false` when the
//!   provider handle is not registered or its kind differs; otherwise it moves
//!   the session to `ResolveRequested` (recording an out-of-order session with
//!   a warning when the caller skipped `ItemProvided`).
//! - `Resolved(<handle>, <kind>, <sessionId>)` moves the session to `Resolved`;
//!   `Released(<handle>, <kind>, <sessionId>)` moves it to `Released` and
//!   removes it.
//! - Inline-completion lists are tracked by `(handle, pid)` with the
//!   originating request id: `RecordInlineList`, `InlineListAlive`,
//!   `ReleaseInlineList` and `InlineRequestOf` let the caller validate
//!   `$handleInlineCompletion*` and `$freeInlineCompletionsList` callbacks and
//!   correlate the list with the `language:cancelRequest` id.
//! - `MUST` never hold the registry lock across an await: every function is
//!   synchronous and returns owned values.
//!
//! ## Limits
//!
//! - Process-local only: state is not persisted and is lost on restart.
//! - The registry is a `LazyLock<Mutex<...>>` static rather than
//!   `ApplicationState` state because the lifecycle is private to
//!   `LanguageFeatureProvider`.
//! - No time-based eviction: a session lives until it is released, its provider
//!   is unregistered, or `Reconcile` observes the handle missing from the live
//!   provider map (the next provider lookup, resolve/release or Sky
//!   language-feature IPC request runs that reconciliation), so a caller that
//!   never releases keeps its entry only while the provider stays registered.

pub mod Registry;
pub mod Types;

pub(crate) use Registry::Lifecycle::EnsureProvider::Fn as EnsureProvider;
pub(crate) use Registry::Lifecycle::LifecycleRegistry::Const as LifecycleRegistry;
pub(crate) use Registry::Lifecycle::ProviderRegistered::Fn as ProviderRegistered;
pub(crate) use Registry::Lifecycle::ProviderUnregistered::Fn as ProviderUnregistered;
pub(crate) use Registry::Lifecycle::Reconcile::Fn as Reconcile;
pub(crate) use Registry::Lifecycle::ReplySessionIdOf::Fn as ReplySessionIdOf;
pub(crate) use Registry::Lifecycle::SessionIdOf::Fn as SessionIdOf;
pub(crate) use Registry::Sessions::InlineListAlive::Fn as InlineListAlive;
pub(crate) use Registry::Sessions::InlineRequestOf::Fn as InlineRequestOf;
pub(crate) use Registry::Sessions::RecordInlineList::Fn as RecordInlineList;
pub(crate) use Registry::Sessions::RecordItem::Fn as RecordItem;
pub(crate) use Registry::Sessions::ReleaseInlineList::Fn as ReleaseInlineList;
pub(crate) use Registry::Sessions::Released::Fn as Released;
pub(crate) use Registry::Sessions::ResolveRequested::Fn as ResolveRequested;
pub(crate) use Registry::Sessions::Resolved::Fn as Resolved;
pub(crate) use Types::Kind::Enum as Kind;

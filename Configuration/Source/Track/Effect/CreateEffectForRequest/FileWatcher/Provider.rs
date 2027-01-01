//! # CreateEffectForRequest::FileWatcher::Provider: provider-scheme watch table
//!
//! ## Contract
//!
//! - `ProviderWatch::ProviderProviderWatch`: one provider-scheme watch started
//!   through the ext host's `$watch` (`Session`, `NumericSession`, `Handle`,
//!   `Scheme`, `Correlated`, `RootURI`).
//! - `ProviderWatches::Static` / `ProviderWatchMap::Fn`: process-wide table
//!   mapping the ext-host session key to its
//!   `ProviderWatch::ProviderProviderWatch`.
//! - `SessionKey::Fn(f64) -> String`: canonical `{:016x}` bit-pattern key.
//! - `NextProviderWatchSession::Static`: monotonic numeric session handed to
//!   `Bridge::Watch::Watch::Fn`.
//!
//! ## Limits
//!
//! - In-memory only; entries live for the process lifetime until `unwatch`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// One provider-scheme watch entry.
#[path = "Provider/ProviderWatch.rs"]
pub mod ProviderWatch;

/// Process-wide session-keyed provider watch table.
#[path = "Provider/ProviderWatches.rs"]
pub mod ProviderWatches;

/// Accessor for the provider watch table.
#[path = "Provider/ProviderWatchMap.rs"]
pub mod ProviderWatchMap;

/// Monotonic numeric provider-watch session counter.
#[path = "Provider/NextProviderWatchSession.rs"]
pub mod NextProviderWatchSession;

/// Canonical ext-host session map key.
#[path = "Provider/SessionKey.rs"]
pub mod SessionKey;

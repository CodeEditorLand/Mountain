//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Secrets: secret methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for `secrets.get`,
//!   `secrets.store`, `secrets.delete` and the MainThread secret-state methods
//!   `getPassword`, `setPassword`, `deletePassword` and `getKeys`.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `secrets.get` returns the stored value or `null` when absent;
//!   `secrets.store` and `secrets.delete` return `null`.
//! - `getKeys` calls `Secret::Provider::Trait::GetSecretKeys` on the workbench
//!   namespace and filters the `{ extensionId, key }` keys to the extension
//!   (`[]` when no key was written in this process); a provider failure
//!   resolves to `Err(String)`.
//! - Every arm delegates to `Common::Secret::Provider::Trait` under the
//!   workbench secret namespace (`Editor::Secrets::Namespace::Const`) with
//!   `Editor::Secrets::Key::Extension(extensionId, key)` keys, matching
//!   `context.secrets` and the `secrets:workbench` channel.
//! - `secrets.store`/`setPassword` and `secrets.delete`/`deletePassword`
//!   delegate to `Secret::Provider::Trait::StoreSecret`/`DeleteSecret`, which
//!   send `$onDidChangePassword({ extensionId, key })` to `cocoon-main` so the
//!   ext host fires `context.secrets.onDidChange({ key })`; the effect replies
//!   stay `null`.
//! - Refuses a method outside those three by returning `None` (mechanism:
//!   `match` in `Matches::Fn` and `CreateEffect::Fn`).
//! - Refuses a provider error by resolving the effect to `Err(String)`
//!   (mechanism: `Result` mapped through `match`/`Text`).
//!
//! ## Limits
//!
//! - Does not validate the key or extension identifier; missing fields fall
//!   back to `""` and `"unknown"` respectively.
//! - Does not distinguish a missing extension identifier from the literal
//!   `"unknown"`.
//! - The change notification is fire-and-forget and uses the `"unknown"`
//!   extension fallback for payloads that omit the identifier, so an omitted
//!   identifier never matches a real extension listener in the ext host.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//! Implementation detail: `Parameters::ExtractSecretKey::Fn` is a private
//! helper used only by `CreateEffect::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Secret method predicate.
#[path = "Secrets/Matches.rs"]
pub mod Matches;

/// Secret effect constructor.
#[path = "Secrets/CreateEffect.rs"]
pub mod CreateEffect;

/// Secret parameter helpers.
#[path = "Secrets/Parameters.rs"]
pub mod Parameters;

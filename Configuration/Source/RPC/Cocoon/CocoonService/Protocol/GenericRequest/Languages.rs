//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Languages: MainThread language tokenization handlers
//!
//! ## Contract
//!
//! - Declares `ComputeFullSyntaxHighlighting` and `TokensAtPosition`, the two
//!   `MainThreadLanguagesShape` tokenization queries Cocoon relays to Mountain.
//!   Both forward to Sky through `SendUserInterfaceRequest` so the upstream
//!   workbench `MainThreadLanguages` implementation tokenizes; Mountain owns no
//!   grammar engine for them.
//! - `ComputeFullSyntaxHighlighting::Fn` preserves the upstream `{ tokens: [{
//!   length, foreground, fontStyle }], colorMap }` result shape and
//!   `TokensAtPosition::Fn` preserves `{ type, range }` (or `null` when the
//!   upstream model lookup returns `undefined`).
//! - `MUST` await Sky's reply and turn a Sky error sentinel or relay failure
//!   into a `-32000` error frame instead of a fabricated result (mechanism:
//!   `SendUserInterfaceRequest` + `FileSystem::Result::Err`).
//!
//! ## Limits
//!
//! - Does not tokenize or classify tokens in Mountain; Sky calls the upstream
//!   `MainThreadLanguages.$computeFullSyntaxHighlighting` and
//!   `$tokensAtPosition` methods through the Rest accessor delegate.
//! - Neither method is claimed by the Track `Languages` domain; the explicit
//!   `Dispatcher::Routes` table owns them so they stay reachable regardless of
//!   generated `EffectClaims`.

/// Full-document TextMate syntax highlighting forwarded to Sky.
pub mod ComputeFullSyntaxHighlighting;

/// Token classification at one document position forwarded to Sky.
pub mod TokensAtPosition;

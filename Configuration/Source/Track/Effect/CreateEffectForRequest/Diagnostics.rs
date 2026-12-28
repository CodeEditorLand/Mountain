//! # CreateEffectForRequest::Diagnostics: the diagnostics methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: reads the generated `EffectClaims` table.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the Mountain-native task diagnostics effects
//!   `Diagnostic.Set` and `Diagnostic.Clear`, plus the ext-host compatibility
//!   wires `changeMany`, `clear` and `MainThreadDiagnosticsShape.clear` (the
//!   shape-qualified fallback Relay produces for the ambiguous `$clear` name).
//! - State machine: `OwnerMarkersSet` -> `MarkersChanged` -> `MarkersCleared`.
//!   The provider owns the per-owner URI->markers map; `Diagnostic.Set` applies
//!   the entry delta and then sends legacy `$acceptDiagnosticsChanged` (`{
//!   owner, uris, entries }`, where `entries` is `[[uriComponents, markers],
//!   ...]`) to Cocoon for the changed URIs, with the post-update full marker
//!   DTOs from state (severity, 1-based range, message, source, code, tags,
//!   relatedInformation and origin are preserved). `changeMany` (the ext-host
//!   collection path) stamps `origin: "extHost0"` on markers that carry no
//!   origin; the fan-out reads every owner's markers for the changed URIs and
//!   omits markers whose origin is the reporting ext host, mirroring vanilla
//!   `MainThreadDiagnostics`'s origin filter so the ext host's own collection
//!   and `_generated_mirror` do not both hold the same markers.
//!   `Diagnostic.Clear` snapshots the
//!   owner's prior URIs before clearing and sends an `entries` pair for every
//!   one of them (the remaining markers from other owners, or an empty array
//!   when none remain), so Cocoon's `ExtHostDiagnostics.$acceptMarkersChange`
//!   deletes or refreshes each mirror entry and fires `onDidChangeDiagnostics`
//!   once per changed URI.
//! - Cocoon's `Protocol/Reverse` maps both the legacy
//!   `$acceptDiagnosticsChanged` payload and the vanilla workbench
//!   `$acceptMarkersChange` payload (`[[uriComponents, markers], ...]`) to
//!   `ExtHostDiagnostics.$acceptMarkersChange`.
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//! - `URI::ChangedURIKeysOf::Fn` and `URI::URIComponentsOf::Fn` derive changed
//!   URI keys and tagged URI components; `Origin::ExtHostOrigin::Const` and
//!   `Origin::StampExtHostOrigin::Fn` own the `extHost0` origin stamp;
//!   `Mirror::MirrorPairsFor::Fn` and `Mirror::NotifyDiagnosticsChanged::Fn`
//!   build and send the Cocoon mirror fan-out.
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification; its result is ignored.
//! - A failed provider call does not fan out to Cocoon (no state changed).
//! - The post-update marker snapshot is read after `SetDiagnostics`; a
//!   concurrent write to the same owner between the two reads can make the
//!   delta reflect the later state for that URI.

#[path = "Diagnostics/Matches.rs"]
pub mod Matches;

#[path = "Diagnostics/CreateEffect.rs"]
pub mod CreateEffect;

#[path = "Diagnostics/URI.rs"]
pub mod URI;

#[path = "Diagnostics/Origin.rs"]
pub mod Origin;

#[path = "Diagnostics/Mirror.rs"]
pub mod Mirror;

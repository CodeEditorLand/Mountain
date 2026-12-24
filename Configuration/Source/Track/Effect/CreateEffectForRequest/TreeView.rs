//! # LibraryMountain::Track::Effect::CreateEffectForRequest::TreeView: tree-view methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for the `$tree:` prefix and the
//!   `tree.` prefix.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$tree:register`/`tree.register` (including
//!   `registerTreeDataProvider`), `tree.unregister`/`tree.dispose` (including
//!   `$tree:unregister`/`$tree:dispose`/`disposeTree`), `tree.reveal`/
//!   `$tree:reveal`, `$tree:refresh`/`tree.refresh`, `setMessage`, `setTitle`,
//!   `setBadge`, `resolveDropFileData` and `logResolveTreeNodeFailure`; returns
//!   `None` otherwise. The last two also accept their bare Relay spellings
//!   (`resolveDropFileData`, `logResolveTreeNodeFailure`).
//!   `$tree:resolveDropFileData` forwards `(destinationViewId, requestId,
//!   dataItemId)` to Sky on `sky://tree-view/resolveDropFileData` through
//!   `SendUserInterfaceRequest` and returns Sky's reply (`{ buffer: base64 }`
//!   or `null`).
//! - Register/unregister delegate wholly to `TreeView::Provider::Trait`: the
//!   provider stores/removes `ActiveTreeViews` and emits
//!   `sky://tree-view/create`/`dispose` once (this effect does not emit a
//!   second copy). `tree.reveal`/`$tree:reveal` normalize the positional
//!   `[viewId, itemHandle, options]` or object `{ viewId, itemHandle|handle|
//!   elementHandle|element, options }` shape and call
//!   `Provider::RevealTreeItem`, which emits `sky://tree-view/reveal` with `{
//!   viewId, itemHandle, options }`.
//! - `MUST` claim both the `$`-prefixed internal spelling and the dotted public
//!   spelling for register and unregister/dispose so neither falls through.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses a provider error by returning `Err(String)` (mechanism: `Result`
//!   mapped through `map_err`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$tree:*` or `tree.*` method fails in the dispatcher.
//! - Does not report provider emit failures to the caller; `tree.reveal` logs
//!   and returns `null`, and register/unregister propagate the provider error.
//! - Does not call the provider for an empty `ViewID` in unregister; it returns
//!   `null`.
//! - `$tree:resolveDropFileData` depends on Sky's request-id drop-file cache
//!   (`Bridge.ts` retains each `asFile()` entry until the drop settles); when
//!   Sky is unavailable or has no matching file the effect logs and answers
//!   `null`, which Cocoon turns into an ext-host `.buffer` failure rather than
//!   a byte payload.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.

#[path = "TreeView/Matches.rs"]
pub mod Matches;

#[path = "TreeView/CreateEffect.rs"]
pub mod CreateEffect;

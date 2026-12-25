//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace: workspace methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for `applyEdit`,
//!   `showTextDocument`, `window.showTextDocument`, `window.revealRange`,
//!   `$updateWorkspaceFolders`, `updateWorkspaceFolders`,
//!   `Workspace.UpdateWorkspaceFolders`, `getWorkspaceFolderLocations`,
//!   `Workspace.GetWorkspaceFolderLocations`, `Workspace.RequestResourceTrust`,
//!   `Workspace.IsResourceTrusted`, `requestResourceTrust`,
//!   `isResourceTrusted`, `Workspace.RequestWorkspaceTrust`,
//!   `requestWorkspaceTrust`, `Workspace.Save`, `Workspace.SaveAs`, `save`,
//!   `saveAll`, `Workspace.SaveAll`, the MainThread workspace methods
//!   `checkExists`, `loadCertificates`, `lookupAuthorization`,
//!   `lookupKerberosAuthorization`, `resolveProxy`, `resolveDecoding`,
//!   `resolveEncoding`, `validateDetectedEncoding` and the canonical-URI /
//!   edit-session-identity provider registrations.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `FolderLocations::SendWorkspaceFolderLocations::Fn` builds the
//!   `IWorkspaceFolderLocationsDto[]` batch and sends
//!   `ExtHostWorkspace$acceptWorkspaceFolderLocations`; `Uri::UrlFromValue::Fn`
//!   parses a URI-shaped value into a URL.
//! - `applyEdit` round-trips through `sky://workspace/applyEdit` and refuses a
//!   Sky error by returning `Err(String)` (mechanism: `map_err`).
//! - `showTextDocument`, `Workspace.Save`, `Workspace.SaveAs` and `saveAll`
//!   return `null` or the input URI when Sky does not answer; they do not
//!   propagate Sky errors.
//! - `Workspace.RequestWorkspaceTrust` / `requestWorkspaceTrust` route through
//!   `Workspace::Provider::Trait::RequestWorkSpaceTrust` and return the boolean
//!   answer; `Workspace.RequestResourceTrust` / `requestResourceTrust` route
//!   through the same prompt and return `{ "trusted": <answer> }`;
//!   `Workspace.IsResourceTrusted` / `isResourceTrusted` route the parsed
//!   resource URI through `Workspace::Provider::Trait::IsResourceTrusted`
//!   (falling back to `IsWorkSpaceTrusted` when no URI is present) and return
//!   `{ "trusted": <answer> }` (the provider answers from workspace trust; no
//!   per-resource store).
//! - A trust transition inside `RequestWorkSpaceTrust` also emits the Cocoon
//!   notifications `$onDidGrantWorkspaceTrust` and
//!   `$onDidChangeWorkspaceTrustedFolders`, so the effect arms make
//!   `workspace.onDidGrantWorkspaceTrust` /
//!   `workspace.onDidChangeWorkspaceTrustedFolders` reach extensions in
//!   addition to the `sky://workspace/trustChanged` renderer event.
//! - `Workspace.Save` fires `document.willSave` (1.5 s timeout) before
//!   `sky://workspace/save` and `$acceptModelSaved` afterwards. It also reads
//!   the `saveAs` flag from `$save(uri, { saveAs })` (second positional
//!   argument or object field): when true it sends `sky://workspace/saveAs`
//!   instead, so `vscode.workspace.saveAs(uri)` targets the requested URI under
//!   a new name. The Sky answer is normalized to a URI payload object for
//!   Cocoon's `URI.revive` and used for `$acceptModelSaved`.
//! - `registerCanonicalUriProvider` / `registerEditSessionIdentityProvider`
//!   store the provider handle, scheme and owning sidecar in
//!   `MainThread.Services.CanonicalUriProviders` /
//!   `.EditSessionIdentityProviders` through the Workspace provider trait; the
//!   matching unregister arms remove the entry whose `handle` matches.
//!   `$updateWorkspaceFolders` also announces each added folder to the
//!   registered edit-session identity provider
//!   (`$onWillCreateEditSessionIdentity`, `$getEditSessionIdentifier`, and
//!   `$provideEditSessionIdentityMatch` against known identities).
//! - `getWorkspaceFolderLocations` (the wire name of
//!   `MainThreadWorkspaceShape.$getWorkspaceFolderLocations`, a void request)
//!   sends `ExtHostWorkspace$acceptWorkspaceFolderLocations` with one `{
//!   folder, locations: [{ uri, name }] }` row per workspace folder and returns
//!   `null`; each folder's own URI is its only location because Mountain has no
//!   `FolderLocationService`. `Workspace.GetWorkspaceFolderLocations` keeps
//!   returning the flat `{ index, name, uri }` snapshot. Updating the workspace
//!   folders re-sends the same locations batch after
//!   `UpdateWorkSpaceFoldersAndNotify`.
//! - Refuses a method outside the list by returning `None` (mechanism: `match`
//!   in `Matches::Fn` and `CreateEffect::Fn`).
//!
//! ## Limits
//!
//! - Does not query OS resource trust or per-resource trust; the resource
//!   methods use the workspace trust answer.
//! - Does not fire `document.willSave` or `$acceptModelSaved` for a direct
//!   `Workspace.SaveAs` request (the `$save(..., { saveAs: true })` path
//!   through `Workspace.Save` does fire them).
//! - Does not return a full `TextEditor` from `showTextDocument`; Sky resolves
//!   with a `{ uri, viewColumn }` stub.
//! - Skips workspace folder additions with an unparseable URI or invalid DTO.
//! - Folder locations are derived from the folder URIs only: no resolver
//!   contributes additional or renamed locations, and a folder-location change
//!   is only pushed when `$getWorkspaceFolderLocations` is requested or the
//!   folder set changes, not when a resolver's answer would change.
//! - Provider registration/unregistration only updates Mountain state; the
//!   reverse canonical-URI and edit-session identity requests run from
//!   `WorkspaceProvider::IsResourceTrusted` and the folder-addition paths.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Workspace method predicate.
#[path = "Workspace/Matches.rs"]
pub mod Matches;

/// Workspace effect constructors.
#[path = "Workspace/CreateEffect.rs"]
pub mod CreateEffect;

/// Workspace folder-location notifications.
#[path = "Workspace/FolderLocations.rs"]
pub mod FolderLocations;

/// Workspace URI helpers.
#[path = "Workspace/Uri.rs"]
pub mod Uri;

//! # LibraryMountain::Environment::Workspace::WorkspaceProvider: workspace and edit provider traits
//!
//! ## Contract
//!
//! - `Workspace::Provider::Trait for MountainEnvironment`: folder enumeration,
//!   URI matching, workspace trust, `FindFilesInWorkSpace` (bounded cache with
//!   2.5 s TTL and single-flight dedup) and `OpenFile`.
//! - `Workspace::EditApplier::WorkspaceEditApplier for MountainEnvironment`:
//!   emits `sky://editor/applyEdits` per URI and splices edits to disk for URIs
//!   not in the document mirror.
//! - `ClearFindFilesCache()`: drops every cached find-files result.
//! - `MUST NOT` hold a `std::sync::MutexGuard` across an `.await` in
//!   `FindFilesInWorkSpace` (single-flight role is resolved before awaiting).
//! - Refuses an empty include pattern or no workspace folders with
//!   `Ok(vec![])`, an invalid glob with `Error_Common::Enum::InvalidArgument`
//!   (mechanism: `GlobBuilder` `Result`/`map_err`), and an `OpenFile` emit
//!   failure with `UserInterfaceInteraction`.
//! - Workspace trust is enabled by the stock workbench trust flow on every
//!   shell (the workbench web configuration enables `enableWorkspaceTrust`, no
//!   settings policy forces `security.workspace.trust.enabled` off, and boot no
//!   longer presets trust true); this owner backs the extension-API trust
//!   effect path (`Workspace.RequestWorkspaceTrust`,
//!   `Workspace.IsResourceTrusted`, `isResourceTrusted`) and starts untrusted,
//!   like the stock workbench.
//! - `IsWorkSpaceTrusted` and `RequestWorkSpaceTrust` hydrate an explicit
//!   persisted decision for the current workspace through
//!   `WorkspaceProvider::Trust::ApplyWorkspaceTrustBridge` (the stock
//!   renderer's `content.trust.model.key` list first, then Mountain's
//!   `workspace.trust.<workspaceIdentifier>` key) before answering; a persisted
//!   `false` overrides the default trust flag.
//! - `PersistWorkspaceTrust` writes `workspace.trust.<id>` and mirrors the
//!   decision into the renderer's `content.trust.model.key` list
//!   (`PublishWorkspaceTrustBridge`). `WatchWorkspaceTrustBridge` (installed in
//!   the Tauri setup hook) listens to `sky://storage/changed` for that key and
//!   mirrors a decision taken in the stock dialog into `WorkspaceState`, global
//!   storage and the extension-host trust notifications.
//! - `RequestWorkSpaceTrust` returns `Ok(true)` immediately when the workspace
//!   is already trusted; otherwise it prompts through
//!   `UserInterface::Provider::Trait::ShowMessage` with the caller's `message`
//!   and `buttons` (defaulting to "Trust Workspace" / "Don't Trust"), stores
//!   the answer through `WorkspaceState::SetTrustStatus`, persists it to global
//!   memento storage, emits `sky://workspace/trustChanged` and returns it. A
//!   dismissed prompt is `false`; a prompt failure propagates as
//!   `UserInterfaceInteraction`.
//! - On a trust transition `RequestWorkSpaceTrust` also sends the Cocoon
//!   notifications `$onDidGrantWorkspaceTrust` (only for false -> true) and
//!   `$onDidChangeWorkspaceTrustedFolders` (every transition), so
//!   `workspace.onDidGrantWorkspaceTrust` and
//!   `workspace.onDidChangeWorkspaceTrustedFolders` reach extensions;
//!   `IsWorkSpaceTrusted` sends the same pair when hydrating a persisted
//!   decision changes the in-memory flag.
//! - The extended `workspace` surface is backed where state exists:
//!   `GetWorkSpaceFile` and `GetRootPath` derive from the folder/config state,
//!   `GetTextDocuments` serialises the open-document mirror,
//!   `GetWorkSpaceFolder`/`AsRelativePath` use folder-boundary matching,
//!   `IsResourceTrusted` answers from workspace trust, `FindTextInFiles`
//!   delegates to `Search::WorkbenchSearch::TextSearch`,
//!   `CreateFileSystemWatcher` registers through `RegisterFilteredWatcher` with
//!   the caller's per-kind ignore flags, and `UpdateWorkspaceFolders` replaces
//!   a folder range through `WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify`.
//! - `GetRootPath` selects the single-folder scope through
//!   `GetWorkspaceScope::Fn(None, <folder URIs>)` before converting the URI to
//!   a native path: an empty or multi-root list answers `None`, and a single
//!   non-`file` folder has no native path. The configuration is deliberately
//!   not passed, so a workspace file with exactly one folder still answers that
//!   folder's path.
//! - `RegisterFileSystemProvider` delegates to
//!   `FileSystem::Provider::Trait::RegisterFileSystemProvider`, which records
//!   the scheme → handle/capabilities entry in
//!   `Environment::FileSystemProvider::Registry`; the workspace trait has no
//!   unregister counterpart (`UnregisterFileSystemProvider` lives on
//!   `FileSystem::Provider::Trait`).
//! - The remaining provider-registration surface records real state:
//!   `RegisterTextDocumentContentProvider` and
//!   `RegisterRemoteAuthorityResolver` delegate to
//!   `LanguageFeature::Registry::ContractRegistryTrait::RegisterProvider`;
//!   `RegisterTaskProvider` stores the handle/type in `Feature.Tasks`;
//!   `RegisterNotebookSerializer` stores the serializer in
//!   `MainThread.Notebooks.Serializers`; the search, tunnel, canonical-URI,
//!   edit-session-identity, port-attributes, timeline, workspace-timeline and
//!   AI-text-search providers are stored in their `MainThread.Services`
//!   registries; `OpenTunnel` mints a tunnel id from `NextTunnelID` and
//!   `GetTunnels` returns the stored descriptors.
//! - `RegisterTunnelProvider` stores the provider handle and sidecar under the
//!   `TunnelProvider` `provider` entry; that entry's presence is the one
//!   tunnel-provider activity fact
//!   (`AsExternalURI::Tunnel::TunnelProviderActive` reports activity from it
//!   and `TunnelProviderSideCar` reads its `sidecar`, default `cocoon-main`),
//!   so no separate `active` flag exists. `RegisterRemoteAuthorityResolver`
//!   stores the resolver prefix/handle record through the language-feature
//!   provider registry.
//! - Remote identity is read from the one `RemoteAuthority` owner (`Authority`
//!   for the full authority, `Name` for the upstream `getRemoteName` prefix);
//!   the workspace provider does not parse `VSCODE_REMOTE_NAME` itself.
//! - Canonical-URI and edit-session-identity providers are real reverse
//!   callers: `ProvideCanonicalURI(URI, TargetScheme)` sends
//!   `ExtHostWorkspace$provideCanonicalUri` for the provider registered under
//!   the URI scheme and is invoked by `IsResourceTrusted` for non-`file`
//!   schemes (workspace-trust canonicalization);
//!   `GetEditSessionIdentifier(Folder)`, `MatchEditSessionIdentity(Folder,
//!   Identity1, Identity2)` and `WillCreateEditSessionIdentity(Folder,
//!   Timeout)` send `ExtHostWorkspace$getEditSessionIdentifier`,
//!   `ExtHostWorkspace$provideEditSessionIdentityMatch` and
//!   `ExtHostWorkspace$onWillCreateEditSessionIdentity`; the last three plus
//!   `AnnounceWorkspaceFolderIdentity` run when workspace folders are added
//!   (Track `$updateWorkspaceFolders`, `UpdateWorkspaceFolders` and Cocoon's
//!   `update_work_space_folders`). Each provider registry entry carries a
//!   `state` transition (`registered` -> `requested` -> `replied`/`matched` or
//!   `failed`) and the last request/reply fields.
//!   `UnregisterCanonicalURIProvider` and
//!   `UnregisterEditSessionIdentityProvider` remove the entry whose `handle`
//!   matches the unregistered provider.
//! - The typed and proposed workspace surface is backed by state:
//!   `GetWorkSpaceFolders`/`ResolveWorkSpaceFolder` return typed
//!   `DTO::WorkspaceFolder` values; `GetTextDiff` computes a line-level LCS
//!   diff over the open-document mirror or the on-disk file and fills
//!   character-level `InnerChanges` for every hunk's paired lines (UTF-16
//!   columns, zero-based `{ start, end }` positions); `Decode`/`Encode` support
//!   utf8, utf16le and latin1; `FindFiles2` fans out over
//!   `FindFilesInWorkSpace`; `ApplyEditSequence` applies each step through
//!   `ApplyWorkSpaceEdit`; `GetRemoteExecServer` answers `None` for a local
//!   authority and an unavailable descriptor otherwise;
//!   `InvokeFileSearchProvider`/`InvokeTextSearchProvider` run the local
//!   workspace walk/search for the `file` scheme and, for a registered
//!   non-`file` scheme, forward to the owning extension host over the
//!   `search.provideFileSearchResults`/`search.provideTextSearchResults`
//!   reverse routes with `{ handle, session, query }` and collect the streamed
//!   `$handleFileMatch`/`$handleTextMatch` batches into the returned
//!   `Vec<URL>`/`Value`; an unregistered scheme returns `FeatureNotAvailable`
//!   and a transport failure returns `IPCError`; every
//!   `OnWill*`/`OnDid*`/`OnDidChangeTunnels` subscription records its
//!   `ListenerHandle` through `SubscriptionProvider`.
//! - `RunWillFileOperation(Operation, Files)`: runs the
//!   `workspace.onWill*Files` participants before a real file operation. It
//!   sends `$onWillRunFileOperation` to `cocoon-main` with the real
//!   `FileOperation` (0 create, 1 delete, 2 move, 3 copy), the file entries (`{
//!   uri }` for create/delete/copy, `{ oldUri, newUri }` for move) and
//!   `files.participants.timeout` (default 5 s), applies the returned text
//!   edits through `ApplyWorkSpaceEdit`, and returns the participant extension
//!   names. The operation then runs and the existing `$acceptDid*Files`
//!   notifications stay unchanged.
//!
//! ## Limits
//!
//! - Trust persistence covers the workspace as a whole (not individual
//!   resources): the decision is stored under a workspace-identifier key in
//!   global memento storage and is written through the debounced storage path.
//!   No workspace (`NO_WORKSPACE`) stores no decision.
//! - Hydration happens when a workspace-trust provider method runs, not eagerly
//!   at boot; before the first call, readers of
//!   `WorkspaceState::GetTrustStatus` see the default flag (untrusted).
//! - The stock renderer persists its grant under `content.trust.model.key`
//!   (`IWorkspaceTrustInfo` `uriTrustInfo` entries, URI components shape); this
//!   owner mirrors that list into `WorkspaceState` through
//!   `WatchWorkspaceTrustBridge` and its own `workspace.trust.<id>` decision
//!   into the list through `PublishWorkspaceTrustBridge`. URI matching is
//!   case-insensitive and only on the current workspace folder/configuration
//!   URIs; trust of parent folders recorded by the stock dialog is honoured
//!   through the parent-prefix rule.
//! - `GetWorkSpaceFolderInfo` matches by URI path boundary (a trailing `/`
//!   after the folder URI, case-insensitive on Windows), not by resolving `..`
//!   segments or comparing filesystem canonical paths.
//! - `FindFilesInWorkSpace` deduplicates results by URI string after sorting,
//!   so overlapping walk roots yield one entry per file.
//! - `ApplyWorkSpaceEdit` reports per-URI disk failures through `Ok(false)`
//!   rather than an `Err`.
//! - `IsResourceTrusted` is workspace-level, not per-resource.
//! - Non-`file` search-provider invocation is reverse-bridged per registered
//!   scheme: a missing registration returns `FeatureNotAvailable` and a
//!   transport error returns `IPCError` (no `ProviderInvocation` stub). The
//!   extension host's streamed batches are matched by `(handle, session)` and
//!   the session is drained for a short quiet period after the `$provide*`
//!   request settles (bounded by a hard maximum) before it is removed; the
//!   workspace trait has no cancel or `clearCache` call.
//! - `GetRemoteExecServer` never reports an available exec server; the local
//!   host has none and remote authorities answer `Available: false` (no remote
//!   executor host owner exists; the caller-supplied authority is answered as
//!   given, not re-read from `RemoteAuthority`).
//! - `GetTextDiff` pairs lines positionally inside each hunk for its
//!   character-level `InnerChanges` (a pure insertion/deletion hunk has none)
//!   and does not detect moves (`Moves` stays empty even when `computeMoves` is
//!   requested); it falls back to one coarse change block with
//!   `MayBeIncomplete` when either changed remainder exceeds 2000 lines.
//! - `CreateFileSystemWatcher` always registers a recursive watcher; its
//!   numeric handle is allocated from the provider-handle counter and the
//!   per-kind ignore flags are carried in the `WatchFilter`.
//! - The `OnWill*`/`OnDid*`/`OnDidChangeTunnels` overrides record listener
//!   handles in the reserved `SubscriptionProvider` registry, which is
//!   bookkeeping only; real will-event delivery is the out-of-band
//!   `RunWillFileOperation` call made by the native file handlers, and did
//!   events stay on the existing `$acceptDid*Files` notifications.
//! - `RunWillFileOperation` applies text-edit participants only: file-operation
//!   edits (`oldResource`/`newResource`) in a participant `WorkspaceEdit` are
//!   dropped, and a participant edit failure is logged without blocking the
//!   real file operation.
//! - The will request is not cancellable: it carries no per-request
//!   cancellation token, fails open at `timeout + 5 s`, and returns an empty
//!   participant list immediately when `cocoon-main` is not connected.
//! - `ProvideCanonicalURI` returns `None` when no provider is registered for
//!   the URI scheme or the reverse request fails; `IsResourceTrusted` then
//!   keeps the original URI (trust itself stays workspace-level, so the
//!   canonical URI does not change the answer). Edit-session identity requests
//!   are best-effort: a missing provider, transport failure or empty identity
//!   yields no identity, and `AnnounceWorkspaceFolderIdentity` only compares
//!   identities already recorded for other folders of the same scheme (no
//!   incoming edit-session payload exists in Land yet).

pub mod Cache;

pub mod Contract;

pub mod Documents;

pub mod GetRootPath;

pub mod GetWorkspaceScope;

pub mod Methods;

pub mod Operations;

pub mod Registration;

pub mod Search;

pub mod ParseWorkspaceFile;

pub mod ToWorkspaceFolders;

pub mod Trust;

#[cfg(test)]
mod Test;

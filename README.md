<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Mountain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Mountain?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Mountain?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Mountain?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Mountain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Mountain?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Mountain?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Mountain?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Mountain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Mountain?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Mountain?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Mountain?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Mountain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Mountain/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Mountain/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Mountain/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Mountain**][Mountain] ⛰️

The Native `Rust`/`Tauri` Desktop Shell for Land 🏞️

> **The RAM tax is not optional.** `VS Code` with a medium project: 500 MB to
> 1.5 GB of RAM. Three open windows means three `Chromium` renderer processes,
> each carrying a full heap. Every OS interaction crosses a serialized JSON IPC
> pipe.

_"Where `Electron` takes 200 ms to open a dialog, [`Mountain`][Mountain] ⛰️
takes 2."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Mountain/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Mountain.svg)](https://crates.io/crates/Mountain)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[<img src="https://editor.land/Image/Tauri.svg" width="14" alt="Tauri" />](https://tauri.app/)
[![Tauri Version](https://img.shields.io/badge/Tauri-v2-blue.svg)](https://tauri.app/)
[![gRPC](https://img.shields.io/badge/gRPC-tonic-blueviolet.svg)](https://github.com/hyperium/tonic)

**[Rust API Documentation](https://rust.documentation.mountain.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Getting Started](#getting-started)
9. [Security](#security)
10. [Compatibility](#compatibility)
11. [API Reference](#api-reference)
12. [Related Documentation](#related-documentation)
13. [License](#license)
14. [Changelog](#changelog)
15. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Mountain**][Mountain] ⛰️ is the primary `Tauri` v2 application and native
`Rust` backend for the [**Land**][Land] 🏞️ Code Editor. It implements the
abstract service `trait`s defined in the [`Common`][Common] 🧑🏻‍🏭 crate, hosts the
[`Vine`][Vine] 🌿 `gRPC` server on `127.0.0.1:50051`, manages application state,
dispatches `Tauri` commands and orchestrates the [`Cocoon`][Cocoon] 🦋 and
[`Air`][Air] 🪁 sidecars.

`Electron` ships an entire `Chromium` renderer per window, each carrying a full
heap. Every OS interaction crosses a serialized JSON IPC pipe.
[**Mountain**][Mountain] ⛰️ replaces that with a single `Rust` binary backed by
`Tauri` - OS-level native calls, a work-stealing scheduler ([`Echo`][Echo] 📣),
and a `gRPC`-based sidecar protocol. The result: dialogs open in 2 ms instead of
200, and memory usage is a fraction of `Electron`'s.

[`Mountain`][Mountain] ⛰️ is what makes Land feel native. It opens the window,
manages menus and dialogs, reads and writes files, runs the integrated terminal,
and powers search, source control and debugging. It also keeps secrets in the
operating system keychain and saves application state between sessions.

For `VS Code` users, [`Mountain`][Mountain] ⛰️ provides the backend services the
workbench expects. The file explorer, settings, extension gallery, terminal,
debugging and source control all talk to [`Mountain`][Mountain] ⛰️ through
[`Wind`][Wind] 🍃 and [`Vine`][Vine] 🌿. The extension host runs beside it as
[`Cocoon`][Cocoon] 🦋, which [`Mountain`][Mountain] ⛰️ starts and supervises.
[`Cocoon`][Cocoon] 🦋 is the default single-process `Node.js` host of the
vanilla `extensionHostProcess.js` compiled by [`Rest`][Rest] ⛱️; the
`CocoonChild` (`LAND_EXTHOST_CHILD=1`), `WebWorker` and `Stdio` hosting variants
remain available.

[`Mountain`][Mountain] ⛰️ also handles updates through [`Air`][Air] 🪁 and keeps
the editor's state safe when windows close or crash.

**Plane / Owner** - Product plane, owner [`Mountain`][Mountain] ⛰️: consumes
Maintain-owned generated tables (`Maintain Codegen Transport`/`Protocol`/
`LanguageFeatureSurface` ->
`Configuration/Generated/Surface/{RPC,ILanguageFeaturesService}.rs` and
`Configuration/Generated/Transport/{Manifest,SurfaceDescriptor}.rs`)
and typed `Store::Derived` rows; never reads `Research/Keys`, driver crates or
`Research/` artifacts; boundary audited by `Boundary`
(`Configuration/Source/Boundary/`).

The whole crate lives under `Configuration/`: `Configuration/Source/` is the
crate root, `MountainComposition`
(`Element/Mountain/Composition/Configuration/Source/Library.rs`) is the ordered
build pipeline, `Configuration/Build.rs` is the thin Tauri hook,
`Configuration/Generated/Surface/` holds the surface tables
[`Maintain`][Maintain] 💪🏻's
`Maintain Codegen Transport`/`Protocol`/`LanguageFeatureSurface` generators emit,
and `Configuration/Generated/Transport/SurfaceDescriptor.rs` is the canonical
surface projection whose `Override` rows win over the generated rows. `Configuration/Source/Path.rs` delegates the surface path roots and
manual source/tile-id mapping to `Common::Surface::Path` (keeping
[`Mountain`][Mountain] ⛰️'s public constants and extractors), and
`Configuration/Source/Surface.rs` walks the derived tables the build script
writes into `Configuration/Generated/Rest/`.

**[`Mountain`][Mountain] ⛰️ is engineered to:**

1. **Be the Native Core** - Act as the primary `Rust` application, leveraging
   `Tauri` to create a lightweight, cross-platform windowing and `WebView` host.
2. **Provide High-Performance Services** - Implement the abstract service
   `trait`s defined in the [`Common`][Common] 🧑🏻‍🏭 crate, offering native-speed
   implementations for filesystem I/O, process management, secure storage, and
   more.
3. **Orchestrate Sidecars** - Reliably launch, manage, and communicate with the
   [`Cocoon`][Cocoon] 🦋 (`Node.js`) extension host sidecar and the optional
   [`Air`][Air] 🪁 daemon. [`Cocoon`][Cocoon] 🦋 connects to
   [`Mountain`][Mountain] ⛰️'s [`Vine`][Vine] 🌿 server on `127.0.0.1:50051`;
   [`Mountain`][Mountain] ⛰️ connects to [`Cocoon`][Cocoon] 🦋's own gRPC server
   on `127.0.0.1:50052` as `cocoon-main`, and to [`Air`][Air] 🪁 on
   `[::1]:50053` as `air-main`.
4. **Power the User Interface** - Serve as the backend for the [`Wind`][Wind] 🍃
   layer, responding to requests via `Tauri` commands and pushing state updates
   via `Tauri` events (`Configuration/Source/IPC/SkyEmit.rs`).
5. **Compile the Derived Tree** - Compile the tables the build script derives
   from `Knowledge.redb` and, behind `Surface_Generated` / `Surface_Override`,
   the `FeatureSurface` rows `Maintain Codegen LanguageFeatureSurface` emits and
   [`Mountain`][Mountain] ⛰️ overrides.

---

## Key Features ⛰️

- **Declarative Effect System.**

    Built on a `Rust` `ActionEffect` system defined in the [`Common`][Common] 🧑🏻‍🏭
    crate. Business logic is described as declarative, composable effects,
    executed by a central `ApplicationRunTime`
    (`Configuration/Source/RunTime/ApplicationRunTime`). Every incoming request
    (from [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋, or internal triggers) maps
    to an effect that the runtime executes with retry and timeout semantics
    (`Configuration/Source/RunTime/Execute/RunWithRetry.rs`,
    `Configuration/Source/RunTime/Execute/RunWithTimeout.rs`). `Track`
    (`Configuration/Source/Track/`) routes requests from the frontend, sidecars,
    UI and webviews into effects; the generated `EffectClaims` table
    (`Store::Upstream::EffectClaim` / generated SurfaceDescriptor Effect rows)
    gates sidecar methods through `Track::SideCarRequest`.

- **`gRPC`-Powered IPC.**

    Hosts a `tonic`-based `gRPC` server ([`Vine`][Vine] 🌿) on the loopback
    interface at `127.0.0.1:50051` (`NetworkMountainPort` in `.env.Land`,
    default 50051). It provides a high-performance communication channel for the
    [`Cocoon`][Cocoon] 🦋 extension host, [`Air`][Air] 🪁 and the renderer.
    `Proto/Vine.proto` declares the services: `MountainService`
    (`ProcessCocoonRequest`, `SendCocoonNotification`, `CancelOperation`,
    `OpenChannelFromCocoon`), `CocoonService` (`ProcessMountainRequest`,
    `SendMountainNotification`, `CancelOperation`, `OpenChannelFromMountain`),
    and `RendererService` (`Call`, `Notify`, `Cancel`, `OpenStream`, `Watch`).
    `Configuration/Source/Vine/Server/Initialize.rs` mounts all three on one
    authenticated router: the per-session `VINE_AUTH_TOKEN` is sent in the
    `x-vine-auth-token` metadata key, optional TLS is enabled with
    `MOUNTAIN_ENABLE_TLS`, the router is loopback-only, and
    `Server::accept_http1(true)` plus `gRPCWebLayer` accept binary gRPC-Web over
    HTTP/1.1 (the text variant is refused with 415). [`Cocoon`][Cocoon] 🦋
    connects to [`Mountain`][Mountain] ⛰️ on `127.0.0.1:50051`
    (`MOUNTAIN_GRPC_PORT`); [`Mountain`][Mountain] ⛰️ connects to
    [`Cocoon`][Cocoon] 🦋's own gRPC server on `127.0.0.1:50052`
    (`NetworkCocoonPort`) as `cocoon-main`, and to [`Air`][Air] 🪁 on
    `[::1]:50053` as `air-main`.

- **Centralized State Management.**

    Utilizes a thread-safe, `Tauri`-managed `ApplicationState`
    (`Configuration/Source/ApplicationState/State/ApplicationState`) as the
    single source of truth for the entire application's state, from open
    documents to provider registrations. `DTO`, `Internal` and `State` tiers
    separate wire shapes, persistence and live state. State is persisted to disk
    via `Memento` save/load
    (`Configuration/Source/ApplicationState/Internal/Persistence`) with
    corruption recovery and validation
    (`Configuration/Source/ApplicationState/Internal/Recovery`).
    `ApplicationState::GetWorkSpaceIdentifier` hashes the configuration path or
    first workspace folder URI to a 16-hex-digit id, or returns
    `"NO_WORKSPACE"`.

- **Native PTY Management.**

    Implements a full-featured integrated terminal service by spawning and
    managing native pseudo-terminals (`PTY`) using the `portable-pty` crate. It
    includes shell integration scripts under `scripts/shell-integration/`
    (`bash.rc`, `zsh.zsh`, `fish.fish`, `powershell.ps1`) and the
    `ZSHrc.template` helper at
    `Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template`, a
    per-terminal `VSCODE_NONCE` for trusted OSC 633 env reports, environment
    collection, and terminal state serialization for hot reload.

- **Secure Storage Integration.**

    Leverages the native OS keychain via the `keyring` crate to securely store
    sensitive data like authentication tokens, API keys, and extension secrets.

- **Robust Command Dispatching.**

    `Configuration/Source/Command/{Bootstrap, Composition, Registry, Relay}`
    composes the command surface. A central `Track` dispatcher routes all
    incoming requests from [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋, and
    `Webview` panels to the appropriate native `Environment` provider or
    `ActionEffect`, with permission validation and security-event audit logging
    (`Configuration/Source/IPC/TauriIPCServer/Security/PermissionManager`).
    `_workbench.pickWorkspaceFolder` is native in
    `Configuration/Source/Command/Bootstrap.rs`; workbench commands are relay
    routes when `Capability/CommandRelay` is composed.

- **Extension Management.**

    `Configuration/Source/ExtensionManagement/{Enablement, Gallery, Scanner, VSIXInstaller}`
    covers discovery, manifest parsing, enablement and VSIX installation for
    `VS Code`-compatible extensions. The `Gallery` client is platform-aware
    (selects the host/requested target platform and orders versions
    accordingly), VSIX installation is atomic, and enablement is scoped (global
    vs workspace). Installation verifies a published SHA-256 when the gallery
    metadata or install request carries one (`Verify_SHA256`); CMS/PKCS#7
    signature verification is not implemented and a request that requires it is
    refused with `SignatureUnsupported` through `Verify_Signature` rather than a
    silent pass.
    `Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock`
    provides one exclusive `extensionLock:acquire`/`release` lock per extension
    id across windows. It includes NLS (National Language Support) resolution
    and default configuration merging. The build pipeline ensures
    `extensions.manifest.json` is produced with the bundle resources; at runtime
    `Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache`
    reads it and falls back to `ScanAndPopulateExtensions`, and
    `ExtensionsGetInstalled` caches results per `ExtensionTypeFilter` and scan
    generation.

- **Storage Scopes and Updates.**

    `Configuration/Source/Environment/Transport/StorageProvider` persists global
    and workspace mementos with debounced atomic writes and emits
    `sky://storage/changed`. It enforces a 64 MB scope quota and an 8 MB
    per-extension quota (key prefix before `:` or `/`), compresses large values
    (above 4 KiB), migrates a `$land.schemaVersion` marker, supports per-key
    TTL, binary values, atomic batch transactions, and extension sync-key
    registration/export (local only: [`Mountain`][Mountain] ⛰️ has no
    [`Air`][Air] 🪁 transport for the payload). The shutdown save path flushes
    both debouncers. The storage handlers
    (`Configuration/Source/IPC/WindServiceHandlers/Editor/Storage/Operations`)
    keep the scope split (`StorageGet`/`StorageSet` workspace,
    `StorageDelete`/`StorageKeys` global, item/update calls resolve scope from
    the request), expose `StorageIsUsed` for path-in-storage checks, and apply
    multi-item inserts/deletes to the resolved scope (queuing debounced writes;
    no atomicity or ordering across entries).

- **Providers and Workspace Trust.**

    Provider lookup
    (`Configuration/Source/Environment/Language/LanguageFeatureProvider/ProviderLookup`)
    matches selectors by language, scheme and pattern; the workspace provider
    prompts for trust through the UI when a workspace is not yet trusted (and
    emits `sky://workspace/trustChanged`); file watching uses the real `notify`
    provider with per-`(handle, path, kind)` debounce and watcher deduplication.
    The canonical-URI and edit-session-identity providers are real reverse
    callers: `WorkspaceProvider.ProvideCanonicalURI` sends
    `ExtHostWorkspace$provideCanonicalUri`, and
    `AnnounceWorkspaceFolderIdentity` sends `$onWillCreateEditSessionIdentity`,
    `$getEditSessionIdentifier` and `$provideEditSessionIdentityMatch` on folder
    additions. `TerminalProvider` injects shell-integration scripts
    (bash/zsh/fish/pwsh) with a per-terminal `VSCODE_NONCE` carried to
    [`Sky`][Sky] 🌌 as `shellIntegrationNonce` and clears provider phase rows on
    reconnect; `WindowProvider` emits the dedicated `sky://quickpick/hide` /
    `sky://input-box/hide` channels; webview serializer options are forwarded
    through the [`Common`][Common] 🧑🏻‍🏭 trait's `Options` parameter, stored on the
    registration and emitted as `options` on `sky://webview/registerSerializer`.
    The workspace-save target is wired (`Workspace.rs` routes the `saveAs` flag
    to `sky://workspace/saveAs` and normalizes the returned URI);
    `MainThreadEditors` keeps only its snippet and argument helper leaves: the
    generated MainThread ownership gate refused every editor/tab/inset wire
    method (the stock renderer owns the flow), so the refused
    `closeTab`/`closeGroup` arms are gone and Mountain emits neither
    `sky://editor/tab-close` nor `sky://editor/tab-group-close`;
    `CommentsProvider::CommentsSnapshot` answers `sky:comments:snapshot`;
    `MainThreadNotebooks` stores kernel DTOs and affinity and emits
    `sky://notebook/kernel-registered|updated|removed|affinity`;
    `EnvironmentProvider::ResolveLanguage`/`ResolveURIScheme` feed
    `InitializationData`; `TerminalProvider` sends `$acceptDefaultProfile` at
    [`Cocoon`][Cocoon] 🦋 connect (`SendDefaultProfileAtInit`);
    `Providers::AsExternalUri` returns the shared `Components` reply and opens
    tunnels on demand; SCM provider, group and resource state is owned by the
    stock renderer `MainThreadSCM` (Mountain keeps no SCM mirror:
    `Configuration/Source/Command/SourceControlManagement/Status/GetAllSourceControlManagementState.rs`
    returns empty maps, and
    `Configuration/Source/VSCodeAPI/scm/createSourceControl.rs` is the pure
    `createSourceControl` decision tile), while `UpdateSourceControl` and
    `RegisterInputBox` exist only as declarations on `Common`'s
    `SourceControlManagement::Provider` trait with no Mountain implementation;
    and `NativeHost::HostMisc` runs Linux `notify-send` for
    `nativeHost:showToast`.

- **Provider and Bridge Limits.**

    `Configuration/Source/Environment/Transport/IPCProvider` exposes the
    `IPC::Provider::Trait` notification and request/reply surface only:
    payload-chunk streaming and sidecar-to-main requests are not provider-level
    operations ([`Vine`][Vine] 🌿's multiplexer provides transport-level
    streaming and `Vine::Server` handles sidecar-to-main requests);
    provider-level streaming needs a [`Vine`][Vine] 🌿 proto/trait extension.
    `Configuration/Source/Environment/Interface/WebviewProvider` treats custom
    protocols as navigation-policy state, cannot capture screenshots/thumbnails
    (Tauri 2.13 exposes no screenshot API) and models offline mode as provider
    state plus a content-script event. Chat and language-model state is not
    pushed to [`Sky`][Sky] 🌌: there is no `sky://chat/*` or
    `sky://languageModel/*` channel. The stock renderer owns
    `MainThreadChatAgents2`/`MainThreadChatSessions`/`MainThreadLanguageModels`/
    `MainThreadLanguageModelTools`/`MainThreadEmbeddings` (Cocoon raw-relays the
    ext-host frames), [`Sky`][Sky] 🌌 installs no chat bridge, and
    [`Mountain`][Mountain] ⛰️ keeps no chat family or chat/LM contract provider.
    The stock workbench reads its own services and calls back into the extension
    host through [`Cocoon`][Cocoon] 🦋 reverse routes (`ExtHostChatAgents2$*`,
    `ExtHostChatProvider$*`, `ExtHostLanguageModelTools$*`, ...), with
    `sky://aiSettingsSearch/*` the one LM family that has a live [`Sky`][Sky] 🌌
    listener. Land ships no chat model backend or `defaultChatAgent`, so the
    workbench keeps chat setup, entitlements and the chat view hidden unless an
    installed extension contributes a participant with its own model provider.
    Profile content is not wired end to end (`MainThreadServices`'s
    `SendReadProfile`/`SendSaveProfile` have no caller), and
    `CustomEditorProvider`'s inline-diff/side-by-side-diff helpers have no
    Sky/workbench consumer; its outline, navigation, reveal and view-state
    helpers are driven by Sky's custom-editor reviver through the
    `webview.customEditor.*` effects (see their Limits).

- **Lifecycle and Native Dialogs.**

    The system tray (`Configuration/Source/Binary/Host/Tray`) installs a real
    Show/Hide/Quit menu, tooltip and click handlers;
    `Configuration/Source/Shim/NativeBus` delegates `dialog:showOpenDialog`,
    `dialog:showSaveDialog` and `dialog:showMessageBox` to the native dialog
    implementation; [`Mountain`][Mountain] ⛰️ and [`Air`][Air] 🪁 adopt
    [`Vine`][Vine] 🌿's `ConnectionLimit` (bounded accept stream,
    `MaxConnections`, `ConnectionTimeout`) for their gRPC servers.

- **Over-the-Air Updates.**

    Integrated update system using the [`Air`][Air] 🪁 daemon for checking,
    downloading, and applying application updates with progress reporting and
    automatic restart. [`Air`][Air] 🪁 is an optional dependency: it compiles in
    only behind the `AirIntegration` feature (`AirIntegration = ["dep:Air"]`).
    `Spawn=0` or `Spawn=false` skips the sidecar, and every failure path leaves
    the workbench running without [`Air`][Air] 🪁.

- **Work-Stealing Execution.**

    [`Echo`][Echo] 📣 is the work-stealing scheduler the runtime and the request
    path share, so a blocking native call on one task does not stall the others.

- **Private Networking.**

    [`Mist`][Mist] 🌫️ gives Land its own private DNS so components find each
    other locally (`*.editor.land`), and a WebSocket transport for the optional
    direct [`Sky`][Sky] 🌌↔extension-host path. The Hickory-backed DNS server is
    opt-in: the `MistDNS` feature (off by default) compiles it in and
    `MistDNS=Enabled` starts it at runtime. The [`Mist`][Mist] 🌫️ WebSocket
    transport is likewise opt-in: the `MistWebSocket` feature compiles it in and
    `TierWebSocket=Mist` starts it at runtime (default `Disabled`).

- **Derived FeatureSurface Tree.**

    `Surface_Generated` compiles the surface tree Maintain emits
    (`Configuration/Generated/Surface/`: `ILanguageFeaturesService.rs`, `RPC.rs`)
    and the canonical transport surface projection
    (`Configuration/Generated/Transport/SurfaceDescriptor.rs`). `ProviderLookup`
    resolves a `ProviderType` through the generated `ILanguageFeaturesService`
    map and `TileSet` precedence (`TileSet::Query::Find`), then dispatches
    through `Tile::Layer::Handle` → the winning `TileSet` layer (manual →
    `RPC::Family` → `Override` → `Generated`) → `Relay::Handle`.
    `Surface_Override` serves the projected override rows
    (`Surface::Projection::Surfaces::Override_Rows()`; `SurfaceDescriptor` rows
    whose `RowState` is `Override`): an override row wins over the generated row
    for the same surface. Both are part of the default product build;
    `--no-default-features` builds omit them and fall back to the unconditional
    manual tiles plus `Relay`.

- **[`Cocoon`][Cocoon] 🦋 Bridges.**

    `Vine.CocoonService/ProcessMountainRequest` is dispatched by
    `Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher.rs`:
    an explicit `Routes` table handles fs, commands, dialogs, window, workspace,
    secrets, call/type hierarchy, provider acknowledgements
    (`registerUriHandler`, `registerTaskProvider`, `registerFileSystemProvider`,
    ...), `asExternalUri` and decoration-change notifications; any other method
    falls back to `Track::SideCarRequest::Fn` for methods claimed by
    `EffectClaims`. An unclaimed method answers `-32601` ("Method '<method>' not
    found"). Handler atoms read parameters through
    `Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Parameters.rs`,
    which accepts both the object shape and the MainThread positional-array
    shape ([`Cocoon`][Cocoon] 🦋's `RelayParameters` normalizes the common
    methods to objects). `cocoon:notify` / `cocoon:request`
    (`Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/{Notify,Request}.rs`)
    forward Sky/Wind calls to `cocoon-main` (one-way notify, or a request with a
    5 s connect wait and 30 s reply timeout). The command relay is async:
    `_workbench.pickWorkspaceFolder` is native in
    `Configuration/Source/Command/Bootstrap.rs` and workbench commands are relay
    routes when `Capability/CommandRelay` is composed. At launch,
    `Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs`
    writes `CocoonInitData.json` (workspace folders, extensions, environment
    paths and `landConfiguration` carrying configuration data/keys) and passes
    its path to [`Cocoon`][Cocoon] 🦋 as `LAND_INIT_DATA_FILE`.
    [`Cocoon`][Cocoon] 🦋's default hosting path is a single-process `Node.js`
    host of the vanilla `extensionHostProcess.js` compiled by [`Rest`][Rest] ⛱️;
    the `CocoonChild` (`LAND_EXTHOST_CHILD=1`), `WebWorker` and `Stdio` hosting
    variants remain available for opt-in configurations.

- **Parity Gates.**

    The `ProviderLookup` suite verifies ProviderLookup resolution against the
    canonical `SurfaceDescriptor` `Surface` family rows and the generated
    feature map. Every `VSCodeAPI/<namespace>/<member>` surface is classified by
    `DeriveTransport::Transport::Project::ExtensionAPI` from the typed
    `ExtensionAPI/Policy.rs` rows and the manual-tile contracts: 221 classified
    members are 47 `Native` (manual tiles with a `Resolve` effect), 3 `Relay`
    (manual tiles with a `Relay` effect: `workspace/applyEdit`,
    `workspace/openTextDocument`, `workspace/saveAll`), 170 `Discard` with typed
    `StockExtHost:*` reasons (events, registrations, factories, plain members)
    and 1 explicit `Passthrough` (`VSCodeAPI/env/openExternal`,
    `HostBoundary:OpenExternal`). `SurfaceRows::Ensure` emits `Generated/` rows
    (one per typed surface, `Provider` `Passthrough`, state `ProductTile`) and
    `Override/` rows (state `ProductTile`, row kind `Override`, typed `Reason`
    and `Evidence`); no `SurfaceNative` replay row is fabricated. The `Override`
    rows win over the generated rows. Generated `RPC.rs` matches
    [`Vine`][Vine] 🌿's generated `RPC.rs`. [`Mountain`][Mountain] ⛰️ gates
    cover `RPC_Route_Gate`, `RPC_Dispatch`, `ProviderLookup` and `Boundary`.

- **Path Scheme and Surface Walker.**

    `Common::Surface::Path` owns the surface path roots and the manual
    `Configuration/Source/` and `Configuration/Generated/Rest/` table paths;
    `Common::Surface::Identity` owns the surface id grammar. Surface rows
    resolve from the manual tiles and the canonical
    `Generated_Transport_SurfaceDescriptor` projection
    (`Configuration/Generated/Transport/SurfaceDescriptor.rs`, written by
    `Maintain Codegen Transport`), which carries every `Generated/` and
    `Override/` surface row, not per-surface generated or override files.
    [`Mountain`][Mountain] ⛰️'s `Configuration/Source/Path.rs` delegates to both
    while keeping its public constants and extractors.
    `Configuration/Source/Surface.rs` is the forward pass over
    `Configuration/Generated/Rest/<Name>.rs`. Each file is a store (an
    unexpanded `Table!` invocation holding the rows) plus the walker that
    expands them into `TABLE`, `DIGEST`, `COUNT`, `ALL`, `Walk` and the table's
    lookup. The build settlement loop folds the expanded text back until the set
    settles.

- **Build-Time Generation.**

    `MountainComposition` is one ordered pipeline
    (`Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs`):
    prewarm the environment from every `.env.Land*` overlay, emit the editor
    model, track model, cfg flags, agent directories, constants, Tauri config,
    lifecycle and effect claims, settle registries, verify protocol authority,
    channel mirror and claims, configure Tauri, emit tier defaults/features,
    profile and telemetry, emit the directives, then ensure the extension
    manifest. The emitters live under
    `Element/Mountain/Composition/Configuration/Source/` (`Config/`, `Fact/`,
    `Model/`, `Registry/`, `Tauri/`, `Pipeline/`). Tables are written to
    `Configuration/Generated/Rest/` - the generated tree under
    `Configuration/` - never to Cargo's `OUT_DIR`. `Configuration/Build.rs`
    compiles the `.ts`/`.cts` sources through OXC into `OUT_DIR`, runs the
    `MountainComposition` build-script leaf composition, and calls
    `tauri_build::build()` unless building docs or a Tauri dev run.

- **Tauri Configuration and Permissions.**

    `tauri.conf.json` declares the `app.trayIcon` entry and a per-directive CSP
    (`default-src 'self' land:`, `trusted-types`); `permissions/default.toml`
    allows the app commands (the source of truth is the `invoke_handler` block
    in `Configuration/Source/Binary/Main/Entry/Window/Build.rs`); production
    `bundle.externalBin` points at `Binary/node` (Tauri bundles the staged
    `Binary/node-<target-triple>`); the tracked `createUpdaterArtifacts` is
    `false`, and `Maintain`'s `TauriConfigOverride` emits
    `bundle.createUpdaterArtifacts: true` with `plugins.updater` (endpoints,
    pubkey, passive Windows install mode) from the single `binary.updater` owner
    in `.vscode/land-config.json` only when it is enabled with a non-empty
    pubkey and endpoints, so unsigned builds never demand
    `TAURI_SIGNING_PRIVATE_KEY`; the runtime `tauri-plugin-updater` registration
    is gated behind the opt-in `TauriUpdater` feature (off by default until the
    offline registry carries `minisign-verify`/`osakit`), while the workbench
    update surface remains the `update:*` IPC handlers; and
    `Configuration/Build.rs` uses the Cargo/Tauri defaults rather than custom
    command manifests.

- **Projected Editor Primitives.**

    `Configuration/Source/Editor.rs` consumes the generated `Model` type and its
    operations, produced from the `Editor` plan in `Knowledge.redb` by the build
    pipeline into `Configuration/Generated/Rest/EditorModel.rs`. The generated
    module carries one struct per selected type and one function per realised
    member; a member the projection did not support is named in
    `<Type>::UNSUPPORTED` instead of being emitted.

- **Tier Gating.**

    Tier values arrive as build-time sentinels and are baked into the
    `OUT_DIR/EnvironmentSnapshot.rs` table bound by `LandFixTier::Baked` through
    `Hosted::Environment::Baked::Snapshot`. `LandFixTier` prints one
    ISO-timestamped boot banner listing every tier key the build discovered. The
    `Shim` layer (`Gate`, `NativeBus`, `SwallowMap`) is gated behind the
    `TierShim` environment variable (default `None`, zero overhead). Tier
    features are declared in `Cargo.toml` and emitted by the build pipeline
    (`Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs`).

---

## Core Architecture Principles 🏗️

| Principle                       | Description                                                                                                                                                                                                                                                                                                                                         | Key Components                                                                                                                             |
| ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| **Implementation of Contracts** | Implement the abstract service `trait`s from [`Common`][Common] 🧑🏻‍🏭, providing concrete logic for the application's architecture.                                                                                                                                                                                                                    | `Configuration/Source/Environment/*` providers                                                                                             |
| **Separation of Concerns**      | Isolate service logic into distinct `Environment` provider modules, each responsible for a specific domain (e.g., `FileSystemProvider`, `DocumentProvider`).                                                                                                                                                                                        | `Configuration/Source/Environment/*`, `Configuration/Source/Command/*`                                                                     |
| **Declarative Logic**           | Express complex operations as `ActionEffect`s, executed by `ApplicationRunTime` - composable, testable, and robust.                                                                                                                                                                                                                                 | `Configuration/Source/RunTime/*`, `Configuration/Source/Track/*`, [`Common`][Common] 🧑🏻‍🏭                                                    |
| **Centralized State**           | Maintain a single, thread-safe `ApplicationState` struct managed by `Tauri` for data consistency across the entire application.                                                                                                                                                                                                                     | `Configuration/Source/ApplicationState/*`                                                                                                  |
| **Secure & Performant IPC**     | Use `gRPC` for all communication with the [`Cocoon`][Cocoon] 🦋 sidecar, ensuring a well-defined and high-performance API boundary.                                                                                                                                                                                                                 | `Configuration/Source/Vine/*`, `Configuration/Source/RPC/*`, `Configuration/Source/Transport/*`                                            |
| **UI-Backend Decoupling**       | Interact with [`Wind`][Wind] 🍃 exclusively through asynchronous `Tauri` commands and events, keeping the backend UI-agnostic.                                                                                                                                                                                                                      | `Configuration/Source/Binary/*`, `Configuration/Source/IPC/*`                                                                              |
| **Source Over Generated**       | A surface resolves manual tile → `RPC::Family` → override row → generated row → `Relay` Passthrough fallback: manual tiles under `Configuration/Source/` win over the projected override rows (`SurfaceDescriptor` rows with `RowState: Override` in `Configuration/Generated/Transport/SurfaceDescriptor.rs`), which win over the generated rows in the same canonical SurfaceDescriptor projection. | `Configuration/Source/Path.rs`, `Configuration/Source/Surface.rs`, `Configuration/Generated/Transport/SurfaceDescriptor.rs`, `Configuration/Generated/Surface/*` |
| **Product-Plane Boundary**      | Keep research keys, driver crates and local classification ledgers out of the product build; scan generated row counts and silent nulls.                                                                                                                                                                                                            | `Configuration/Source/Boundary/*`                                                                                                          |
| **Build Is the Authority**      | One build script runs one ordered pipeline; every generated table lands in `Configuration/Generated/Rest/` beside the code that walks it, and every input is declared with `rerun-if-changed`.                                                                                                                                                      | `Configuration/Build.rs`, `Element/Mountain/Composition/Configuration/Source/*`                                                            |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef mountain fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef cocoon   fill:#d0d8ff,stroke:#4a6fa5,stroke-width:2px,color:#001050;
    classDef wind     fill:#cce8ff,stroke:#2980b9,stroke-width:2px,color:#00304a;
    classDef common   fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,stroke-dasharray:5 5,color:#0a3a0a;
    classDef ipc      fill:#fff3c0,stroke:#f39c12,stroke-width:1px,stroke-dasharray:5 5,color:#5a3e00;
    classDef air      fill:#e0f4ff,stroke:#2471a3,stroke-width:1px,stroke-dasharray:5 5,color:#001a30;
    classDef generated fill:#e8f8ff,stroke:#1f9ed1,stroke-width:1px,stroke-dasharray:5 5,color:#003544;

    subgraph MOUNTAIN["Mountain ⛰️ - Native Rust/Tauri Backend"]
        direction TB
        subgraph INIT["Binary/ - App Lifecycle"]
            TauriRuntime["Tauri Window & WebView 🚀"]:::mountain
            AppState["ApplicationState 🗄️"]:::mountain
        end
        subgraph DISPATCH["Track/ - Request Dispatcher"]
            TrackDispatcher["Track Dispatcher 🔀"]:::mountain
            EchoScheduler["Echo Work-Stealing Scheduler ⚡"]:::mountain
        end
        subgraph RUNTIME["RunTime/ - Effect Engine"]
            AppRunTime["ApplicationRunTime ⚙️"]:::mountain
            EnvProviders["Environment/ Providers\n(FS \ Terminal \ SCM \ UI \ Storage...)"]:::mountain
        end
        subgraph IPC_LAYER["IPC/ - Tauri IPC Server"]
            WindHandlers["WindServiceHandlers 🔌"]:::ipc
            SkyEmit["SkyEmit - sky:// emit"]:::ipc
        end
        subgraph VINE_LAYER["Vine/ - gRPC Layer"]
            VineServer["Vine gRPC Server (tonic) 🌿"]:::ipc
        end
        subgraph RPC_LAYER["RPC/ - gRPC Handlers"]
            CocoonRPC["CocoonService generic RPCs"]:::mountain
        end
        subgraph BUILD["MountainComposition - Build Pipeline"]
            Emitters["Element/Mountain/Composition/Configuration/Source/ - Config \ Fact \ Model \ Registry \ Tauri \ Pipeline"]:::generated
        end
        CommonCrate["Common 🧑🏻‍🏭 - Traits & DTOs 📐"]:::common

        TauriRuntime --> WindHandlers
        WindHandlers --> TrackDispatcher
        TrackDispatcher --> AppRunTime
        AppRunTime --> EnvProviders
        EnvProviders -.implements.-> CommonCrate
        AppState --- AppRunTime
        VineServer --> CocoonRPC
        CocoonRPC --> TrackDispatcher
        EchoScheduler --- AppRunTime
    end

    subgraph CLIENTS["Clients"]
        SkyWind["Sky / Wind - UI WebView 🍃🌌"]:::wind
        CocoonHost["Cocoon - Node.js Extension Host 🦋"]:::cocoon
    end

    subgraph EXTERNAL["External"]
        MaintainTables["Maintain 💪🏻 - Generated/Surface + Transport SurfaceDescriptor"]:::generated
        Air["Air 🪁 - AirIntegration"]:::air
        Mist["Mist 🌫️ - private DNS + WebSocket"]:::air
    end

    TauriRuntime -- hosts --> SkyWind
    SkyWind -- tauri::invoke --> WindHandlers
    SkyEmit -- sky:// events --> SkyWind
    CocoonHost -- gRPC 127.0.0.1:50051 --> VineServer
    VineServer -- gRPC 127.0.0.1:50052 --> CocoonHost
    MaintainTables -- Configuration/Generated/Surface + Transport SurfaceDescriptor --> MOUNTAIN
    MOUNTAIN -- AirClient gRPC --> Air
    MOUNTAIN -- private DNS + WebSocket --> Mist
```

**Connection paths:**

| Path                                                          | Protocol                                                        | Use Case                                                                                  |
| ------------------------------------------------------------- | --------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌 → [`Mountain`][Mountain] ⛰️ | `tauri::invoke` (IPC) + `sky://` events                         | UI command dispatch and event push                                                        |
| [`Cocoon`][Cocoon] 🦋 → [`Mountain`][Mountain] ⛰️             | `gRPC` over loopback, `127.0.0.1:50051` (`NetworkMountainPort`) | Extension host ↔ native service calls                                                     |
| [`Mountain`][Mountain] ⛰️ → [`Cocoon`][Cocoon] 🦋             | `gRPC` over loopback, `127.0.0.1:50052` (`NetworkCocoonPort`)   | State updates, progress, output channels                                                  |
| [`Mountain`][Mountain] ⛰️ → [`Wind`][Wind] 🍃                 | `sky://` Tauri events (`Configuration/Source/IPC/SkyEmit.rs`)   | Real-time UI state synchronization                                                        |
| [`Mountain`][Mountain] ⛰️ → [`Air`][Air] 🪁                   | `AirClient` gRPC (`AirIntegration`), `[::1]:50053`              | OTA update checks and file downloads                                                      |
| [`Mountain`][Mountain] ⛰️ → [`Mist`][Mist] 🌫️                 | Private DNS + WebSocket transport                               | `*.editor.land` resolution and optional [`Sky`][Sky] 🌌↔extension-host IPC                |
| [`Maintain`][Maintain] 💪🏻 → [`Mountain`][Mountain] ⛰️         | Generated tables (checked in)                                   | `Configuration/Generated/Surface/` rows and the `Configuration/Generated/Transport/SurfaceDescriptor.rs` projection |
| Environment providers → [`Common`][Common] 🧑🏻‍🏭                 | `trait` implementation                                          | Abstract service contracts fulfilled natively                                             |

---

## Key Components 🧩

| Component                     | Path                                            | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ----------------------------- | ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry                 | `Configuration/Source/Library.rs`               | Module index, `lib` + `staticlib` crate types, `pub fn main` for embedders.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Binary Root                   | `Configuration/Source/Main.rs`                  | The `[[bin]]` target's own root: one call into the library, so the two targets never share a file.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Assembly                      | `Configuration/Source/Assembly.rs`              | Element assembly wiring.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Template                      | `Configuration/Source/Template.rs`              | [`Mountain`][Mountain] ⛰️'s local `M!` lexeme shapes (numeric and float parameter extraction).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Path                          | `Configuration/Source/Path.rs`                  | Delegates the surface path roots and manual source/tile-id mapping to `Common::Surface::Path`, keeping [`Mountain`][Mountain] ⛰️'s public API.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Surface                       | `Configuration/Source/Surface.rs`               | Derived-table store and walker over `Configuration/Generated/Rest/<Name>.rs`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Tile                          | `Configuration/Source/Tile.rs`                  | Manual tile registry (`Registry::Tiles::Const`, `Registry::Known::Fn`, `Handle`, `Evidence_Of`, `Evidence_Errors`, `Path_Errors`) over the manual tiles in `VSCodeAPI/` and `ExtHostRPC/`; `RPC::Family` serves every `ExtHostRPC/...` surface.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| TileSet                       | `Configuration/Source/TileSet.rs`               | Generic surface layer rows (`TileSet`, `Manual`, `RPC`, `Override`, `Generated`, `Contains`, `Find`, `Each`, `Layer`, `First`); preserves manual → RPC family → Override → Generated precedence.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| FactTable                     | `Configuration/Source/FactTable.rs`             | Generic Rest-fact row sets (`FactTable` markers for `AgentDirectories`, `Constants`, `TauriConfig`, `Lifecycle`, `EffectClaims`, `Freezes`, `Commands`, `Environment`, `Terminals`; `Rows`, `Walk`, `Find`, `Contains`, `Count`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Relay                         | `Configuration/Source/Relay.rs`                 | Generic `Passthrough` relay tile: forwards a generated `Passthrough` row to [`Cocoon`][Cocoon] 🦋 over [`Vine`][Vine] 🌿, applied after Override and Generated `Native` replay.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Boundary                      | `Configuration/Source/Boundary.rs`              | Product-plane boundary gate: forbidden research keys/deps/files/ledgers, silent nulls, Maintain Codegen Transport SurfaceDescriptor generated rows non-empty and 0 legacy candidate rows, Product plane declared.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Editor                        | `Configuration/Source/Editor.rs`                | Native editor primitives realised from the generated `Configuration/Generated/Rest/EditorModel.rs`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| LandFixTier                   | `Configuration/Source/LandFixTier.rs`           | Boot tier banner listing every tier key the build discovered (baked `OUT_DIR/EnvironmentSnapshot.rs` table bound through `Hosted::Environment::Baked::Snapshot`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Build Pipeline                | `MountainComposition`, `Configuration/Build.rs` | Ordered pipeline in the `MountainComposition` leaf (`Element/Mountain/Composition/Configuration/Source/{Config,Fact,Model,Registry,Tauri,Pipeline}`); [`Mountain`][Mountain] ⛰️'s `Configuration/Build.rs` is the thin Tauri hook.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Generated (Maintain)          | `Configuration/Generated/Surface/`              | `ILanguageFeaturesService.rs`, `RPC.rs` - emitted by Maintain Codegen Protocol/LanguageFeatureSurface, never edited by hand; surface rows come from `Configuration/Generated/Transport/SurfaceDescriptor.rs` (Maintain Codegen Transport).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Override                      | `Configuration/Generated/Transport/SurfaceDescriptor.rs` (`RowState: Override`) | Projected override rows (`SurfaceDescriptor` rows with `RowState: Override`) served by `Surface::Projection::Surfaces::Override_Rows()`; win over Generated.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Generated ([`Rest`][Rest] ⛱️) | `Configuration/Generated/Rest/`                 | Build-derived tables (`Boundaries` ... `Views`, `Environment`, `Commands`, `Routes`, `Terminals`, `EditorModel`); store + walker per file.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ApplicationState              | `Configuration/Source/ApplicationState/`        | Thread-safe state machine with `DTO`, `Internal` and `State`, persistence and recovery.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Binary                        | `Configuration/Source/Binary/`                  | Application lifecycle: `Build`, `Host`, `Initialize`, `IPC`, `Main`, `Register`, `Service`, `Shutdown`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Command                       | `Configuration/Source/Command/`                 | `Bootstrap`, `Composition`, `Registry`, `Relay` plus `Keybinding`, `LanguageFeature`, `SourceControlManagement`, `TreeView`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| Environment                   | `Configuration/Source/Environment/`             | Concrete provider traits: `FileSystemProvider`, `DocumentProvider`, `TerminalProvider`, `WebviewProvider`, `DebugProvider`, `TestProvider`, ... plus `MountainEnvironment` and `Utility`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ExtensionManagement           | `Configuration/Source/ExtensionManagement/`     | `Enablement`, `Gallery`, `Scanner`, `VSIXInstaller` - discovery, manifests, NLS, VSIX.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| FileSystem                    | `Configuration/Source/FileSystem.rs`            | Native file-explorer tree-view provider for the workspace sidebar.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| IPC                           | `Configuration/Source/IPC/`                     | `TauriIPCServer`, `WindServiceHandlers`, `SkyEmit`, `ChannelServer`, `ConfigurationBridge`, `AdvancedFeatures`, `Cancellation`, `Common`, `DevLog`, `Generated`, `StatusReporter`, `WindAdvancedSync`, `WindServiceAdapters`. `IPC::CommandDescriptor` (`CommandDescriptor.rs` + `CommandDescriptor/{CommandDescriptor,Context,Row,FileRows,DomainRows,Expand,All,Find}.rs`) is the canonical runtime command descriptor owner: `FileRows` holds the 12 `file:*` rows, `DomainRows` the 158 non-file rows, `All::File::Fn`/`All::Domain::Fn` expose the feature-gated slices, `Find::Fn` binary-searches them, `Expand::Valid` const-evaluates order/metadata/argument/capability policy, and `Capability_Valid_File`/`Capability_Valid_Domain`/`FILE_ROW_COUNT`/`DOMAIN_ROW_COUNT`/`File_All`/`Domain_All` complete the contract. `IPC::CommandRuntime` (`CommandRuntime.rs` + `CommandRuntime/**`: `Slice.rs`, `Command/{File,Domain}.rs`, `Decode/{Argument,DecodeArg,DecodedValue,Fn,Remaining,Validate}.rs`, `ExecutionContext.rs`, `Proactor/{Completion,Event,ImplProactor}.rs`, `Plan/{Available,Current,Requirements}.rs`, `Runtime/{Capacity,Detached,Dispatch,Execute,Handle}.rs`) is the single unified runtime owner for the File/Domain command slices (`Slice::Trait` parameterisation, `Command::File`/`Command::Domain` enums, unified Decode/Dispatch/Plan/ExecutionContext/Proactor/Runtime, private slice execute functions); the deleted `IPC/ReactorCommands/**`, `IPC/ReactorDomainCommands/**` and `IPC/ReactorDomainCommands.rs` are superseded while the Cargo feature names `ReactorCommands`/`ReactorDomainCommands` are preserved. Provenance labels are `CommandDescriptor::File` and `CommandDescriptor::Domain`; `ReactorParity = [ReactorSchema]` (Legacy fallback removed); the deleted `ReactorCommands/Descriptor/**` and `ReactorDomainCommands/Descriptor/**` trees are superseded by this one owner. |
| VSCode                        | `Configuration/Source/VSCode/`                  | VS Code module/symbol surfaces: `base/common/uri/URI/{parse,file,revive,toJSON,percentDecode,from}`, `base/common/marshallingIDs/MarshalledID/URI`, `editor/common/core/text/positionToOffsetImpl/PositionOffsetTransformer/getOffset`, `platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`, `workbench/api/common/extHostTypeConverters/GlobPattern/to` and `workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ProcessManagement             | `Configuration/Source/ProcessManagement/`       | `CocoonManagement` (spawns the sidecar and writes `CocoonInitData.json` for `LAND_INIT_DATA_FILE`), `NodeResolver` (nvm, fnm, asdf, volta, homebrew, shipped), `InitializationData`, `ServerManagement`, `ExtractDevTag`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| RPC                           | `Configuration/Source/RPC/`                     | gRPC service implementations: [`Cocoon`][Cocoon] 🦋 (`Cocoon/CocoonService`), `Generated`, `Service`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| RunTime                       | `Configuration/Source/RunTime/`                 | Effect execution engine: `ApplicationRunTime`, `Execute` with retry/timeout, graceful `Shutdown`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Shim                          | `Configuration/Source/Shim/`                    | Deep-hook interception layer, gated behind `TierShim` (default `None`, zero overhead): `Gate`, `NativeBus`, `SwallowMap`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Track                         | `Configuration/Source/Track/`                   | Central request dispatcher: `Effect`, `Evaluate`, `FrontendCommand`, `Predicate`, `Projection`, `SideCarRequest`, `UIRequest`, `Webview`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Transport                     | `Configuration/Source/Transport/`               | `RendererAdapter` over Tauri and gRPC renderer transports.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Vine                          | `Configuration/Source/Vine/`                    | gRPC layer: `Server`, `Client`; `Proto/Vine.proto` is the contract.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Workspace                     | `Configuration/Source/Workspace.rs`             | Workspace file (`.code-workspace`) parsing and multi-root folder resolution.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| Lower                         | `Lower/`                                        | Standalone workspace crate in the tree (`Element/Mountain/Lower`); not a [`Mountain`][Mountain] ⛰️ dependency.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Model                         | `Model/`                                        | `Capabilities.md`, `Changes.md`, `Commands.md`, `Manifest.md`, `Rails.md`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Proto                         | `Proto/Vine.proto`                              | `MountainService`, `CocoonService` and `RendererService` gRPC contract.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Test                          | `Test/`                                         | Twenty-one test targets: `Assembly`, `Boundary`, `ChannelServer`, `Depth`, `Discard`, `FeatureGates`, `FirstLaunch`, `GroveService`, `OpenTextDocument`, `ProviderLookup`, `RPC_Dispatch`, `RPC_Route_Gate`, `ReplSmoke`, `Route`, `RouteCoreParity`, `RouteSmoke`, `SurfacePaths`, `TileCohort`, `TileSet`, `FactTable`, `Wiring`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Entitlements                  | `Entitlements.plist`                            | macOS hardened-runtime entitlements referenced by `tauri.conf.json`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |

---

## Project Structure 🗺️

```text
Element/Mountain/
├── Configuration/
│   ├── Source/                     # Crate root (lib + bin)
│   │   ├── Library.rs              # Module index, lib + staticlib, pub fn main
│   │   ├── Main.rs                 # Binary target root: one call into Library
│   │   ├── Assembly.rs             # Element assembly wiring
│   │   ├── Template.rs             # Mountain's local M! lexeme shapes
│   │   ├── Path.rs                 # Surface source path + tile id mapping
│   │   ├── Surface.rs              # Derived-table walker over Generated/Rest/<Name>.rs
│   │   ├── TileSet.rs              # Generic surface layer rows + precedence lookup
│   │   ├── FactTable.rs            # Generic Rest-fact row sets
│   │   ├── Relay.rs                # Generic Passthrough relay tile
│   │   ├── Boundary.rs             # Product-plane boundary gate
│   │   ├── Editor.rs               # Projected editor primitives (Generated/Rest/EditorModel.rs)
│   │   ├── LandFixTier.rs          # Boot tier banner (Hosted::Environment::Baked snapshot)
│   │   ├── Wiring.rs               # Mountain-local $executeCommand wiring graph
│   │   ├── AtlasNodes.rs           # Atlas manifest for the wiring graph
│   │   ├── CLI.rs                  # CLI query surface
│   │   ├── ApplicationState/       # DTO, Internal, State
│   │   ├── Binary/                 # Build, Host, Initialize, IPC, Main, Register, Service, Shutdown
│   │   ├── Command/                # Bootstrap, Composition, Registry, Relay,
│   │   │                           #   Keybinding, LanguageFeature, SCM, TreeView
│   │   ├── Environment/            # Core, Workspace, Language, Runtime, Interface, Transport
│   │   ├── ExtensionManagement/    # Enablement, Gallery, Scanner, VSIXInstaller
│   │   ├── FileSystem.rs
│   │   ├── IPC/                    # TauriIPCServer, WindServiceHandlers, SkyEmit,
│   │   │                           #   ChannelServer, AdvancedFeatures, Common, DevLog
│   │   ├── ProcessManagement/      # CocoonManagement, InitializationData, NodeResolver,
│   │   │                           #   ServerManagement, ExtractDevTag
│   │   ├── RPC/                    # Cocoon (CocoonService), Generated, Service
│   │   ├── RunTime/                # ApplicationRunTime, Execute, Shutdown
│   │   ├── Shim/                   # Gate (TierShim), NativeBus, SwallowMap
│   │   ├── Track/                  # Effect, Evaluate, FrontendCommand, Webview...
│   │   ├── Transport/              # RendererAdapter over Tauri and gRPC transports
│   │   ├── Vine/                   # Server, Client
│   │   ├── VSCode.rs               # VS Code module/symbol surface tree
│   │   ├── VSCodeAPI/              # Manual VSCodeAPI tiles
│   │   ├── ExtHostRPC/             # Manual ExtHostRPC tiles
│   │   └── Workspace.rs
│   ├── Build.rs                    # Thin Tauri hook: OXC scripts + MountainComposition + tauri_build::build()
│   ├── Build/                      # Scripts.rs, Transpile.rs, Walk.rs
│   ├── Generated/
│   │   ├── DTO/                    # Generated DTO aliases
│   │   ├── Rest/                   # Build-derived tables (Boundaries ... Views, Environment, EditorModel, ...)
│   │   ├── Surface/                # Maintain Codegen Protocol/LanguageFeatureSurface tables:
│   │   │                           #   ILanguageFeaturesService.rs, RPC.rs
│   │   └── Transport/              # Generated transport manifest and SurfaceDescriptor rows
│   └── Override/                   # Empty legacy directory; override rows are SurfaceDescriptor rows with RowState Override
├── Lower/                          # Standalone workspace crate (Element/Mountain/Lower)
├── Model/                          # Capabilities, Changes, Commands, Manifest, Rails
├── Proto/
│   └── Vine.proto                  # gRPC contract (MountainService, CocoonService, RendererService)
├── Binary/                         # Bundled Node sidecar binary (externalBin)
├── capabilities/                   # Tauri capability declarations
├── permissions/
│   └── default.toml                # Tauri permission set
├── gen/                            # Tauri project scaffolds: apple/, android/, schemas/
├── app-icon.svg                    # Shared app-icon template; Maintain renders variants
├── app-icon-reactor.svg            # Reactor tri-arc reticle variant derived from the same rectangles
├── icons/                          # Checked-in baseline icon set
├── scripts/
│   └── shell-integration/          # bash.rc, zsh.zsh, fish.fish, powershell.ps1
├── Documentation/
│   ├── GitHub/                     # Architecture.md, DeepDive.md, NamingConventions.md, README.md
│   └── Rust/                       # Generated API output (not edited by hand)
├── Test/                           # Assembly, Boundary, ChannelServer, Depth, Discard,
│                                   #   FactTable, FeatureGates, FirstLaunch, GroveService,
│                                   #   OpenTextDocument, ProviderLookup, RPC_Dispatch, RPC_Route_Gate,
│                                   #   ReplSmoke, Route, RouteCoreParity, RouteSmoke, SurfacePaths,
│                                   #   TileCohort, TileSet, Wiring
├── Entitlements.plist              # macOS hardened-runtime entitlements
├── Info.plist
├── tauri.conf.json                 # Tauri v2 config: CSP, bundle, resources, tray
├── tauri.conf.prod.json            # Production config: frontendDist ../Sky/Target
├── tauri.microsoftstore.conf.json
├── Cargo.toml
└── README.md
```

`app-icon.svg` is the shared Land-local art template. `Maintain Icon` fills a
variant's accent and mark recipes into its `data-icon-role="accent"`, `"mark"`
and `"accent-stroke"` slots, then rasterises the PNG, ICO and ICNS files.
`app-icon-reactor.svg` is the Reactor identity source: it keeps the two rounded
rectangles from the template at their original scale over three equal thick arcs
of a larger radius-720 circle. The arcs sit behind the rectangles, use flat butt
caps, and are masked out through a 56-unit outline clearance around each
rectangle, so the rectangles cut cleanly through them. There are no straight
crosshair lines. `Maintain Build` generates the resolved variant under
`Target/Icon/<key>/` and passes those paths to Tauri through the effective
`--config` override. A Reactor feature in `CargoFeatures` (or the `Reactor`
flavor) selects the `reactor` icon for every base variant, including Default,
RustOnly, NodeFirst, Full, Bundled, Embedded and Minimal. Every authored route
profile generates both a base build and a separate `-reactor` variation; the
variation's config publishes `CargoFeatures=ReactorBackend,...` and
`IconVariant=reactor`, and its aliases prepend `ReactorBackend`. The base build
remains unchanged. The checked-in `icons/` set remains the baseline for
`Maintain Run`, `tauri dev` and plain Cargo builds.

---

## In the Land Project 🔌

[**Mountain**][Mountain] ⛰️ is the primary consumer of the [`Common`][Common] 🧑🏻‍🏭
crate and a key component in the [`Land`][Land] 🏞️ monorepo. It depends on:

| Dependency                                                                                     | Role                                                                                                                                                       |
| ---------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Common**][Common] 🧑🏻‍🏭                                                                        | Abstract traits, DTOs, and the `ActionEffect` system                                                                                                       |
| [**Echo**][Echo] 📣                                                                            | Work-stealing scheduler for task execution                                                                                                                 |
| [**Mist**][Mist] 🌫️                                                                            | Private `*.editor.land` DNS and optional WebSocket transport for [`Sky`][Sky] 🌌↔extension-host IPC                                                        |
| [**Air**][Air] 🪁                                                                              | Background daemon (OTA updates, indexing, search); optional behind `AirIntegration`                                                                        |
| [**Vine**][Vine] 🌿                                                                            | gRPC protocol definitions and multiplexer                                                                                                                  |
| [**Cache**][Cache] 📦                                                                          | Memory-mapped asset and path caches                                                                                                                        |
| **Composite**, **Compositional**, **Connective**, **Console**, **Lexeme**, **Rail**, **Store** | Workspace substrates: composition, environment resolution, logging, lexeme shapes and the btree-backed knowledge store                                     |
| **Grammar**, **Hosted**                                                                        | Derived module trees (`Grammar::ModuleTree!`) and hosted runtime support                                                                                   |
| **MountainComposition** (build-dependency)                                                     | The Mountain build-script composition leaf (`Element/Mountain/Composition`): ordered fact, model, registry and Tauri emitters; no Maintain/Rest dependency |
| **Hosted**, **Syntactic**, **serde**, **serde_json**, **`oxc_*`** (build-dependencies)         | Build-script support: script compilation, environment/hash and cache helpers                                                                               |

[**Mountain**][Mountain] ⛰️ connects to:

| Component                               | Protocol                                                                         | Role                                                                                                               |
| --------------------------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| [**Wind**][Wind] 🍃 / [**Sky**][Sky] 🌌 | `tauri::invoke` + `sky://` events                                                | UI WebView - command dispatch and state push                                                                       |
| [**Cocoon**][Cocoon] 🦋                 | `gRPC` via [`Vine`][Vine] 🌿 on loopback (`127.0.0.1:50051` / `127.0.0.1:50052`) | Node.js sidecar hosting the vanilla VS Code extension host                                                         |
| [**Air**][Air] 🪁                       | `AirClient` gRPC (`AirIntegration`), `[::1]:50053`                               | Background daemon for file indexing, search, updates                                                               |
| [**Grove**][Grove] 🌳                   | `grove:*` IPC commands                                                           | Rust/WASM extension host selected by `ExtensionHost=GroveWASM`; service registry under `ExtensionManagement/Grove` |
| [**Maintain**][Maintain] 💪🏻             | Generated tree + authored overlay                                                | `Configuration/Generated/Surface/` tile tree and canonical `SurfaceDescriptor` projection (generated + override rows)                         |
| [**Mist**][Mist] 🌫️                     | Private `*.editor.land` DNS + WebSocket transport                                | Private DNS and optional [`Sky`][Sky] 🌌↔extension-host WebSocket (`TierWebSocket=Mist`, default `Disabled`)       |

### Integration 🔗

| Consumer                    | How [`Mountain`][Mountain] ⛰️ Is Used                                                                                                                                                                                                                                                                                                                            |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Water**][Water] 💧       | Retired from generation: Maintain writes `Configuration/Generated/Surface/` and the canonical `SurfaceDescriptor` projection (override rows are `RowState: Override` rows), compiled behind `Surface_Generated` / `Surface_Override`.                                                                                                                                                               |
| [**Sky**][Sky] 🌌           | Hosts the [`Sky`][Sky] WebView; `tauri.conf.prod.json` points `frontendDist` at `../Sky/Target`, and the localhost plugin resolves `index.html` and `Static/Application/*`.                                                                                                                                                                                      |
| [**Wind**][Wind] 🍃         | Served through `tauri::invoke` commands and `sky://` events from `Configuration/Source/IPC/SkyEmit.rs`.                                                                                                                                                                                                                                                          |
| [**Cocoon**][Cocoon] 🦋     | Launched as the extension host sidecar (`Binary/node` as `externalBin`), hosting the vanilla extension host compiled by [`Rest`][Rest] ⛱️ and talking `gRPC` on loopback (`127.0.0.1:50051` [`Mountain`][Mountain] ⛰️ / `127.0.0.1:50052` [`Cocoon`][Cocoon]).                                                                                                   |
| [**Rest**][Rest] ⛱️         | [`Rest`][Rest] compiles the pinned `VS Code` source into `Target/Microsoft/VSCode` (workbench tree, `out/vs/workbench/api/node/extensionHostProcess.js` and `extensions/`); [`Maintain`][Maintain] 💪🏻 materializes `Element/Sky/Target/Static/Application/{vs,extensions,extensions.manifest.json,node_modules.asar,product.json}` from the [`Rest`][Rest] tree. |
| [**Air**][Air] 🪁           | `AirClient` gRPC for update checks and file operations, only when `AirIntegration` is enabled.                                                                                                                                                                                                                                                                   |
| [**Maintain**][Maintain] 💪🏻 | `Maintain Build --Profile <name>` / `--Variant <name>` drives the build; `MountainComposition` emits derived tables; `Maintain Icon` renders icon variants.                                                                                                                                                                                                      |
| [**Echo**][Echo] 📣         | Shares the work-stealing scheduler the runtime and request path execute on.                                                                                                                                                                                                                                                                                      |

### Naming Authority 🧭

`Common::Surface::Identity` is the single owner of the surface id scheme;
`Common::Surface::Path` owns the tree roots, manual source path and tile id, and
[`Mountain`][Mountain] ⛰️'s `Configuration/Source/Path.rs` delegates to both
while keeping its public constants and extractors. A surface id is the
slash-separated relative path of a hand-authored file under
`Configuration/Source/`, without the `.rs` suffix, e.g.
`VSCodeAPI/languages/setLanguageConfiguration`.

| Tree          | File (relative to the [`Mountain`][Mountain] ⛰️ root) | Owner                                          |
| ------------- | ----------------------------------------------------- | ---------------------------------------------- |
| Manual Source | `Configuration/Source/<Surface>.rs`                   | hand-authored; wins over everything            |
| Override      | `Configuration/Generated/Transport/SurfaceDescriptor.rs` (`RowState: Override`) | Maintain Codegen Transport; projected override rows; win over Generated |
| Generated     | `Configuration/Generated/Transport/SurfaceDescriptor.rs` (`RowState: ProductTile`) | Maintain Codegen Transport; never edited by hand |

- `tile` = `Mountain/<Surface>` - the tile id recorded in the generated
  `SurfaceDescriptor` rows and matched against a surface id.
- The generated surface projection sits at
  `Configuration/Generated/Transport/SurfaceDescriptor.rs` (`Rows`, `By_Kind`,
  `By_Family`, `Measurement`).
- `Configuration/Generated/Surface/ILanguageFeaturesService.rs` is Maintain
  Codegen LanguageFeatureSurface's `ProviderType` → surface-id map: generated,
  not a tile.
- `Configuration/Generated/Rest/<Name>.rs` is a different thing: a build-derived
  table that is both a store and a walker, included by
  `Configuration/Source/Surface.rs`.

### The Build Rule 📏

`MountainComposition` is the only writer of derived tables. It declares every
input with `rerun-if-changed` (`Knowledge.redb`, `Cargo.toml`,
`tauri.conf.json`, `Proto/Vine.proto`), prewarms the environment from every
`.env.Land*` overlay, emits the tier defaults and tier features gated on the
features the crate actually declares, ensures the extension manifest exists, and
writes the tables to `Configuration/Generated/Rest/` - not to Cargo's
`OUT_DIR` - so a reader finds the data in the same `Configuration/` tree as the
code that walks it. `Configuration/Build.rs` owns the OXC script pass and the
final `tauri_build::build()` call. The build never rewrites the authored
`tauri.conf.json`: `Maintain.Codegen.Identity` owns its `version` splice from
`Element/Sky/Public/product.json`, and the CLI `--config` override carries the
effective build shape and product version.

---

## Getting Started 🚀

[`Mountain`][Mountain] ⛰️ is a `Rust` crate and a core component of the
[**Land**][Land] 🏞️ repository. It is built as part of the monorepo. For
detailed build instructions, see
[`Documentation/GitHub/Building.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md).

### Prerequisites 📦

- **Rust** 1.85 or later (workspace `rust-version`, edition 2024)
- **Tauri** v2 CLI (`cargo install tauri-cli`)
- Protocol Buffer compiler (`protoc`) - required for `Proto/Vine.proto` codegen
- **Node.js** and **pnpm** - `tauri.conf.json` runs the [`Sky`][Sky] 🌌 build
  and watch commands before dev and before bundle
- macOS, Linux, or Windows build toolchain

### Build 📦

```bash
# From the Land root: the canonical build driver
Maintain Build --Variant Mountain
Maintain Build --Profile production

# Direct crate build
cd Element/Mountain
cargo build --release -p Mountain
```

### Build with Features 📦

```bash
# Default: ExtensionHostCocoon, AirIntegration, terminals,
# debug-protocol, scm-support, child-processes,
# Surface_Generated, Surface_Override
cargo build --release

# Route-branch gates (emitted by the build script from the resolved preset;
# a plain `cargo build/test` with no `LandPreset` gets all five). A route
# branch that is compiled out logs/returns an explicit refusal instead of
# failing silently:
#   RouteServer   - Workbench=Server sidecar host (ProcessManagement::ServerManagement)
#   RouteWindow   - Tauri window builder (Binary::Build::Builder::WindowBuild::Fn)
#   RouteEmbedded - Tauri asset-protocol workbench branch (R30/R31)
#   RouteIPC      - R5 vanilla ChannelServer over MountainChannelFrame
#   RouteCocoon   - Vine gRPC server, RPC::Cocoon::CocoonService, Binary::Service::VineStart
cargo build --release --no-default-features --features "RouteServer,RouteWindow"
cargo build --release --no-default-features --features "RouteIPC,RouteWindow"
cargo build --release --no-default-features --features "RouteCocoon,RouteWindow,RouteEmbedded"
# Headless (no window, no server, no channel server, no gRPC server)
cargo build --release --no-default-features

# Surface_Generated and Surface_Override are part of `default`: the product build
# compiles the ProductTile generated tree (`Contract`/`Surfaces`/`RPC`/
# `Matrix`) and the override overlay, and `Tile::Layer::Dispatch::Fn` routes IPC/RPC
# handlers through `ProviderLookup::Native::Handle::Fn`. Passing them explicitly is a no-op.
cargo build --release --features Surface_Generated
cargo build --release --features Surface_Override

# Research-preview in-process debugger (started only when DebugREPL=1)
cargo build --features DebugREPL

# sky-emit payload measurement (needs debug_assertions and the trace tag too)
cargo build --features trace
```

### Test 🧪

```bash
# All test targets (the ProductTile tree is compiled by default)
cargo test -p Mountain

# With the Test feature
cargo test -p Mountain --features Test

# Tile, boundary and route gates
cargo test -p Mountain \
  --test Discard --test OpenTextDocument --test TileCohort \
  --test Boundary --test RPC_Route_Gate --test ProviderLookup --test RPC_Dispatch

# Full gate chain: every test target, then the minimal-feature build
cargo test -p Mountain --offline
cargo check -p Mountain --no-default-features --offline
```

`Test/FirstLaunch.rs` launches a built `.app` when present and asserts the
first-launch log has no `asset not found` / `panicked` / `[ERROR]` lines (skips
when no bundle exists).

### Run 🚀

```bash
cargo run --release -p Mountain
```

### CLI 📟

`Configuration/Source/CLI/` owns the parser (`Root`, `Verb`, `Run`, `Version`);
the default verb is `Open`.

```bash
# Launch with a folder, a workspace file and a VS Code-compatible profile root
cargo run -p Mountain -- Open --Folder . --user-data-dir /tmp/profile

# Open a file at a position, compare two files, merge three files, run a command
cargo run -p Mountain -- Open --Goto src/main.rs:12:5
cargo run -p Mountain -- Open --Diff old.ts new.ts
cargo run -p Mountain -- Open --Merge mine.ts theirs.ts base.ts out.ts
cargo run -p Mountain -- Open --Command workbench.action.closeAllEditors

# Extension-host development, test and inspector flags
cargo run -p Mountain -- Open --extensionDevelopmentPath ./ext --ExtensionTestsPath ./ext/out/test.js
cargo run -p Mountain -- Open --InspectExtensions 5870 --DisableExtension vscode.git --EnableProposedAPI acme.tool

# Headless extension management (exits without opening a window)
cargo run -p Mountain -- Extension --ListExtensions --ShowVersions
cargo run -p Mountain -- Extension --InstallExtension acme.tool@1.2.3 --PreRelease --Force
cargo run -p Mountain -- Extension --InstallExtension ./acme.tool.vsix
cargo run -p Mountain -- Extension --UninstallExtension acme.tool
cargo run -p Mountain -- Extension --UpdateExtensions
```

Every long flag carries a lowercase VS Code-compatible alias (`--Goto`/`--goto`,
`--Diff`/`--diff`, `--NewWindow`/`--new-window`, `--InstallExtension`/
`--install-extension`, ...). `--Remote`, `--Status`, `--Profile`, `--NewWindow`
and the `Tunnel` verb are refused with a typed error because this host has no
remote, standalone status, user-data profile or multi-window owner;
`--ReuseWindow` is the default single-instance behaviour and `--Wait` keeps the
launch process alive until the window closes.

### Route (build organization) 🧭

[`Mountain`][Mountain] ⛰️ resolves one **Route record** at boot
(`Configuration/Source/Route/Resolution/Resolve.rs`) from the environment and
refuses an invalid combination naming the field
(`Invalid_Route: <Field>=<value>: ...`, exit code 2) before any service starts.
Dimensions: `Shell` (`Tauri`, `Browser`, `Node`, `Electron`), `Workbench`
(`Server`, `Static`, `Bundled`, [`Sky`][Sky] 🌌, `Embedded`, `RemoteWeb`,
`Desktop`, `None`), `ExtensionHost` (`ServerNode`, `CocoonNode`,
`CocoonInProcess`, `GroveWASM`, `WebWorker`, `None`), `Transport` (`ServerWS`,
`TauriIPC`, `TauriChannel`, `TauriEvents`, `WebSocketDirect`, `VinegRPC`,
`VinegRPCWeb`, `ElectronIPC`, `None`); `Compile` carries the compile flavours
(`Server`, `Static`, `IPC`, `ExtensionHost`, `ExtensionHostWorker`, `Desktop`).

`Profile_Route` and `Overlay_Route` read the authored Common
`Domain::Route::Profiles` and `Domain::Route::Overlays` tables directly; the
Maintain-generated `Route.rs` mirror is retired. `Presets` (23) is the authored
Common table too.

| Env key                                                                           | Meaning                                                                                                                                                                                                                                                                                                                                                                                                       |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `LandRoute`                                                                       | Preset name: `Server`, `ServerBrowser`, `ServerNode`, `Sidecar`, [`Sky`][Sky] 🌌, `Bundled`, `Static`, `IPC`, `Embedded`, `Minimal`, [`Grove`][Grove] 🌳, `GroveWeb`, [`Worker`][Worker] 🍩, `WorkerBrowser`, `Remote`, `Headless`, `HeadlessWorker`, `Electron`, `VinegRPC`, `VinegRPCWeb`, `SkyVinegRPCWeb`, `BundledVinegRPCWeb`, `WorkerVinegRPCWeb`                                                      |
| `LandProfile`                                                                     | Existing build profile mapped onto a preset (`debug`, `debug-mountain`, `debug-electron`, `production`, `release`, `web-browser`, `bundler-preparation`, `debug-*-bundled`, `debug-server`, `debug-static`, `debug-ipc`, `debug-embedded`, `debug-minimal`, `debug-remote`, `debug-worker`, `debug-headless`, `production-*`, `release-*`); every profile and `.env.Land.*` overlay is preserved as a mapping |
| `LandShell`, `LandWorkbench`, `LandExtensionHost`, `LandTransport`, `LandCompile` | Per-dimension overrides applied after the preset/profile                                                                                                                                                                                                                                                                                                                                                      |
| `LandRemoteURL`                                                                   | Remote workbench URL for `Workbench=RemoteWeb` (`Initial_URL` prefers it, then the server URL, then the localhost fallback)                                                                                                                                                                                                                                                                                   |

Route branches in the boot path:

- `Workbench=Server` (R2): launches the vanilla Node server
  (`ProcessManagement::ServerManagement`), waits for health, sets the webview
  URL to the server URL (`http://127.0.0.1:<port>/?folder=...`), skips
  [`Cocoon`][Cocoon] 🦋, the `land://` DNS shim, the [`Mist`][Mist] 🌫️ WebSocket
  and [`Wind`][Wind] 🍃 sync, and kills the server on exit.
- `Workbench=Static`/`Bundled`/[`Sky`][Sky] 🌌 (R4/R3/R3b): localhost plugin,
  static/bundled workbench, [`Cocoon`][Cocoon] 🦋 unless `ExtensionHost=None` or
  `Disable=true`, [`Wind`][Wind] 🍃 shims when `Workbench` is
  `Static`/[`Sky`][Sky] 🌌/`Bundled`/`Embedded`.
- `Transport=TauriChannel` (R5): [`Cocoon`][Cocoon] 🦋 runs with the vanilla
  `IMainProcessService`/`ChannelClient` framing over Tauri IPC.
- `Transport=VinegRPC`/`VinegRPCWeb` (gRPC): `VinegRPC` is accepted only with
  `Shell=Tauri`; `VinegRPCWeb` is accepted with `Shell=Tauri` or `Browser`; both
  require `Workbench` `Static`/`Bundled`/[`Sky`][Sky] 🌌/`Embedded`. The
  generated matrix rows are
  `Combination/Tauri/<Workbench>/<ExtensionHost>/VinegRPC` (12) and
  `Combination/<Tauri|Browser>/<Workbench>/<ExtensionHost>/VinegRPCWeb` (24) for
  `CocoonNode`, `GroveWASM`, `WebWorker` and `None`. [`Mountain`][Mountain] ⛰️
  serves the generic `Vine.RendererService`
  (`Call`/`Notify`/`Cancel`/`OpenStream`/`Watch`) on the shared router; Wind/Sky
  select `gRPCChannelClient`. `Server`/`RemoteWeb` keep `ServerWS`, `Desktop`
  keeps `ElectronIPC`, `None` keeps `WebSocketDirect`/`None`, and Node routes
  keep `WebSocketDirect`/`None`. `Initialize` accepts HTTP/1.1 and installs
  `gRPCWebLayer` (binary gRPC-Web + CORS preflight/headers + trailer frame;
  `application/grpc-web-text` is 415), and the Tauri window injects the
  endpoint/session token/shell into the renderer globals (`__LAND_GRPC_*`).
  Those globals are frozen `__LAND_*` SCREAMING_SNAKE_CASE renderer wire names
  (`GRPC` uppercase by convention), preserved verbatim across Mountain/Sky/Wind.
  Every gRPC route requires `RouteCocoon` (including
  `ExtensionHost=None`/`GroveWASM`/`WebWorker`), because the renderer client
  still needs the [`Vine`][Vine] 🌿 server compiled. Limits: binary gRPC-Web
  only; browser-shell routes need an external preload/host config for
  endpoint/token; the renderer token is visible to page scripts; TLS-enabled
  routes use an `https` loopback endpoint that the WebView must trust; tests are
  static/source gates, not a live WebView-to-server round trip.
- `Workbench=Embedded` (R30/R31): Tauri asset protocol (`WebviewUrl::App`), no
  localhost plugin; `ExtensionHost=None` (Minimal) skips [`Cocoon`][Cocoon] 🦋.
- `Workbench=RemoteWeb` (R12/R20/R38) and `Workbench=None` (headless R33) skip
  the [`Wind`][Wind] 🍃 shims and localhost plugin; `Workbench=None` also skips
  the main window (`Route::Branch::Predicate::Opens_Window::Fn`).
- `Transport=TauriChannel`/`TauriIPC` (non-[`Sky`][Sky] 🌌 workbench, R5):
  [`Mountain`][Mountain] ⛰️ manages `IPC::ChannelServer` state and registers the
  `MountainChannelFrame` Tauri command/event (`{ frame: number[] }` legacy
  single-frame request/reply or `{ batch: string }` compact base64
  length-prefixed batch request/reply with every produced reply frame in request
  order, server-pushed frames on the `MountainChannelFrame` event in arrival
  order). The server decodes vanilla `ChannelClient`/`ChannelServer` VQL frames
  (`VQL`, `Protocol`, `Server`), routes channels through `Registry`
  (`localFilesystem` → `file`, `diagnostics` → `diagnostic`, storage via
  `StorageChannel` with
  `getValue`/`getItems`/`updateItems`/`compareAndSwap`/`optimize`/`isUsed`), and
  refuses unknown channels/methods as `PromiseError` frames.
- Route smoke gates: `Test/RouteSmoke.rs` - R1/R2 (`Server`, `ServerBrowser`,
  `ServerNode`) launches the vanilla server with `ServerManagement::Args` and
  asserts HTTP 200 `/`, `workbench.js`/`workbench.css` assets, and the
  `Extension host agent started` log line; R4 (`Static`) asserts no
  [`Cocoon`][Cocoon] 🦋, localhost plugin, shims, window and URL contract; R33
  (`Headless`) asserts [`Cocoon`][Cocoon] 🦋 spawn, no
  shims/localhost/window/channel server.

### Key Dependencies 🧩

| Crate / Package        | Purpose                                                   |
| ---------------------- | --------------------------------------------------------- |
| [`Common`][Common] 🧑🏻‍🏭  | Abstract traits, DTOs, and the `ActionEffect` system      |
| [`Echo`][Echo] 📣      | Work-stealing scheduler                                   |
| [`Air`][Air] 🪁        | OTA update daemon client (optional, `AirIntegration`)     |
| [`Mist`][Mist] 🌫️      | Private `*.editor.land` DNS and WebSocket transport       |
| [`Vine`][Vine] 🌿      | gRPC protocol definitions and multiplexer                 |
| [`Cache`][Cache] 📦    | Memory-mapped asset and path caches                       |
| `Store`                | bbtree-backed store (`Knowledge.redb` plans and queries)  |
| `keyring`              | Secure OS keychain access                                 |
| `log`                  | Structured logging                                        |
| `portable-pty`         | Cross-platform native PTY for the integrated terminal     |
| `serde` & `serde_json` | Serialization / deserialization                           |
| `tauri`                | `^2.x` - windowing, WebView, command dispatch             |
| `tokio`                | Async runtime                                             |
| `tonic`                | `gRPC` server implementation                              |
| `ring`                 | AES-256-GCM channel encryption and SHA-256 key derivation |

---

## Security 🔒

[`Mountain`][Mountain] ⛰️ enforces security at multiple layers:

| Layer                      | Mechanism                                                                                                                                                                                                                                         |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Process isolation**      | [`Cocoon`][Cocoon] 🦋 runs as a separate OS process - a crash in an extension does not take down the editor                                                                                                                                       |
| **gRPC boundary**          | Extension host ↔ native communication crosses the loopback, token-authenticated [`Vine`][Vine] 🌿 `gRPC` protocol with generic envelope RPCs (optional TLS)                                                                                       |
| **Permission system**      | `Configuration/Source/IPC/TauriIPCServer/ValidatePermission.rs` and `Configuration/Source/IPC/AdvancedFeatures/CollaborationPermissions.rs` gate commands                                                                                         |
| **Audit logging**          | `Configuration/Source/IPC/TauriIPCServer/Security/PermissionManager` records security events (`LogSecurityEvent`, `GetAuditLog`)                                                                                                                  |
| **Message encryption**     | `Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption` implements `encryption:encrypt`/`decrypt` with AES-256-GCM (`ring`) and a machine-derived key                                                                                    |
| **Secure storage**         | Native OS keychain via `keyring` for secrets, tokens, and credentials                                                                                                                                                                             |
| **Certificate management** | `Configuration/Source/Binary/Build/Support/CertificateManager` - TLS certificate generation, renewal, and health monitoring                                                                                                                       |
| **Path security**          | `Configuration/Source/Environment/Core/Utility/PathSecurity.rs` validates workspace path access (trusted system paths, trusted workspace, registered folders)                                                                                     |
| **WebView policy**         | `tauri.conf.json` ships a per-directive CSP (`default-src 'self' land:`, `trusted-types`)                                                                                                                                                         |
| **Hardened runtime**       | macOS bundle signs with `Entitlements.plist` and `hardenedRuntime: true`; `externalBin` is limited to `Binary/node`                                                                                                                               |
| **Tier gating**            | The `Shim` interception layer is off unless `TierShim` is set at build time (default `None`)                                                                                                                                                      |
| **Workspace trust**        | `Workspace.RequestResourceTrust` / `IsResourceTrusted` gate extension capabilities per workspace                                                                                                                                                  |
| **Update integrity**       | [`Air`][Air] 🪁 downloads and verifies update artifacts (checksums, Ed25519 manifest signatures and the platform code signature through `Common::Domain::PlatformSignature`; fail closed); signing keys and stored credentials stay in the daemon |
| **Telemetry**              | OTLP-only and dev-opt-in; release builds compile telemetry out                                                                                                                                                                                    |

---

## Compatibility 🔌

[`Mountain`][Mountain] ⛰️ is designed to be compatible with:

| Target                      | Integration                                                                                                                                            |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Wind**][Wind] 🍃         | Serves as the backend via `Tauri` commands and `sky://` events                                                                                         |
| [**Cocoon**][Cocoon] 🦋     | Communicates via `gRPC` on loopback (`127.0.0.1:50051` [`Mountain`][Mountain] ⛰️ / `127.0.0.1:50052` [`Cocoon`][Cocoon]) for extension host operations |
| [**Sky**][Sky] 🌌           | Hosts the [`Sky`][Sky] WebView as the primary UI surface; `tauri.conf.prod.json` points `frontendDist` at `../Sky/Target`                              |
| [**Air**][Air] 🪁           | Connects via `AirClient` gRPC for OTA updates and file operations (when `AirIntegration` is on)                                                        |
| [**Common**][Common] 🧑🏻‍🏭     | Implements all abstract service `trait`s from the [`Common`][Common] crate                                                                             |
| [**Echo**][Echo] 📣         | Integrates with the work-stealing scheduler for task execution                                                                                         |
| [**Vine**][Vine] 🌿         | Uses the `Vine.proto` gRPC protocol for IPC                                                                                                            |
| [**Mist**][Mist] 🌫️         | Connects to the private `*.editor.land` DNS and WebSocket transport                                                                                    |
| [**Maintain**][Maintain] 💪🏻 | Feature gate names (`Surface_Generated` / `Surface_Override`) for the Maintain-generated surface tree and override table                               |
| [**Grove**][Grove] 🌳       | Rust/WASM extension host selected by `ExtensionHost=GroveWASM`; `grove:*` service registry commands                                                    |
| **Tauri v2**                | Built against `Tauri` v2 (`tauri.conf.json`, `capabilities/`, `permissions/default.toml`)                                                              |

---

## API Reference 📖

- [Architecture](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) -
  application lifecycle, provider registration and gRPC services
- [Deep Dive](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/DeepDive.md) -
  in-depth component architecture
- [Naming Conventions](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/NamingConventions.md) -
  the surface id scheme and file naming rules
- **[Rust API Documentation](https://rust.documentation.mountain.editor.land/)** 📖

---

## Related Documentation 📖

- [Architecture Overview](https://Editor.Land/Doc/architecture) - Internal
  module structure
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  Complete documentation index
- [Why `Rust`](https://Editor.Land/Doc/why-rust)
- [Why `Tauri`](https://Editor.Land/Doc/why-tauri)
- [`Maintain`][Maintain] 💪🏻 - Maintain Codegen
  Protocol/Surface/LanguageFeatureSurface generated trees
- [`Cocoon`][Cocoon] 🦋 - Extension host sidecar
- [`Grove`][Grove] 🌳 - Rust/WASM extension host for native extensions
- [`Vine`][Vine] 🌿 - gRPC protocol
- [`Echo`][Echo] 📣 - Work-stealing scheduler
- [`Air`][Air] 🪁 - Background daemon
- [`Mist`][Mist] 🌫️ - Private DNS and WebSocket transport

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/Mountain/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Mountain/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mountain) |
[Report an Issue](https://github.com/CodeEditorLand/Mountain/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker

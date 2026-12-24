# **Mountain**

**Plane / Owner** - Product plane, owner `Mountain`: consumes
observed/classified `RouteState` rows and generated contracts; never reads
`Research/Keys`, driver crates or `Research/` artifacts; boundary audited by
`Maintain::Boundary` (`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Mountain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Mountain?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Mountain?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Mountain?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Mountain" target="_blank">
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
			<a href="https://GitHub.Com/CodeEditorLand/Mountain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Mountain/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Mountain/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Mountain/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

The Native `Rust`/`Tauri` Desktop Shell for Land 🏞️

> **The RAM tax is not optional.** `VS Code` with a medium project: 500 MB to
> 1.5 GB of RAM. Three open windows means three `Chromium` renderer processes,
> each carrying a full heap. Every OS interaction crosses a serialized JSON IPC
> pipe.

_"Where `Electron` takes 200 ms to open a dialog, `Mountain` takes 2."_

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

## Overview 📋

**Mountain** is the foundational `Rust`/`Tauri` backend for the **Land** 🏞️ Code
Editor. It implements the abstract service `trait`s defined in the `Common` 🧑🏻‍🏭
crate, providing native-speed implementations for filesystem I/O, process
management, secure storage, and more. It manages the application lifecycle,
orchestrates native OS operations, launches and communicates with the
`Cocoon` 🦋 (`Node.js`) sidecar - which hosts the vanilla `VS Code` extension
host compiled by `Rest` 🌊 - via `gRPC` 🌿, and serves as the backend for the
`Wind` 🍃 layer through `Tauri` commands and events.

`Electron` ships an entire `Chromium` renderer per window, each carrying a full
heap. Every OS interaction crosses a serialized JSON IPC pipe. **Mountain**
replaces that with a single `Rust` binary backed by `Tauri` - OS-level native
calls, a work-stealing scheduler (`Echo` 📣), and a `gRPC`-based sidecar
protocol. The result: dialogs open in 2 ms instead of 200, and memory usage is a
fraction of `Electron`'s.

Mountain is what makes Land feel native. It opens the window, manages menus and
dialogs, reads and writes files, runs the integrated terminal, and powers
search, source control and debugging. It also keeps secrets in the operating
system keychain and saves application state between sessions.

For `VS Code` users, Mountain provides the backend services the workbench
expects. The file explorer, settings, extension gallery, terminal, debugging and
source control all talk to Mountain through `Wind` and `Vine`. The extension
host runs beside it as `Cocoon`, which Mountain starts and supervises.

Mountain also handles updates through `Air` 🪁 and keeps the editor's state safe
when windows close or crash.

The whole crate now lives under `Configuration/`: `Configuration/Source/` is the
crate root, `Maintain::Build::Transaction::Mountain`
(`Element/Maintain/Configuration/Source/Build/Transaction/Mountain.rs`) is the ordered build
pipeline, `Configuration/Build.rs` is the thin Tauri hook,
`Configuration/Generated/Water/` is the tile tree **Water** 💧 emits, and
`Configuration/Override/Water/` is Mountain's authored overlay that wins over
it. `Configuration/Source/Path.rs` delegates that three-tree mapping to
`Common::Surface::Path` (keeping Mountain's public constants and extractors),
and `Configuration/Source/Surface.rs` walks the derived tables the build script
writes into `Configuration/Generated/Rest/`.

**Mountain is engineered to:**

1. **Be the Native Core** - Act as the primary `Rust` application, leveraging
   `Tauri` to create a lightweight, cross-platform windowing and `WebView` host.
2. **Provide High-Performance Services** - Implement the abstract service
   `trait`s defined in the `Common` 🧑🏻‍🏭 crate, offering native-speed
   implementations for filesystem I/O, process management, secure storage, and
   more.
3. **Orchestrate Sidecars** - Reliably launch, manage, and communicate with the
   `Cocoon` 🦋 (`Node.js`) extension host sidecar via a robust `gRPC` 🌿
   interface.
4. **Power the User Interface** - Serve as the backend for the `Wind` 🍃 layer,
   responding to requests via `Tauri` commands and pushing state updates via
   `Tauri` events (`IPC/SkyEmit.rs`).
5. **Compile the Derived Tree** - Compile the tables the build script derives
   from `Knowledge.redb` and, behind `Water_Generated` / `Water_Override`, the
   `FeatureSurface` rows **Water** 💧 emits and Mountain overrides.

---

## Key Features ⛰️

- **Declarative Effect System.**

    Built on a `Rust` `ActionEffect` system defined in the `Common` 🧑🏻‍🏭 crate.
    Business logic is described as declarative, composable effects, executed by
    a central `ApplicationRunTime`. Every incoming request (from `Wind` 🍃,
    `Cocoon` 🦋, or internal triggers) maps to an effect that the runtime
    executes with retry and timeout semantics. `Track` has 29 domains
    (`MainThread` at index 28, `SCM` at 19, `Authentication` at 27); the
    generated `EffectClaims` table has 659 rows (645 `Exact` + 14
    `Prefix`/`Suffix`/`Gate`), `MainThread` owns 388 claims, and all 565
    `MainThread` methods are covered (39 explicit `GenericRequest` routes + 526
    `Track`-claimed). `LanguageFeatures::REGISTRATION` has 37 rows and
    `MAIN_REGISTRATION` 35 rows.

- **`gRPC`-Powered IPC.**

    Hosts a `tonic`-based `gRPC` server (`Vine` 🌿) on the loopback interface,
    on a configurable port (`NetworkCocoonPort`, default 50052;
    `NetworkMountainPort`, default 50051 - both in `.env.Land`). It provides a
    strongly-typed, high-performance communication channel for the `Cocoon` 🦋
    extension host. `Proto/Vine.proto` declares the sidecar services:
    `MountainService` (`ProcessCocoonRequest`, `SendCocoonNotification`,
    `CancelOperation`, `OpenChannelFromCocoon`) and `CocoonService`
    (`ProcessMountainRequest`, `SendMountainNotification`, `CancelOperation`,
    `OpenChannelFromMountain`), plus `RendererService` (`Call`, `Notify`,
    `Cancel`, `OpenStream`, `Watch`) for the renderer.
    `MountainService`/`CocoonService` expose four generic RPCs each and
    `RendererService` exposes five; the per-method typed RPCs were pruned once
    the generated `MainContext` table covered the surfaces.

- **Centralized State Management.**

    Utilizes a thread-safe, `Tauri`-managed `ApplicationState` as the single
    source of truth for the entire application's state, from open documents to
    provider registrations. State is persisted to disk via `Memento` save/load
    with corruption recovery and validation.

- **Native PTY Management.**

    Implements a full-featured integrated terminal service by spawning and
    managing native pseudo-terminals (`PTY`) using the `portable-pty` crate. It
    includes shell integration scripts under `scripts/shell-integration/`
    (`bash.rc`, `zsh.zsh`, `fish.fish`, `powershell.ps1`), a per-terminal
    `VSCODE_NONCE` for trusted OSC 633 env reports, environment collection, and
    terminal state serialization for hot reload.

- **Secure Storage Integration.**

    Leverages the native OS keychain via the `keyring` crate to securely store
    sensitive data like authentication tokens, API keys, and extension secrets.

- **Robust Command Dispatching.**

    `Command/{Bootstrap, Composition, Registry, Relay}` composes the command
    surface. A central `Track` dispatcher routes all incoming requests from
    `Wind` 🍃, `Cocoon` 🦋, and `Webview` panels to the appropriate native
    `Environment` provider or `ActionEffect`, with permission validation and
    audit logging.

- **Extension Management.**

    `ExtensionManagement/{Enablement, Gallery, Scanner, VsixInstaller}` covers
    discovery, manifest parsing, enablement and VSIX installation for `VS Code`
    -compatible extensions. The `Gallery` client is platform-aware (selects the
    host/requested target platform and orders versions accordingly), VSIX
    installation is atomic, and enablement is scoped (global vs workspace).
    Installation verifies a published SHA-256 when the gallery metadata or
    install request carries one (`Verify_SHA256`); CMS/PKCS#7 signature
    verification is not implemented and a request that requires it is refused
    with `SignatureUnsupported` through `Verify_Signature` rather than a silent
    pass. `IPC/WindServiceHandlers/ExtensionLock` provides one exclusive
    `extensionLock:acquire`/`release` lock per extension id across windows. It
    includes NLS (National Language Support) resolution and default
    configuration merging.

- **Storage Scopes and Updates.**

    `Environment/StorageProvider` persists global and workspace mementos with
    debounced atomic writes and emits `sky://storage/changed`. It enforces a 64
    MB scope quota and an 8 MB per-extension quota (key prefix before `:` or
    `/`), compresses large values, migrates a `$land.schemaVersion` marker,
    supports per-key TTL, binary values, atomic batch transactions, and
    extension sync-key registration/export (local only: Mountain has no Air
    transport for the payload). The shutdown save path flushes both debouncers.
    The storage handlers keep the scope split (`StorageGet`/`StorageSet`
    workspace, `StorageDelete`/`StorageKeys` global, item/update calls resolve
    scope from the request), expose `StorageIsUsed` for path-in-storage checks,
    and apply multi-item inserts/deletes to the resolved scope (queuing
    debounced writes; no atomicity or ordering across entries).

- **Providers and Workspace Trust.**

    Provider lookup matches selectors by language, scheme and pattern; the
    workspace provider prompts for trust through the UI when a workspace is not
    yet trusted (and emits `sky://workspace/trustChanged`); file watching uses
    the real `notify` provider with per-`(handle, path, kind)` debounce and
    watcher deduplication. The canonical-URI and edit-session-identity providers
    are real reverse callers: `WorkspaceProvider.ProvideCanonicalUri` sends
    `ExtHostWorkspace$provideCanonicalUri` (invoked by `IsResourceTrusted` for
    non-`file` schemes with a registered provider), and
    `AnnounceWorkspaceFolderIdentity` sends `$onWillCreateEditSessionIdentity`,
    `$getEditSessionIdentifier` and `$provideEditSessionIdentityMatch` on folder
    additions; the registration arms store `{ handle, scheme, sidecar, state }`
    entries and track `registered -> requested -> replied/matched` (or
    `failed`). `TerminalProvider` injects shell-integration scripts
    (bash/zsh/fish/pwsh) with a per-terminal `VSCODE_NONCE` carried to Sky as
    `shellIntegrationNonce` and clears provider phase rows on reconnect;
    `WindowProvider` emits the dedicated `sky://quickpick/hide` /
    `sky://input-box/hide` channels. Webview serializer options are forwarded
    through the Common trait's `Options` parameter, stored on the registration
    and emitted as `options` on `sky://webview/registerSerializer`. The
    workspace-save target is wired (`Workspace.rs` routes the `saveAs` flag to
    `sky://workspace/saveAs` and normalizes the returned URI); the
    `sky://editor/tab-close` / `sky://editor/tab-group-close` close intent comes
    from `MainThreadEditors`; per-tab `AnyInputDto` preservation lives in
    `TabSnapshotDto`; comments snapshot replay is answered by
    `CommentsProvider::CommentsSnapshot` on `sky:comments:snapshot`; notebook
    editor-properties/document-changed emissions, search pagination after a
    deterministic resource sort, per-entry keybinding recovery (only a non-array
    file backs up and emits `keybindings-malformed`), sync `updatedAt`/`data`
    envelope validation, DAP observer routing through `ObserveDapMessage` for
    all three adapter readers, localization `{0}`/`{1}` placeholder substitution
    in one pass, and refusal of non-path open/save dialog results are
    implemented. `WindowUI`'s `Window.OpenUri`/`openUri` routes external schemes
    (`http`/`https`/`mailto`/…) straight to `NativeHost/OpenExternal` without a
    Sky UI request and sends `file`/`untitled` through
    `sky://editor/openDocument`; `Window.ShowTextDocument` normalizes
    `[uri, options]`/object payloads (`position` -> 1-based `viewColumn`, `-2` =
    `Beside`, active = `null`) and returns Sky's
    `{ editorId, uri, viewColumn, preserveFocus }` reply (the legacy typed gRPC
    `Window/ShowTextDocument` handler is unreachable); `Window.ShowMessage`
    returns the selected action's numeric `handle` (or index) and `null` on
    dismissal; `Debug`'s `registerBreakpoints`/`unregisterBreakpoints` emit
    records carrying `id`, `line`/`character`, 1-based `lineNumber`/`column` and
    `location`; and `MainThreadNotebooks` releases each cell status-bar
    `cacheId` through `ExtHostNotebook$releaseNotebookCellStatusBarItems`.
    `MainThreadNotebooks` stores kernel DTOs and affinity and emits
    `sky://notebook/kernel-registered|updated|removed|affinity` (Sky registers
    the kernel with `INotebookKernelService`, forwards selection and calls
    `ExtHostNotebookKernels$executeCells`/`$cancelCells`); the Cocoon `Reverse`
    override revives kind-1 `ModelChange` cell-output `valueBytes`;
    `CommentsProvider::SendProvideCommentingRanges` backs the Sky
    commenting-range cache; `UserInterfaceProvider` sends dialog DTO options to
    Sky before the native fallback; `EnvironmentProvider::ResolveLanguage`/
    `ResolveUriScheme` feed `InitializationData`; `TerminalProvider` sends
    `$acceptDefaultProfile` at Cocoon connect (`SendDefaultProfileAtInit`),
    answers the built-in `land.default` profile locally and exposes
    `DefaultProfilePhase` (`ShellResolved` -> `ProfileSelected` ->
    `ChangedNotified`); `Providers::AsExternalUri` returns the shared
    `Components` reply and opens tunnels on demand; SCM
    `UpdateSourceControl`/`RegisterInputBox` refuse unknown handles with
    `InvalidArgument`; and `NativeHost::HostMisc` runs Linux `notify-send` for
    `nativeHost:showToast`. The unreachable typed gRPC `CocoonService` handlers
    under `Configuration/Source/RPC/CocoonService/` were removed (86 files) and
    the dead `Commands/CommandService`, `Configuration/ConfigurationService` and
    `Types` (`Types.rs`, `Request`, `Response`) scaffolds were pruned (five
    files); only the generic RPCs in `Vine.proto` are live (four each on
    `MountainService`/`CocoonService`, five on `RendererService`), and
    `Initialization::CancelOperation` and `Terminal::ResizeTerminal` are the
    only typed handlers with a live caller. The 46 legacy candidate files still
    present are retained only because checked-in tests or generated tables name
    them (`ReverseRoutes.ts`, the Track `Stat` derivation,
    `EditorBridge.test.ts` and VSCodeAPI `EVIDENCE`); `SkyChannels.ts`
    `EmittedFrom` skips `//! ## Legacy` modules, so they are no longer listed as
    emitters, and `TasksProvider` does not claim a typed `sky://task/execute`
    emitter. Host-stub edits in Mountain (`MainThreadLanguageModels` AI
    settings-search cancellation, `MainThreadNotebooks` execution projection,
    `LanguageModelProvider` limit, `Command/Bootstrap` dead registration, legacy
    marks on `RPC/{SCM,Processes,Debug,Commands/CommandValidation}`) and
    semantic-token edits (`WindServiceHandlers/LanguageFeatures.rs`,
    `CreateEffectForRequest/LanguageFeatures/CreateEffect.rs`, `LanguageFeatureProvider.rs`
    and its `FeatureMethods` semantic-token modules forward `previousResultId`)
    are static-only; no build, typecheck or test has exercised them.

- **Provider and Bridge Limits.**

    `Environment/IPCProvider` exposes the `IPC::Provider::Trait` notification
    and request/reply surface only: payload-chunk streaming and sidecar-to-main
    requests are not provider-level operations (Vine's multiplexer provides
    transport-level streaming and `Vine::Server` handles sidecar-to-main
    requests); provider-level streaming needs a Vine proto/trait extension.
    `Environment/WebviewProvider` treats custom protocols as navigation-policy
    state, cannot capture screenshots/thumbnails (Tauri 2.13 exposes no
    screenshot API) and models offline mode as provider state plus a
    content-script event. Chat and language-model state is not pushed to Sky:
    there is no `sky://chat/*` or `sky://languageModel/*` channel because Sky
    has no chat/LM UI bridge; the workbench reads its own services and the
    extension-host path runs through Cocoon reverse routes
    (`ExtHostChatProvider$*`, `ExtHostLanguageModelTools$*`, ...), with
    `sky://aiSettingsSearch/*` the one LM family that has a live Sky listener.
    Profile content and custom-editor outline/inline-diff/side-by-side-diff/
    navigation callbacks are not wired end to end: `MainThreadServices`'s
    `SendReadProfile`/`SendSaveProfile` have no caller, and
    `CustomEditorProvider`'s outline/inline/side-by-side/navigation/reveal
    helpers have no Sky/workbench consumer (see their Limits).

- **Lifecycle and Native Dialogs.**

    The system tray installs a real Show/Hide/Quit menu, tooltip and click
    handlers; `Shim/NativeBus` delegates `dialog:showOpenDialog`,
    `dialog:showSaveDialog` and `dialog:showMessageBox` to the native dialog
    implementation; Mountain and Air adopt Vine's `ConnectionLimit` (bounded
    accept stream, `MaxConnections`, `ConnectionTimeout`) for their gRPC
    servers.

- **Over-the-Air Updates.**

    Integrated update system using the `Air` 🪁 daemon for checking,
    downloading, and applying application updates with progress reporting and
    automatic restart. `Air` is an optional dependency: it compiles in only
    behind the `AirIntegration` feature (`AirIntegration = ["dep:Air"]`).

- **Work-Stealing Execution.**

    `Echo` 📣 is the work-stealing scheduler the runtime and the request path
    share, so a blocking native call on one task does not stall the others.

- **Private Networking.**

    `Mist` 🌫️ gives Land its own private DNS so components find each other
    locally (`*.editor.land`), and a WebSocket transport for the optional direct
    `Sky`↔extension-host path (`TierWebSocket=WebSocket`, default `Disabled`).
    The Hickory-backed DNS server is opt-in: the `MistDNS` feature (off by
    default) compiles it in and `MistDNS=Enabled` starts it at runtime. The Mist
    WebSocket transport is likewise opt-in: the `MistWebSocket` feature compiles
    it in and `TierWebSocket=Mist` starts it at runtime.

- **Derived FeatureSurface Tree.**

    `Water_Generated` compiles the tile tree **Water** 💧 emits
    (`Configuration/Generated/Water/`: `Contract.rs`,
    `ILanguageFeaturesService.rs`, `ILanguageFeaturesService.json`, `Matrix.rs`,
    `Module.rs`, `RPC.rs`, `Route.rs`, `Surfaces.rs`, `ExtHostRPC/`, `Node/`,
    `VSCodeAPI/`). `ProviderLookup` consults `Generated::Matrix::TILE` between
    the manual provider match and the wildcard `Passthrough` fallback.
    `Water_Override` adds the authored overlay (`Configuration/Override/Water/`,
    indexed by its own `Module.rs` + `Matrix.rs`): an override file wins over
    the generated file for the same surface. Both are off by default so a
    missing or stale tree never breaks the build.

- **Cocoon Bridges.**

    `Vine.CocoonService/ProcessMountainRequest` is dispatched by
    `Configuration/Source/RPC/CocoonService/GenericRequest/Dispatcher.rs`: an
    explicit `Routes` table handles fs, commands, dialogs, window, workspace,
    secrets, call/type hierarchy, provider acknowledgements
    (`registerUriHandler`, `registerTaskProvider`, `registerFileSystemProvider`,
    ...), `asExternalUri` and decoration-change notifications; any other method
    falls back to `Track::SideCarRequest::Fn` for methods
    claimed by `EffectClaims`. An unclaimed method answers `-32601` ("Method
    '<method>' not found"). Handler atoms read parameters through
    `GenericRequest/Parameters.rs`, which accepts both the object shape and the
    MainThread positional-array shape (`Cocoon`'s `RelayParameters` normalizes
    the common methods to objects). The unreachable typed handler families under
    `Configuration/Source/RPC/CocoonService/` (`Command`, `Extension`,
    `Provider`, `Save`, `Secret`, most of `Auth`, `FileSystem`, `SCM`, `Task`,
    `Terminal`, `TreeView`, `Window`, `Workspace`, and `Initialization`'s
    `InitExtensionHost`/`InitialHandshake`) were removed: no RPC in `Vine.proto`
    reached them. The remaining legacy modules (`Auth`, `Debug`, `FileSystem`,
    `Output`, `SCM`, `Task`, `Terminal`, `TreeView`, `Window`, `Workspace`) are
    reference only and retained because checked-in tests or generated tables
    still name their files; `Initialization` keeps only `CancelOperation`, which
    serves the live `cancel_operation` RPC, and `Terminal::ResizeTerminal`
    serves the `terminal.resize` notification through
    `GenericNotification::TerminalResize`. `SkyChannels.ts` `EmittedFrom` skips
    `//! ## Legacy` modules, so the retained legacy files are not listed as
    emitters and the dead `sky://task/execute` / `sky://task/terminate` channels
    were removed with their Sky listeners. `cocoon:notify` / `cocoon:request`
    (`IPC/WindServiceHandlers/Cocoon/{Notify,Request}.rs`) forward Sky/Wind
    calls to `cocoon-main` (one-way notify, or a request with a 5 s connect wait
    and 30 s reply timeout); both are wired in `DispatchMatch`. Notification
    dispatch is expanded to 38 method keys / 30 sky-emit handlers (plus `Track`
    fallback for claimed methods). The command relay is async:
    `_workbench.pickWorkspaceFolder` is native in `Command/Bootstrap.rs` and 26
    workbench commands are relay routes when `Capability/CommandRelay` is
    composed. At launch,
    `ProcessManagement/CocoonManagement/LaunchAndManageCocoonSideCar.rs` writes
    `CocoonInitData.json` (workspace folders, extensions, environment paths and
    `landConfiguration` carrying configuration data/keys) and passes its path to
    Cocoon as `LAND_INIT_DATA_FILE`.

- **Parity Gates.**

    The `ProviderLookup` suite verifies the generated table against the map and
    dictionary, including native handlers and overrides, and writes
    `Element/Water/Target/receipts/Mountain.json` with `status: verified` when
    run. The generated `Surfaces.rs` has 402 rows (28 `Native` / 374
    `Passthrough`, all `State: ProductTile`, 0 candidate rows); the authored
    override table has 195 rows (108 `Discard` / 46 `Native` / 41 `Relay`) and
    wins over the generated rows. All 195 generated `VSCodeAPI` `Passthrough`
    rows are covered by the override table (108 `Discard` / 46 `Native` / 41
    `Relay`). The effective `VSCodeAPI` table is 223 rows: 74 `Native` (28
    generated + 46 override) / 41 `Relay` / 108 `Discard` / 0 `Passthrough`; the
    override partition is 46 `Native` / 41 `Relay` over 51 manual tiles.
    `Tile.rs` has 51 manual tiles (including `commands/getCommands`,
    `window/showWarningMessage`, `window/showErrorMessage`,
    `workspace/applyEdit` and `workspace/saveAll`). Generated `RPC.rs` matches
    `Vine`'s generated `RPC.rs`. **Fidelity:** Water is the accurate generation
    pipeline (probes -> Tiles -> exported representations); the manual method
    currently used - reading VS Code source and porting it by hand while
    implementing Land - is the faithful one. Mountain gates cover
    `RPC_Route_Gate`, `RPC_Dispatch`, `ProviderLookup` and `Boundary`.
    Builds/checks were not re-run in this documentation pass.

- **Path Scheme and Surface Walker.**

    `Common::Surface::Path` is the single owner of the mapping between a surface
    id and the three files that can carry it (`Configuration/Source/` manual,
    `Configuration/Override/Water/` authored, `Configuration/Generated/Water/`
    Water); Mountain's `Configuration/Source/Path.rs` delegates to it while
    keeping its public constants and extractors.
    `Configuration/Source/Surface.rs` is the forward pass over
    `Generated/Rest/<Name>.rs`. Each file is a store (an unexpanded `Table!`
    invocation holding the rows) plus the walker that expands them into `TABLE`,
    `DIGEST`, `COUNT`, `ALL`, `Walk` and the table's lookup. The expanded form
    is written to `OUT_DIR/Expanded/<Name>.rs` and folded back until the set
    settles.

- **Build-Time Generation.**

    `Maintain::Build::Transaction::Mountain` is one ordered pipeline: prewarm the environment
    from every `.env.Land*` overlay, emit tier defaults and tier features,
    ensure the extension manifest, emit the derived tables, then hand the Tauri
    configuration to `tauri_build::build()`. The emitters live beside it:
    `Maintain/Configuration/Source/Build/Mountain/Model.rs` (editor model, track
    model, protocol authority, notice),
    `Maintain/Configuration/Source/Build/Mountain/Registry.rs` (commands,
    routes, terminals), `Maintain/Configuration/Source/Build/Mountain/Cfg.rs`
    (cfg flags), `Maintain/Configuration/Source/Build/Mountain/Environment.rs`
    (env prewarm) and `Maintain/Configuration/Source/Build/Mountain/Tauri.rs`.
    Tables are written to `Configuration/Generated/Rest/` - the generated tree
    under `Configuration/` - never to Cargo's `OUT_DIR`.

- **Tauri Configuration and Permissions.**

    `tauri.conf.json` aligns its CSP with Sky's shared `CSP.ts` and declares the
    `app.trayIcon` entry; `permissions/default.toml` allows 110 app commands
    (the source of truth is the `invoke_handler` block in
    `Binary/Main/Entry/Window.rs`); production `bundle.externalBin` ships
    `Binary/node`; `createUpdaterArtifacts` is `false`; and `Build.rs` uses the
    Cargo/Tauri defaults rather than custom command manifests.

- **Projected Editor Primitives.**

    `Configuration/Source/Editor.rs` consumes the generated `Model` type and its
    operations, produced from the `Editor` plan in `Knowledge.redb` by the build
    script through `Lower::Lowering::Entry::Plan::Fn`. `Lower/` is a macro over one string literal
    holding a `Land.BehaviouralIR/0` projection. It refuses anything it has no
    lowering for and emits the struct, its realised operations, and an
    `UNSUPPORTED` list naming the members it refused. It never reads a file,
    never parses TypeScript and never names OXC, which keeps the build closure
    free of `Maintain`.

- **Tier Gating.**

    Tier values arrive as build-time sentinels and are baked into
    `Generated/Rest/Environment.rs`. `LandFixTier` prints one ISO-timestamped
    boot banner listing every tier key the build discovered. The `Shim` layer
    (`Gate`, `NativeBus`, `SwallowMap`) is gated behind the `TierShim`
    environment variable (default `None`, zero overhead). Tier features are
    declared in `Cargo.toml` and mirrored in `Maintain::Build::Transaction::Mountain`
    (`Configuration/Source/Build/Mountain.rs`).

---

## Core Architecture Principles 🏗️

| Principle                       | Description                                                                                                                                                                                            | Key Components                                                   |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| **Implementation of Contracts** | Implement the abstract service `trait`s from `Common` 🧑🏻‍🏭, providing concrete logic for the application's architecture.                                                                                 | `Environment/*` providers                                        |
| **Separation of Concerns**      | Isolate service logic into distinct `Environment` provider modules, each responsible for a specific domain (e.g., `FileSystemProvider`, `DocumentProvider`).                                           | `Environment/*`, `Command/*`                                     |
| **Declarative Logic**           | Express complex operations as `ActionEffect`s, executed by `ApplicationRunTime` - composable, testable, and robust.                                                                                    | `RunTime/*`, `Track/*`, `Common`                                 |
| **Centralized State**           | Maintain a single, thread-safe `ApplicationState` struct managed by `Tauri` for data consistency across the entire application.                                                                        | `ApplicationState/*`                                             |
| **Secure & Performant IPC**     | Use `gRPC` for all communication with the `Cocoon` 🦋 sidecar, ensuring a well-defined and high-performance API boundary.                                                                              | `Vine/*`, `RPC/*`                                                |
| **UI-Backend Decoupling**       | Interact with `Wind` 🍃 exclusively through asynchronous `Tauri` commands and events, keeping the backend UI-agnostic.                                                                                 | `Binary/*`, `IPC/*`                                              |
| **Source Over Generated**       | A surface resolves manual → override → generated: `Configuration/Source/<Surface>.rs` wins over `Configuration/Override/Water/<Surface>.rs`, which wins over Water's `Configuration/Generated/Water/`. | `Path.rs`, `Surface.rs`, `Generated/Water/*`, `Override/Water/*` |
| **Build Is the Authority**      | One build script runs one ordered pipeline; every generated table lands in `Configuration/Generated/Rest/` beside the code that walks it, and every input is declared with `rerun-if-changed`.         | `Build.rs`, `Build/*`                                            |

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
    classDef water    fill:#e8f8ff,stroke:#1f9ed1,stroke-width:1px,stroke-dasharray:5 5,color:#003544;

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
            CocoonRPC["CocoonService generic RPCs (typed families legacy)"]:::mountain
        end
        subgraph BUILD["Maintain::Build::Transaction::Mountain - Build Pipeline"]
            Emitters["Maintain/.../Build/Mountain/ - Cfg \ Environment \ Model \ Registry \ Tauri"]:::water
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
        Water["Water 💧 - Generated/Water + Override/Water tree"]:::water
        Air["Air 🪁 - AirIntegration"]:::air
        Mist["Mist 🌫️ - private DNS + WebSocket"]:::air
    end

    TauriRuntime -- hosts --> SkyWind
    SkyWind -- tauri::invoke --> WindHandlers
    SkyEmit -- sky:// events --> SkyWind
    VineServer <-- gRPC loopback (NetworkCocoonPort, default 50052) --> CocoonHost
    Water -- Configuration/Generated/Water + Override/Water --> MOUNTAIN
    MOUNTAIN -- AirClient gRPC --> Air
    MOUNTAIN -- private DNS + WebSocket --> Mist
```

**Connection paths:**

| Path                                | Protocol                                                  | Use Case                                                                              |
| ----------------------------------- | --------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `Wind` 🍃/`Sky` 🌌 → `Mountain` ⛰️  | `tauri::invoke` (IPC)                                     | UI command dispatch and event push                                                    |
| `Cocoon` 🦋 → `Mountain` ⛰️         | `gRPC` over loopback, `NetworkCocoonPort` (default 50052) | Extension host ↔ native service calls                                                 |
| `Mountain` ⛰️ → `Cocoon` 🦋         | `gRPC` notifications via `Vine` 🌿                        | State updates, progress, output channels                                              |
| `Mountain` ⛰️ → `Wind` 🍃           | `sky://` Tauri events (`SkyEmit`)                         | Real-time UI state synchronization                                                    |
| `Mountain` ⛰️ → `Air` 🪁            | `AirClient` gRPC (`AirIntegration`)                       | OTA update checks and file downloads                                                  |
| `Mountain` ⛰️ → `Mist` 🌫️           | Private DNS + WebSocket transport                         | `*.editor.land` resolution and optional `Sky`↔extension-host IPC                      |
| `Water` 💧 → `Mountain` ⛰️          | Build dependency + generated files                        | `Configuration/Generated/Water/` rows and the `Configuration/Override/Water/` overlay |
| Environment providers → `Common` 🧑🏻‍🏭 | `trait` implementation                                    | Abstract service contracts fulfilled natively                                         |

---

## Key Components 🧩

| Component           | Path                                                  | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ------------------- | ----------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry       | `Configuration/Source/Library.rs`                     | Module index, `lib` + `staticlib` crate types, `pub fn main` for embedders.                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Binary Root         | `Configuration/Source/Main.rs`                        | The `[[bin]]` target's own root: one call into the library, so the two targets never share a file.                                                                                                                                                                                                                                                                                                                                                                                                    |
| Assembly            | `Configuration/Source/Assembly.rs`                    | Element assembly wiring.                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Template            | `Configuration/Source/Template.rs`                    | Mountain's local `M!` lexeme shapes (numeric and float parameter extraction).                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Path                | `Configuration/Source/Path.rs`                        | Delegates the surface id → `Source` / `Override` / `Generated` mapping to `Common::Surface::Path`, keeping Mountain's public API.                                                                                                                                                                                                                                                                                                                                                                     |
| Surface             | `Configuration/Source/Surface.rs`                     | Derived-table store and walker over `Generated/Rest/<Name>.rs`.                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Tile                | `Configuration/Source/Tile.rs`                        | Manual tile registry (`TILES`, `Known`, `Handle`, `Evidence_Of`, `Evidence_Errors`, `Path_Errors`) over the manual tiles in `VSCodeAPI/` and `ExtHostRPC/`; `RPC::Family` serves every `ExtHostRPC/...` surface.                                                                                                                                                                                                                                                                                      |
| TileSet             | `Configuration/Source/TileSet.rs`                     | Generic Water layer rows (`TileSet`, `Manual`, `RPC`, `Override`, `Generated`, `Contains`, `Find`, `Each`, `Layer`, `First`); preserves manual → RPC family → Override → Generated precedence.                                                                                                                                                                                                                                                                                                        |
| FactTable           | `Configuration/Source/FactTable.rs`                   | Generic Rest-fact row sets (`FactTable` markers for `AgentDirectories`, `Constants`, `TauriConfig`, `Lifecycle`, `EffectClaims`, `Freezes`, `Commands`, `Environment`, `Terminals`; `Rows`, `Walk`, `Find`, `Contains`, `Count`).                                                                                                                                                                                                                                                                     |
| Relay               | `Configuration/Source/Relay.rs`                       | Generic `Passthrough` relay tile: forwards a generated `Passthrough` row to Cocoon over Vine, applied after Override and Generated `Native` replay.                                                                                                                                                                                                                                                                                                                                                   |
| Boundary            | `Configuration/Source/Boundary.rs`                    | Product-plane boundary gate: forbidden research keys/deps/files/ledgers, silent nulls, candidate rows and unpromoted generated rows (`RouteState.json` `ProductTile`).                                                                                                                                                                                                                                                                                                                                |
| Editor              | `Configuration/Source/Editor.rs`                      | Native editor primitives realised from the `Editor` plan through `Lower::Lowering::Entry::Plan::Fn`.                                                                                                                                                                                                                                                                                                                                                                                                  |
| LandFixTier         | `Configuration/Source/LandFixTier.rs`                 | Boot tier banner listing every tier key the build discovered (`Generated/Rest/Environment.rs`).                                                                                                                                                                                                                                                                                                                                                                                                       |
| Build Pipeline      | `Maintain::Build::Transaction::Mountain`, `Configuration/Build.rs` | Ordered pipeline in Maintain (`Mountain/Cfg.rs`, `Environment.rs`, `Model.rs`, `Registry.rs`, `Tauri.rs`); Mountain's `Configuration/Build.rs` is the thin Tauri hook.                                                                                                                                                                                                                                                                                                                                |
| Generated (Water)   | `Configuration/Generated/Water/`                      | `Contract.rs`, `Matrix.rs`, `Module.rs`, `Surfaces.rs`, `VSCodeAPI/` - emitted by Water, never edited by hand.                                                                                                                                                                                                                                                                                                                                                                                        |
| Override            | `Configuration/Override/Water/`                       | Authored overlay: `Matrix.rs`, `Module.rs`, `Surfaces.rs`, `VSCodeAPI/languages/`; wins over Generated.                                                                                                                                                                                                                                                                                                                                                                                               |
| Generated (Rest)    | `Configuration/Generated/Rest/`                       | Build-derived tables (`Boundaries` ... `Views`, `Environment`, `Commands`, `Routes`, `Terminals`); store + walker per file.                                                                                                                                                                                                                                                                                                                                                                           |
| ApplicationState    | `Configuration/Source/ApplicationState/`              | Thread-safe state machine with `DTO`, `Internal` and `State`, persistence and recovery.                                                                                                                                                                                                                                                                                                                                                                                                               |
| Binary              | `Configuration/Source/Binary/`                        | Application lifecycle: `Build`, `Debug`, `DebugREPL`, `Extension`, `Initialize`, `IPC`, `Main`, `Register`, `Service`, `Shutdown`, `Tray`.                                                                                                                                                                                                                                                                                                                                                            |
| Command             | `Configuration/Source/Command/`                       | `Bootstrap`, `Composition`, `Registry`, `Relay` plus `Keybinding`, `LanguageFeature`, `SourceControlManagement`, `TreeView`.                                                                                                                                                                                                                                                                                                                                                                          |
| Environment         | `Configuration/Source/Environment/`                   | Concrete provider traits: `FileSystemProvider`, `DocumentProvider`, `TerminalProvider`, `WebviewProvider`, `DebugProvider`, `TestProvider`, ... plus `MountainEnvironment` and `Utility`.                                                                                                                                                                                                                                                                                                             |
| ExtensionManagement | `Configuration/Source/ExtensionManagement/`           | `Enablement`, `Gallery`, `Scanner`, `VsixInstaller` - discovery, manifests, NLS, VSIX.                                                                                                                                                                                                                                                                                                                                                                                                                |
| FileSystem          | `Configuration/Source/FileSystem.rs`                  | Native file-explorer tree-view provider for the workspace sidebar.                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| IPC                 | `Configuration/Source/IPC/`                           | `TauriIPCServer`, `WindServiceHandlers` (365 source files; `HandlerRegistry.json` registers 287 handlers), `SkyEmit`, `ConfigurationBridge`, `AdvancedFeatures`, `Common`, `DevLog`, `StatusReporter`, `WindAdvancedSync`, `WindServiceAdapters`.                                                                                                                                                                                                                                                     |
| VSCode              | `Configuration/Source/VSCode/`                        | VS Code module/symbol surfaces: `base/common/uri/URI/{parse,file,revive,toJSON,percentDecode,from}`, `base/common/marshallingIDs/MarshalledID/URI`, `editor/common/core/text/positionToOffsetImpl/PositionOffsetTransformer/getOffset`, `platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`, `workbench/api/common/extHostTypeConverters/GlobPattern/to` and `workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId`. |
| ProcessManagement   | `Configuration/Source/ProcessManagement/`             | `CocoonManagement` (spawns the sidecar and writes `CocoonInitData.json` for `LAND_INIT_DATA_FILE`), `NodeResolver` (nvm, fnm, asdf, volta, homebrew, shipped), `InitializationData`, `ExtractDevTag`.                                                                                                                                                                                                                                                                                                 |
| RPC                 | `Configuration/Source/RPC/`                           | gRPC service implementations: `CocoonService`, `Commands`, `Configuration`, `Debug`, `EchoAction`, `Telemetry`, `Terminals`, `Workspace`, `Vine`, `Windows`; under `Water_Generated` also `Dispatch`, `Gate` and `Family`.                                                                                                                                                                                                                                                                            |
| RunTime             | `Configuration/Source/RunTime/`                       | Effect execution engine: `ApplicationRunTime`, `Execute` with retry/timeout, graceful `Shutdown`.                                                                                                                                                                                                                                                                                                                                                                                                     |
| Shim                | `Configuration/Source/Shim/`                          | Deep-hook interception layer, gated behind `TierShim` (default `None`, zero overhead): `Gate`, `NativeBus`, `SwallowMap`.                                                                                                                                                                                                                                                                                                                                                                             |
| Track               | `Configuration/Source/Track/`                         | Central request dispatcher: `Effect`, `Evaluate`, `FrontendCommand`, `Predicate`, `Projection`, `SideCarRequest`, `UIRequest`, `Webview`.                                                                                                                                                                                                                                                                                                                                                             |
| Vine                | `Configuration/Source/Vine/`                          | gRPC layer: `Server`, `Client`; `Proto/Vine.proto` is the contract.                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Workspace           | `Configuration/Source/Workspace.rs`                   | Workspace file (`.code-workspace`) parsing and multi-root folder resolution.                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Lower               | `Lower/`                                              | `Model!` projection → Rust tokens; refuses what it has no lowering for.                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Model               | `Model/`                                              | `Capabilities.md`, `Changes.md`, `Commands.md`, `Manifest.md`, `Rails.md`.                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Proto               | `Proto/Vine.proto`                                    | `MountainService` and `CocoonService` gRPC contract.                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Test                | `Test/`                                               | Twenty-one test targets: `Assembly`, `Boundary`, `ChannelCoverage`, `ChannelServer`, `Depth`, `Discard`, `FeatureGates`, `FirstLaunch`, `Grove`, `OpenTextDocument`, `ProviderLookup`, `RPC_Dispatch`, `RPC_Route_Gate`, `Route`, `RouteGenerated`, `RouteSmoke`, `SurfacePaths`, `TileCohort`, `TileSet`, `FactTable`, `Wiring`.                                                                                                                                                                     |
| Entitlements        | `Entitlements.plist`                                  | macOS hardened-runtime entitlements referenced by `tauri.conf.json`.                                                                                                                                                                                                                                                                                                                                                                                                                                  |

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
│   │   ├── Path.rs                 # Surface -> Source/Override/Generated mapping
│   │   ├── Surface.rs              # Derived-table walker over Generated/Rest/<Name>.rs
│   │   ├── TileSet.rs              # Generic Water layer rows + precedence lookup
│   │   ├── FactTable.rs            # Generic Rest-fact row sets
│   │   ├── Editor.rs               # Projected editor primitives (Lower::Lowering::Entry::Plan::Fn)
│   │   ├── LandFixTier.rs          # Boot tier banner (Generated/Rest/Environment.rs)
│   │   ├── ApplicationState/       # DTO, Internal, State
│   │   ├── Binary/                 # Build, Debug, DebugREPL, Extension, Initialize,
│   │   │                           #   IPC, Main, Register, Service, Shutdown, Tray
│   │   ├── Command/                # Bootstrap, Composition, Registry, Relay,
│   │   │                           #   Keybinding, LanguageFeature, SCM, TreeView
│   │   ├── Environment/            # *Provider modules, Terminal, Utility,
│   │   │                           #   MountainEnvironment, ProviderTraitImplMacro
│   │   ├── ExtensionManagement/    # Enablement, Gallery, Scanner, VsixInstaller
│   │   ├── FileSystem.rs
│   │   ├── IPC/                    # TauriIPCServer, WindServiceHandlers, SkyEmit,
│   │   │                           #   ConfigurationBridge, AdvancedFeatures, Common
│   │   ├── VSCode.rs               # VS Code module/symbol surface tree
│   │   ├── VSCode/                 # base/common/uri/URI/{parse,file,revive,toJSON,percentDecode,from},
│   │   │                           #   base/common/marshallingIDs/MarshalledID/URI,
│   │   │                           #   editor/common/core/text/positionToOffsetImpl/PositionOffsetTransformer/getOffset,
│   │   │                           #   platform/contextkey/common/contextkey/ContextKeyExpr/deserialize,
│   │   │                           #   workbench/api/common/extHostTypeConverters/GlobPattern/to,
│   │   │                           #   workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId
│   │   ├── ProcessManagement/      # CocoonManagement, NodeResolver
│   │   ├── RPC/                    # CocoonService, Commands, Telemetry, Workspace...
│   │   ├── RunTime/                # ApplicationRunTime, Execute, Shutdown
│   │   ├── Shim/                   # Gate (TierShim), NativeBus, SwallowMap
│   │   ├── Track/                  # Effect, Evaluate, FrontendCommand, Webview...
│   │   ├── Vine/                   # Server, Client
│   │   └── Workspace.rs
│   ├── Build.rs                    # Ordered build pipeline (tiers, env, tables, Tauri)
│   ├── Build/                      # Cfg, Environment, Model, Registry, Tauri
│   ├── Generated/
│   │   ├── Rest/                   # Build-derived tables (Boundaries ... Views)
│   │   └── Water/                  # Water emit: Contract, Matrix, Module, Surfaces,
│   │                               #   VSCodeAPI/
│   └── Override/
│       └── Water/                  # Authored overlay: Matrix, Module, Surfaces,
│                                   #   VSCodeAPI/languages/
├── Lower/                          # Lower::Model! projection -> Rust tokens
├── Model/                          # Capabilities, Changes, Commands, Manifest, Rails
├── Proto/
│   └── Vine.proto                  # gRPC contract (MountainService, CocoonService)
├── Binary/                         # Bundled Node sidecar binary (externalBin)
├── capabilities/                   # Tauri capability declarations
├── permissions/
│   └── default.toml                # Tauri permission set
├── gen/                            # Tauri project scaffolds: apple/, android/, schemas/
├── app-icon.svg                    # One app-icon source; Maintain renders variants
├── icons/                          # Checked-in baseline icon set
├── scripts/
│   └── shell-integration/          # bash.rc, zsh.zsh, fish.fish, powershell.ps1
├── Documentation/
│   └── GitHub/                     # Architecture.md, DeepDive.md, NamingConventions.md
├── Test/
│   ├── Assembly.rs                 # Element assembly tests
│   ├── ProviderLookup.rs           # Generated table, override and Native replay parity
│   ├── RPC_Dispatch.rs             # Generated RPC dispatch adapter
│   ├── RPC_Route_Gate.rs           # Route gate over dispatch, gaps, Passthrough, silent null
│   ├── Discard.rs                  # Silent-null scan over Configuration/Source
│   ├── OpenTextDocument.rs         # First manual tile
│   ├── SurfacePaths.rs             # VSCode surface path and identity checks
│   ├── TileCohort.rs               # First tile cohort, registry, RPC family, Relay, evidence, path
│   ├── TileSet.rs                  # Generic Water layer rows and precedence
│   ├── FactTable.rs                # Generic Rest-fact rows and adapters
│   └── Boundary.rs                 # Product-plane boundary gate
├── Entitlements.plist              # macOS hardened-runtime entitlements
├── Info.plist
├── tauri.conf.json                 # Tauri v2 config: CSP, bundle, resources, tray
├── Cargo.toml
└── README.md
```

`app-icon.svg` is the one Land-local art input. `Maintain Icon` renders a
variant's accent into the SVG's `data-icon-role="accent"` slots, then
rasterises the PNG, ICO and ICNS files. `Maintain Build` generates the resolved
variant under `Target/Icon/<key>/` and passes those paths to Tauri through the
effective `--config` override. The checked-in `icons/` set remains the baseline
for `Maintain Run`, `tauri dev` and plain Cargo builds.

---

## In the Land Project 🔌

**Mountain** ⛰️ is the primary consumer of the `Common` 🧑🏻‍🏭 crate and a key
component in the `Land` 🏞️ monorepo. It depends on:

| Dependency                                                       | Role                                                                                      |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| **Common** 🧑🏻‍🏭                                                    | Abstract traits, DTOs, and the `ActionEffect` system                                      |
| **Echo** 📣                                                      | Work-stealing scheduler for task execution                                                |
| **Mist** 🌫️                                                      | Private `*.editor.land` DNS and optional WebSocket transport for `Sky`↔extension-host IPC |
| **Air** 🪁                                                       | Background daemon (OTA updates, indexing, search); optional behind `AirIntegration`       |
| **Vine** 🌿                                                      | gRPC protocol definitions and multiplexer                                                 |
| **Cache** 📦                                                     | Memory-mapped asset and path caches                                                       |
| **Lower**                                                        | `Model!` projection → Rust tokens, driven by `Lower::Lowering::Entry::Plan::Fn` at build time |
| **Core** 💧                                                      | Build-dependency: FeatureSurface map, name map and the generated tree                     |
| **Lexeme**, **Connective**, **Composite**, **Console**, **Rail** | Workspace substrates: lexeme shapes, cfg/tier emission, composition, logging and rails    |
| **Store**                                                        | bbtree-backed store: `Knowledge.redb` plans and queries                                   |

**Mountain** ⛰️ connects to:

| Component                | Protocol                                                              | Role                                                                                                    |
| ------------------------ | --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| **Wind** 🍃 / **Sky** 🌌 | `tauri::invoke` + `sky://` events                                     | UI WebView - command dispatch and state push                                                            |
| **Cocoon** 🦋            | `gRPC` via `Vine` 🌿 on loopback (`NetworkCocoonPort`, default 50052) | Node.js sidecar hosting the vanilla VS Code extension host                                              |
| **Air** 🪁               | `AirClient` gRPC (`AirIntegration`)                                   | Background daemon for file indexing, search, updates                                                    |
| **Grove** 🌳             | `gRPC` via `Vine` 🌿 (`grove`)                                        | Rust/WASM extension host for native extensions                                                          |
| **Water** 💧             | Build dependency + `Configuration/Generated/Water/`                   | Generated tile tree and `Configuration/Override/Water/` overlay                                         |
| **Mist** 🌫️              | Private `*.editor.land` DNS + WebSocket transport                     | Private DNS and optional `Sky`↔extension-host WebSocket (`TierWebSocket=WebSocket`, default `Disabled`) |

### Integration 🔗

| Consumer      | How Mountain Is Used                                                                                                                                                                                                                                                                                |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Water** 💧  | `Core` is a build-dependency; `Water emit` writes `Configuration/Generated/Water/` and the `Configuration/Override/Water/` overlay, compiled behind `Water_Generated` / `Water_Override`.                                                                                                           |
| **Sky** 🌌    | Hosts the Sky WebView; `tauri.conf.json` bundles `../Sky/Target/*` into the app resources (`index.html`, `_astro`, `Favicon`, `Isolation`, `Manifest.json`, `product.json`).                                                                                                                        |
| **Wind** 🍃   | Served through `tauri::invoke` commands and `sky://` events from `IPC/SkyEmit.rs`.                                                                                                                                                                                                                  |
| **Cocoon** 🦋 | Launched as the extension host sidecar (`Binary/node` as `externalBin`), hosting the vanilla extension host compiled by `Rest` and talking `gRPC` on loopback (`NetworkCocoonPort`, default 50052).                                                                                                 |
| **Rest** 🌊   | `Rest` compiles the pinned `VS Code` source into `Target/Microsoft/VSCode` (workbench tree, `out/vs/workbench/api/node/extensionHostProcess.js` and `extensions/`), which Mountain bundles from `../Rest/Target/Microsoft/VSCode/{extensions,out/vs,node_modules.asar}` into `Static/Application/`. |
| **Air** 🪁    | `AirClient` gRPC for update checks and file operations, only when `AirIntegration` is enabled.                                                                                                                                                                                                      |
| **Maintain**  | `tauri.conf.json`'s `beforeDevCommand` / `beforeBuildCommand` invoke the Sky build; `Maintain Place` applies the declared placement rows.                                                                                                                                                           |
| **Echo** 📣   | Shares the work-stealing scheduler the runtime and request path execute on.                                                                                                                                                                                                                         |

### Naming Authority 🧭

`Common::Surface::Path` is the single owner of the surface id scheme; Mountain's
`Path.rs` delegates to it while keeping its public constants and extractors. A
surface id is the slash-separated relative path of a hand-authored file under
`Configuration/Source/`, without the `.rs` suffix, e.g.
`VSCodeAPI/languages/registerDefinitionProvider`.

| Tree          | File (relative to the Mountain root)         | Owner                                      |
| ------------- | -------------------------------------------- | ------------------------------------------ |
| Manual Source | `Configuration/Source/<Surface>.rs`          | hand-authored; wins over everything        |
| Override      | `Configuration/Override/Water/<Surface>.rs`  | authored; wins over Generated              |
| Generated     | `Configuration/Generated/Water/<Surface>.rs` | Water (`Water emit`); never edited by hand |

- `tile` = `Mountain/<Surface>` - the key Water writes into
  `Generated/Water/Matrix.rs` and that lookup matches against a surface id.
- Index files sit at the root of the generated and override trees:
  `Configuration/Generated/Water/Module.rs` (modules) and `Matrix.rs` (tile
  rows), and the same two files in `Configuration/Override/Water/`.
- `Configuration/Generated/Water/ILanguageFeaturesService.rs` (and its `.json`
  mirror) is Water's `ProviderType` → surface-id map: generated, not a tile.
- `Configuration/Generated/Rest/<Name>.rs` is a different thing: a build-derived
  table that is both a store and a walker, included by `Surface.rs`.

### The Build Rule 📏

`Maintain::Build::Transaction::Mountain` is the only writer of derived tables. It declares
every input with `rerun-if-changed` (`Knowledge.redb`, `Cargo.toml`,
`tauri.conf.json`, `tauri.conf.json5`, `Proto/Vine.proto`), prewarms the
environment from every `.env.Land*` overlay, emits the tier defaults and tier
features gated on the features the crate actually declares, ensures the
extension manifest exists, and finishes by handing the configuration to
`tauri_build::build()`. Generated tables go to `Configuration/Generated/Rest/`

- not to Cargo's `OUT_DIR` - so a reader finds the data in the same
  `Configuration/` tree as the code that walks it.

---

## Getting Started 🚀

`Mountain` is a `Rust` crate and a core component of the **Land** repository. It
is built as part of the monorepo. For detailed build instructions, see
[`Documentation/GitHub/Building.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md).

### Prerequisites 📦

- **Rust** 1.85 or later (workspace `rust-version`, edition 2024)
- **Tauri** v2 CLI (`cargo install tauri-cli`)
- Protocol Buffer compiler (`protoc`) - required for `Proto/Vine.proto` codegen
- **Node.js** and **pnpm** - `tauri.conf.json` runs the `Sky` build before dev
  and before bundle
- macOS, Linux, or Windows build toolchain

### Build 📦

```bash
cd Element/Mountain
cargo build --release -p Mountain
```

### Build with Features 📦

```bash
# Default: ExtensionHostCocoon, AirIntegration, terminals,
# debug-protocol, scm-support, child-processes,
# Water_Generated, Water_Override,
# RouteServer, RouteWindow, RouteEmbedded, RouteIPC, RouteCocoon
cargo build --release

# Route-branch gates (all part of `default`; lean builds omit branches they
# never execute). A route branch that is compiled out logs/returns an explicit
# refusal instead of failing silently:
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

# Water_Generated and Water_Override are part of `default`: the product build
# compiles the ProductTile generated tree (`Contract`/`Surfaces`/`RPC`/
# `Matrix`) and the override overlay, and `Tile::Layer::Dispatch::Fn` routes IPC/RPC
# handlers through `ProviderLookup::Native::Handle::Fn`. Passing them explicitly is a no-op.
cargo build --release --features Water_Generated
cargo build --release --features Water_Override

# Minimal build (no extension host, no terminals, no generated tree; the
# unconditional manual tiles + Relay fallback still compile)
cargo build --release --no-default-features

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

The full `cargo test -p Mountain` suite is green (lib + all test targets
including `Route`, `RouteGenerated`, `RouteSmoke`, `ChannelServer`, `Grove`,
`FeatureGates` and `FirstLaunch`). `Test/FirstLaunch.rs` launches a built `.app`
when present and asserts the first-launch log has no `asset not found` /
`panicked` / `[ERROR]` lines (skips when no bundle exists). Shell scripts are
limited to `Run.sh` / `prepublishOnly.sh` by the repository ShellAllowlist gate.

### Run 🚀

```bash
cargo run --release -p Mountain
```

### Route (build organization) 🧭

Mountain resolves one **Route record** at boot (`Mountain::Route::Resolution::Resolve::Fn`) from
the environment and refuses an invalid combination naming the field
(`Invalid_Route: <Field>=<value>: ...`, exit code 2) before any service starts.
Dimensions: `Shell` (`Tauri`, `Browser`, `Node`, `Electron`), `Workbench`
(`Server`, `Static`, `Bundled`, `Sky`, `Embedded`, `RemoteWeb`, `Desktop`,
`None`), `ExtensionHost` (`ServerNode`, `CocoonNode`, `CocoonInProcess`,
`GroveWASM`, `WebWorker`, `None`), `Transport` (`ServerWS`, `TauriIPC`,
`TauriChannel`, `TauriEvents`, `WebSocketDirect`, `VineGRPC`, `VineGRPCWeb`,
`ElectronIPC`, `None`) and `Compile` (`Server`, `Static`, `IPC`,
`ExtensionHost`, `ExtensionHostWorker`, `Desktop`).

`Profile_Route` and `Overlay_Route` read Water's generated
`Configuration/Generated/Water/Route.rs` rows (`Kind: "Profile"` and
`Kind: "Overlay"`) when `Water_Generated` is on; the literal `PROFILES` and
`OVERLAYS` tuple tables stay as the Maintain-parsed record and the
`--no-default-features` fallback, pinned equal to the generated rows by
`Test/RouteGenerated.rs`. `PRESETS` (23) stays authored because the generated
table names only `R1`/`R2`/`R3`/`R42` and omits `Embedded`/`RemoteWeb` from its
combination grid.

| Env key                                                                           | Meaning                                                                                                                                                                                                                                                                                                                                                                                                       |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `LandRoute`                                                                       | Preset name: `Server`, `ServerBrowser`, `ServerNode`, `Sidecar`, `Sky`, `Bundled`, `Static`, `IPC`, `Embedded`, `Minimal`, `Grove`, `GroveWeb`, `Worker`, `WorkerBrowser`, `Remote`, `Headless`, `HeadlessWorker`, `Electron`, `VineGRPC`, `VineGRPCWeb`, `SkyVineGRPCWeb`, `BundledVineGRPCWeb`, `WorkerVineGRPCWeb`                                                                                         |
| `LandProfile`                                                                     | Existing build profile mapped onto a preset (`debug`, `debug-mountain`, `debug-electron`, `production`, `release`, `web-browser`, `bundler-preparation`, `debug-*-bundled`, `debug-server`, `debug-static`, `debug-ipc`, `debug-embedded`, `debug-minimal`, `debug-remote`, `debug-worker`, `debug-headless`, `production-*`, `release-*`); every profile and `.env.Land.*` overlay is preserved as a mapping |
| `LandShell`, `LandWorkbench`, `LandExtensionHost`, `LandTransport`, `LandCompile` | Per-dimension overrides applied after the preset/profile                                                                                                                                                                                                                                                                                                                                                      |
| `LandRemoteURL`                                                                   | Remote workbench URL for `Workbench=RemoteWeb` (`Initial_URL` prefers it, then the server URL, then the localhost fallback)                                                                                                                                                                                                                                                                                   |

Route branches in the boot path:

- `Workbench=Server` (R2): launches the vanilla Node server
  (`Element/Rest/Target/Microsoft/VSCode/serve.js --start-server --host 127.0.0.1 --port <LandServerPort|free> --without-connection-token --accept-server-license-terms --server-data-dir <dir>`),
  waits for health, sets the webview URL to the server URL
  (`http://127.0.0.1:<port>/?folder=...`), skips Cocoon, the `land://` DNS shim,
  the Mist WebSocket and Wind sync, and kills the server on exit
  (`ProcessManagement::ServerManagement`).
- `Workbench=Static`/`Bundled`/`Sky` (R4/R3/R3b): current behaviour - localhost
  plugin, static/bundled workbench, Cocoon unless `ExtensionHost=None` or
  `Disable=true`, Wind shims when `Workbench` is `Static`/`Sky`/`Bundled`/
  `Embedded`.
- `Transport=TauriChannel` (R5): Cocoon runs with the vanilla
  `IMainProcessService`/`ChannelClient` framing over Tauri IPC.
- `Transport=VineGRPC`/`VineGRPCWeb` (gRPC): `VineGRPC` is accepted only with
  `Shell=Tauri`; `VineGRPCWeb` is accepted with `Shell=Tauri` or `Browser`; both
  require `Workbench` `Static`/`Bundled`/`Sky`/`Embedded`. The generated matrix
  rows are `Combination/Tauri/<Workbench>/<ExtensionHost>/VineGRPC` (12) and
  `Combination/<Tauri|Browser>/<Workbench>/<ExtensionHost>/VineGRPCWeb` (24) for
  `CocoonNode`, `GroveWASM`, `WebWorker` and `None`. Mountain serves the generic
  `Vine.RendererService` (`Call`/`Notify`/`Cancel`/`OpenStream`/`Watch`) on the
  shared router; Wind/Sky select `GrpcChannelClient`. `Server`/`RemoteWeb` keep
  `ServerWS`, `Desktop` keeps `ElectronIPC`, `None` keeps
  `WebSocketDirect`/`None`, and Node routes keep `WebSocketDirect`/`None`.
  `Initialize` accepts HTTP/1.1 and installs `GrpcWebLayer` (binary gRPC-Web +
  CORS preflight/headers + trailer frame; `application/grpc-web-text` is 415),
  and the Tauri window injects the endpoint/session token/shell into the
  renderer globals (`__LAND_GRPC_*`). Every gRPC route requires `RouteCocoon`
  (including `ExtensionHost=None`/`GroveWASM`/`WebWorker`), because the renderer
  client still needs the Vine server compiled. Limits: binary gRPC-Web only;
  browser-shell routes need an external preload/host config for endpoint/token;
  the renderer token is visible to page scripts; TLS-enabled routes use an
  `https` loopback endpoint that the WebView must trust; tests are static/source
  gates, not a live WebView-to-server round trip.
- `Workbench=Embedded` (R30/R31): Tauri asset protocol (`WebviewUrl::App`), no
  localhost plugin; `ExtensionHost=None` (Minimal) skips Cocoon.
- `Workbench=RemoteWeb` (R12/R20/R38) and `Workbench=None` (headless R33) skip
  the Wind shims and localhost plugin; `Workbench=None` also skips the main
  window (`Route::Branch::Predicate::Opens_Window::Fn`).
- `Transport=TauriChannel`/`TauriIPC` (non-`Sky` workbench, R5): Mountain
  manages `IPC::ChannelServer` state and registers the `MountainChannelFrame`
  Tauri command/event (`{ frame: number[] }` request/reply, server-pushed frames
  on the `MountainChannelFrame` event). The server decodes vanilla
  `ChannelClient`/`ChannelServer` VQL frames (`VQL`, `Protocol`, `Server`),
  routes channels through `Registry` (`localFilesystem` → `file`, `diagnostics`
  → `diagnostic`, storage via `StorageChannel` with
  `getValue`/`getItems`/`updateItems`/`compareAndSwap`/`optimize`/`isUsed`), and
  refuses unknown channels/methods as `PromiseError` frames.
- Route smoke gates: `Test/RouteSmoke.rs` - R1/R2 (`Server`, `ServerBrowser`,
  `ServerNode`) launches the vanilla server with `ServerManagement::Args` and
  asserts HTTP 200 `/`, `workbench.js`/`workbench.css` assets, and the
  `Extension host agent started` log line; R4 (`Static`) asserts no Cocoon,
  localhost plugin, shims, window and URL contract; R33 (`Headless`) asserts
  Cocoon spawn, no shims/localhost/window/channel server.

### Key Dependencies 🧩

| Crate / Package        | Purpose                                                  |
| ---------------------- | -------------------------------------------------------- |
| `Common` 🧑🏻‍🏭            | Abstract traits, DTOs, and the `ActionEffect` system     |
| `Echo` 📣              | Work-stealing scheduler                                  |
| `Air` 🪁               | OTA update daemon client (optional, `AirIntegration`)    |
| `Mist` 🌫️              | Private `*.editor.land` DNS and WebSocket transport      |
| `Vine` 🌿              | gRPC protocol definitions and multiplexer                |
| `Cache` 📦             | Memory-mapped asset and path caches                      |
| `Core` 💧              | Build-dependency: FeatureSurface map and generated tree  |
| `Lower`                | `Model!` projection → Rust tokens                        |
| `Store`                | bbtree-backed store (`Knowledge.redb` plans and queries) |
| `keyring`              | Secure OS keychain access                                |
| `log` & `env_logger`   | Structured logging                                       |
| `portable-pty`         | Cross-platform native PTY for the integrated terminal    |
| `serde` & `serde_json` | Serialization / deserialization                          |
| `tauri`                | `^2.x` - windowing, WebView, command dispatch            |
| `tokio`                | Async runtime                                            |
| `tonic`                | `gRPC` server implementation                             |
| `keyring`, `aes-gcm`   | OS keychain secrets and AES-256-GCM channel encryption   |

---

## Security 🔒

Mountain enforces security at multiple layers:

| Layer                      | Mechanism                                                                                                           |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| **Process isolation**      | `Cocoon` 🦋 runs as a separate OS process - a crash in an extension does not take down the editor                   |
| **gRPC boundary**          | All extension host ↔ native communication crosses the `Vine` 🌿 `gRPC` protocol with typed messages                 |
| **Permission system**      | `IPC/TauriIPCServer/ValidatePermission.rs` and `IPC/AdvancedFeatures/CollaborationPermissions.rs` gate commands     |
| **Message encryption**     | `IPC/WindServiceHandlers/Encryption/` - encrypted message channels with configurable security policies              |
| **Secure storage**         | Native OS keychain via `keyring` for secrets, tokens, and credentials                                               |
| **Certificate management** | `Binary/Build/CertificateManager.rs` - TLS certificate generation, renewal, and health monitoring                   |
| **Path security**          | `Environment/Utility/PathSecurity.rs` - validates file paths to prevent directory traversal attacks                 |
| **WebView policy**         | `tauri.conf.json` ships a per-directive CSP (`default-src 'self' land:`, `trusted-types`, no asset protocol)        |
| **Hardened runtime**       | macOS bundle signs with `Entitlements.plist` and `hardenedRuntime: true`; `externalBin` is limited to `Binary/node` |
| **Tier gating**            | The `Shim` interception layer is off unless `TierShim` is set at build time (default `None`)                        |
| **Encryption**             | `IPC/WindServiceHandlers/Encryption/` and `RPC/Encryption` use AES-256-GCM for encrypted message channels           |
| **Workspace trust**        | `Workspace.RequestResourceTrust` / `IsResourceTrusted` gate extension capabilities per workspace                    |
| **VSIX permission checks** | `ExtensionManagement/VsixInstaller` checks declared permissions before installation                                 |
| **Audit logging**          | `Command/Track` validates permissions and writes an audit log for every dispatched request                          |
| **Telemetry**              | No production telemetry: PostHog is decommissioned, telemetry is gated and tree-shaken out of release builds        |
| **Signing**                | `Air` signs and verifies release artifacts (update checks, downloads, signature verification)                       |

---

## Compatibility 🔌

Mountain is designed to be compatible with:

| Target        | Integration                                                                                            |
| ------------- | ------------------------------------------------------------------------------------------------------ |
| **Wind** 🍃   | Serves as the backend via `Tauri` commands and `sky://` events                                         |
| **Cocoon** 🦋 | Communicates via `gRPC` on loopback (`NetworkCocoonPort`, default 50052) for extension host operations |
| **Sky** 🌌    | Hosts the `Sky` WebView as the primary UI surface; bundles its `Target/` output                        |
| **Air** 🪁    | Connects via `AirClient` gRPC for OTA updates and file operations (when `AirIntegration` is on)        |
| **Common** 🧑🏻‍🏭 | Implements all abstract service `trait`s from the `Common` crate                                       |
| **Echo** 📣   | Integrates with the work-stealing scheduler for task execution                                         |
| **Vine** 🌿   | Uses the `Vine.proto` gRPC protocol for all IPC                                                        |
| **Mist** 🌫️   | Connects to the private `*.editor.land` DNS and WebSocket transport                                    |
| **Water** 💧  | Compiles Water's generated tree and overlay behind `Water_Generated` / `Water_Override`                |
| **Grove** 🌳  | Rust/WASM extension host for native extensions, reached via `gRPC` (`grove`)                           |
| **Tauri v2**  | Built against `Tauri` v2 (`tauri.conf.json`, `capabilities/`, `permissions/default.toml`)              |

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
- [`Water`](https://github.com/CodeEditorLand/Water) 💧 - generated tree and
  FeatureSurface
- [`Cocoon`](https://github.com/CodeEditorLand/Cocoon) 🦋 - Extension host
  sidecar
- [`Grove`](https://github.com/CodeEditorLand/Grove)🌳 - Rust/WASM extension
  host for native extensions
- [`Vine`](https://github.com/CodeEditorLand/Vine) 🌿 - gRPC protocol
- [`Echo`](https://github.com/CodeEditorLand/Echo) 📣 - Work-stealing scheduler
- [`Air`](https://github.com/CodeEditorLand/Air) 🪁 - Background daemon
- [`Mist`](https://github.com/CodeEditorLand/Mist) 🌫️ - Private DNS and
  WebSocket transport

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

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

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

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mountain) |
[Report an Issue](https://github.com/CodeEditorLand/Mountain/issues) |
[Security Policy](https://github.com/CodeEditorLand/Mountain/security/policy)

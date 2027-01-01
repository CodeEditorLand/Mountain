# [`Mountain`][Mountain] ⛰️: Native Backend Application

[`Mountain`][Mountain] ⛰️ is the primary `Tauri` application and native `Rust`
backend for the [`Land`][Land] 🏞️ code editor. [`Mountain`][Mountain] ⛰️:

- Implements every abstract trait from [`Common`][Common] 🧑🏻‍🏭
- Hosts the [`Vine`][Vine] 🌿 gRPC server
- Manages application state
- Dispatches `Tauri` commands
- Orchestrates the [`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁 sidecars

The crate root lives at `Configuration/Source/Library.rs` and the binary target
at `Configuration/Source/Main.rs`. Build-derived tables live under
`Configuration/Generated/`, the Maintain-generated surface tables under
`Configuration/Generated/Surface/`, and the authored override table under
`Configuration/Override/Surface/`.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Application Lifecycle](#application-lifecycle)
3. [Module Architecture](#module-architecture)
4. [ApplicationState](#applicationstate)
5. [Environment and Providers](#environment-and-providers)
6. [Tauri Command System](#tauri-command-system)
7. [gRPC Service (Vine)](#grpc-service-vine)
8. [Process Management](#process-management)
9. [IPC and Event System](#ipc-and-event-system)
10. [Telemetry and Diagnostics](#telemetry-and-diagnostics)
11. [Extension Management](#extension-management)
12. [Shim Compatibility](#shim-compatibility)
13. [Related Documentation](#related-documentation)

---

```mermaid
sequenceDiagram
    participant M as Mountain main()
    participant TB as Tauri Builder
    participant AS as ApplicationState
    participant ME as MountainEnvironment
    participant ART as ApplicationRunTime (Echo)
    participant BK as Post-setup Task
    participant gRPC as Vine gRPC Server
    participant COCOON as Cocoon (Node.js)
    participant AIR as Air Daemon

    M->>TB: Tauri::Builder::default()
    TB->>AS: Create ApplicationState
    TB->>ME: Create MountainEnvironment
    TB->>ART: Create ApplicationRunTime (Echo scheduler)
    TB->>BK: Spawn detached post-setup task

    Note over BK: Post-setup sequence
    BK->>BK: Await user data directories
    BK->>BK: Configuration merge ∥ extension scan
    BK->>BK: Start Vine gRPC on 127.0.0.1:50051
    BK->>COCOON: Resolve entry, write CocoonInitData.json, spawn Node
    COCOON-->>COCOON: Self-handshake over RPCProtocol
    BK->>COCOON: Connect Vine client as cocoon-main on 127.0.0.1:50052
    BK->>AIR: Spawn Air and connect as air-main on [::1]:50053
    BK->>AS: Advance lifecycle phase to Ready
    Note over M,AIR: System ready for user interaction
```

## Overview 📋

[`Mountain`][Mountain] ⛰️ is a `Rust` binary built with `Tauri` v2 and `tonic`
`gRPC`:

- It is the single native process that owns OS-level capabilities (file system,
  terminal PTY, clipboard, dialogs)
- It coordinates the [`Cocoon`][Cocoon] 🦋 extension host and the optional
  [`Air`][Air] 🪁 background daemon
- It serves the renderer through `Tauri` IPC and the authenticated
  [`Vine`][Vine] 🌿 gRPC router

| Attribute    | Value                                                                                                                                                                                                        |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Language     | `Rust` (edition 2024)                                                                                                                                                                                        |
| Framework    | `Tauri` v2                                                                                                                                                                                                   |
| gRPC         | `tonic` + `prost`                                                                                                                                                                                            |
| Dependencies | [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣, [`Mist`][Mist] 🌫️, [`Vine`][Vine] 🌿, [`Cache`][Cache] 📦, `tauri`, `tauri-plugin-dialog`, `tauri-plugin-fs`, `tonic`, `prost`, `keyring`, `portable-pty`, `tokio` |
| Sidecars     | [`Cocoon`][Cocoon] 🦋 (`Node.js`), [`Air`][Air] 🪁 (`Rust` daemon, optional behind `AirIntegration`)                                                                                                         |
| Crate root   | `Configuration/Source/Library.rs`                                                                                                                                                                            |
| Binary root  | `Configuration/Source/Main.rs`                                                                                                                                                                               |

---

## Application Lifecycle 🔄

### Startup Sequence 🚀

```text
fn main()
    |
    v
1. Binary::Main::Entry::Boot::Fn()
    |
    +---> Single-instance claim or forward
    +---> Environment, dev-log and panic-hook setup
    +---> Tokio runtime and CLI query/parse
    +---> ApplicationState and workspace seeding
    +---> Echo scheduler and localhost port selection
    +---> Tauri builder, plugins, URI schemes and invoke handler
    +---> AppLifecycle::Setup::Fn
    |
    v
2. Setup hook:
    |
    +---> Tray, native command registration and IPC server
    +---> Main window build and CloseRequested intercept
    +---> User-data directory task and memento hydration
    +---> MountainEnvironment and ApplicationRunTime creation
    +---> Status reporter, advanced features and Wind sync registration
    +---> Spawn detached AppLifecycle::PostSetup::Fn task
    |
    v
3. Post-setup task:
    |
    +---> Await the user-data directory task
    +---> Trust the local workspace
    |
    +---> Stage 1 (parallel):
    |       - Configuration merge (ConfigurationInitialize)
    |       - Extension scan (ScanPathConfigure + ExtensionPopulate)
    |
    +---> Stage 2:
    |       - Vine::Server::Initialize on 127.0.0.1:50051
    |
    +---> Stage 3 (parallel):
    |       - Cocoon: resolve entry, write init data, spawn Node, connect
    |       - Air: spawn Air, connect as air-main
    |
    +---> Advance lifecycle phase Starting -> Ready
    +---> Schedule Restored (8 s) and Eventually (15 s) fallbacks
    |
    v
4. System ready for user interaction
    |
    +---> RunEvent::Ready: startup timing, power monitor, then the deferred
          diagnostics (feature availability summary and Tauri security drift)
```

The keyring default store is selected on first secret use
(`Environment::Language::SecretProvider::EnsureKeyringStore::Fn`), not in the
boot prelude.

### Shutdown Sequence 🛑

```text
1. Tauri window close requested or ExitRequested event
2. Vanilla server stopped when RouteServer is compiled in
3. ExtHostPower$onWillShutdown sent to Cocoon
4. ApplicationRunTime::Shutdown runs ShutdownWithRecovery
   (save state, flush operations, dispose terminals, stop Cocoon)
5. Echo scheduler stopped
6. Single-instance lock released
7. Binary::Shutdown::Exit::Fn exits with code 0
```

---

## Module Architecture 🗺️

```text
Configuration/Source/
+-- Library.rs                 - Crate root, module index, embeddable main
+-- Main.rs                    - Binary target root
+-- Binary/
|   +-- Main/
|   |   +-- Entry/             - Boot, Parse, Run, Setup, State, Window
|   |   +-- AppLifecycle/      - Setup, Registrations, Services, PostSetup, Window, Close
|   |   +-- IPCCommands.rs
|   |   +-- Tray.rs
|   +-- Build/                 - Tauri builder, plugins, window, service registry
|   +-- Host/                  - Tray, single instance, deep links, debug, extensions
|   +-- Initialize/            - CLI parse, log level, panic hook, port selector, state build
|   +-- IPC/                   - Tauri commands for configuration, messages, process, status
|   +-- Register/              - Command, IPC server, status reporter and Wind sync registration
|   +-- Service/               - ConfigurationInitialize, VineStart, CocoonStart, AirStart
|   +-- Shutdown/              - Exit, RuntimeShutdown, SchedulerShutdown
|
+-- ApplicationState/
|   +-- DTO/                   - Document, Extension, Marker, Surface, Workspace DTOs
|   +-- State/                 - ApplicationState, Workspace, Configuration, Extension,
|   |                            Feature, UI, TestProvider
|   +-- Internal/              - ExtensionScanner, PathResolution, Persistence, Recovery,
|                                Serialization, TextProcessing
|
+-- Environment/
|   +-- Core/                  - MountainEnvironment, EnvironmentProvider, Utility
|   +-- Workspace/             - Configuration, Document, FileSystem, Search, Workspace providers
|   +-- Language/              - LanguageFeature, LanguageModel, Localization, Chat providers
|   +-- Runtime/               - Terminal, Tasks, Debug, Test, Diagnostic providers
|   +-- Interface/             - StatusBar, Output, UserInterface, Webview, TreeView, Window providers
|   +-- Transport/             - IPC, Storage, SourceControlManagement providers
|
+-- RunTime/                   - ApplicationRunTime, Execute, Shutdown
+-- Track/                     - FrontendCommand, SideCarRequest, UIRequest, Webview, Effect
+-- Vine/                      - Server and Client for the gRPC layer
+-- RPC/                       - CocoonService, Generated dispatch, Service implementations
+-- Transport/                 - RendererAdapter over Tauri and gRPC transports
+-- ProcessManagement/         - CocoonManagement, InitializationData, NodeResolver,
|                                ServerManagement
+-- IPC/                       - TauriIPCServer, WindServiceHandlers, SkyEmit, ChannelServer,
|                                AdvancedFeatures, Cancellation, ConfigurationBridge,
|                                StatusReporter, WindAdvancedSync, WindServiceAdapters, DevLog
+-- Command/                   - Bootstrap, Registry, Composition, Relay, Keybinding,
|                                LanguageFeature, SourceControlManagement, TreeView
+-- ExtensionManagement/       - Enablement, Gallery, Scanner, VSIXInstaller
+-- FileSystem/                - Native read-only workspace tree-view provider
+-- VSCode/                    - Manual VS Code module/symbol surfaces
+-- VSCodeAPI/                 - Manual VSCodeAPI tiles implementing generated contracts
+-- ExtHostRPC/                - Manual ExtHostRPC tiles
+-- Diagnostics/               - debug_log!, ResearchPreview!, otel_span!, otel_event! and gates
+-- Shim/                      - Gate, NativeBus, SwallowMap
+-- Boundary/                  - Product-plane boundary gate
+-- Route/                     - Route dimensions, presets, resolution and branches
+-- Surface.rs                 - Derived-table store and walker over Generated/Rest
+-- Tile.rs / TileSet.rs       - Manual tile registry and surface layer lookup
+-- FactTable.rs               - Generic row sets over generated Rest tables
+-- Path.rs / Relay.rs         - Surface path mapping and Passthrough relay
+-- Wiring.rs / AtlasNodes.rs  - Mountain-local wiring graph declaration
+-- Editor.rs / Workspace.rs   - Projected editor primitives and workspace placeholder
+-- LandFixTier.rs             - Tier boot banner
+-- Assembly.rs / CLI.rs       - Element assembly and CLI query surface
```

The manual-to-generated lookup order is manual `Configuration/Source/` tile,
then the `RPC::Family` layer for `ExtHostRPC/...` surfaces, then
`Configuration/Override/Surface/`, then `Configuration/Generated/Surface/`, then
the `Relay` Passthrough fallback.

---

## ApplicationState 📦

The central state container managed by `Tauri`:

```rust
pub struct Struct {
    pub Workspace: WorkspaceState,
    pub Configuration: ConfigurationState,
    pub Extension: ExtensionState,
    pub Feature: FeatureState,
    pub UI: UIState,
    pub TestProviderState: Arc<RwLock<TestProviderState>>,
    pub GlobalMementoPath: Arc<Mutex<PathBuf>>,
    pub WorkSpaceMementoPath: Arc<Mutex<Option<PathBuf>>>,
}
```

| State Domain   | Access Pattern                   | Persistence                   |
| -------------- | -------------------------------- | ----------------------------- |
| Workspace      | `WorkspaceState`                 | Workspace memento path        |
| Configuration  | `ConfigurationState`             | `settings.json` files on disk |
| Extensions     | `ExtensionState`                 | Scan on startup and memento   |
| Features       | `FeatureState`                   | Mementos and generated tables |
| UI             | `UIState`                        | Transient request state       |
| Test providers | `Arc<RwLock<TestProviderState>>` | Transient                     |

- State is accessed through `Tauri`'s `State<ApplicationState>` managed type
- `ApplicationState::GetWorkSpaceIdentifier` hashes the configuration path or
  first workspace folder URI to a 16-hex-digit id, or returns `"NO_WORKSPACE"`
- `Configuration/Source/ApplicationState/Internal/Persistence` and `Recovery`
  own memento loading, saving and corruption handling
- `Configuration/Source/ApplicationState/Internal/ExtensionScanner` loads the
  pre-baked extension manifest cache and falls back to a live scan

---

## Environment and Providers 🧩

`Configuration/Source/Environment/Core/MountainEnvironment` implements every
provider trait from [`Common`][Common] 🧑🏻‍🏭. Each capability has a dedicated
provider under one of the six `Environment` groups:

| Provider                     | [`Common`][Common] 🧑🏻‍🏭 Trait | Implementation                      |
| ---------------------------- | --------------------------- | ----------------------------------- |
| `FileSystemProvider`         | `FileSystem`                | tokio native file operations        |
| `ConfigurationProvider`      | `Configuration`             | JSON read/write with merge          |
| `TerminalProvider`           | `Terminal`                  | portable-pty PTY management         |
| `UserInterfaceProvider`      | `UserInterface`             | quick pick, input box, dialogs      |
| `CommandProvider`            | `Command::Executor`         | Command registry + dispatch         |
| `DocumentProvider`           | `Document::Provider`        | Text document management            |
| `ExtensionManagementService` | `ExtensionManagement`       | VSIX install + manifest scan        |
| `SearchProvider`             | `Search`                    | ripgrep-based search                |
| `SecretProvider`             | `Secret`                    | OS keyring (`keyring` crate)        |
| `StorageProvider`            | `Storage`                   | JSON key-value with quotas          |
| `WorkspaceProvider`          | `Workspace`                 | Folder, trust and edit management   |
| `IPCProvider`                | `IPC::Provider`             | gRPC proxy to [`Cocoon`][Cocoon] 🦋 |

Provider groups:

| Group       | Path                                          | Examples                                                                                     |
| ----------- | --------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `Core`      | `Configuration/Source/Environment/Core/`      | `MountainEnvironment`, `EnvironmentProvider`, `NotebookProvider`, `SubscriptionProvider`     |
| `Workspace` | `Configuration/Source/Environment/Workspace/` | `ConfigurationProvider`, `DocumentProvider`, `FileSystemProvider`, `WorkspaceProvider`       |
| `Language`  | `Configuration/Source/Environment/Language/`  | `LanguageFeatureProvider`, `LanguageModelProvider`, `ChatProvider`, `AuthenticationProvider` |
| `Runtime`   | `Configuration/Source/Environment/Runtime/`   | `TerminalProvider`, `TasksProvider`, `DebugProvider`, `TestProvider`                         |
| `Interface` | `Configuration/Source/Environment/Interface/` | `StatusBarProvider`, `OutputProvider`, `UserInterfaceProvider`, `WebviewProvider`            |
| `Transport` | `Configuration/Source/Environment/Transport/` | `IPCProvider`, `StorageProvider`                                                             |

### Provider Registration 📝

`MountainEnvironment` holds the Tauri application handle, the shared
`ApplicationState` and the optional [`Air`][Air] 🪁 client. Provider trait
implementations are generated by `impl_provider!` from
`Configuration/Source/Environment/Core/ProviderTraitImplMacro.rs` so
`Common::Environment::Requires<T>` lookups resolve to the matching provider.

---

## Tauri Command System ⌨️

[`Mountain`][Mountain] ⛰️ registers `Tauri` commands in
`Configuration/Source/Binary/Main/Entry/Window/Build.rs` through
`tauri::generate_handler!`. Commands are grouped by domain. Request-oriented
commands delegate to the same `Track` dispatcher and `ApplicationRunTime` used
by gRPC requests, while direct commands (process, status and configuration
queries) call their module or provider directly.

### Registered Command Categories 🌅

| Category      | Example Commands                                                           | Handler                                                                                |
| ------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| IPC envelope  | `MountainIPCInvoke`, `MountainChannelFrame`                                | `Configuration/Source/IPC/TauriIPCServer` and `Configuration/Source/IPC/ChannelServer` |
| Configuration | `MountainGetWorkbenchConfiguration`, `MountainUpdateConfigurationFromWind` | `Configuration/Source/Binary/IPC/Configuration`                                        |
| Terminal      | `LocalPTYCreateProcess`, `localPty:*`                                      | `Configuration/Source/Environment/Runtime/TerminalProvider`                            |
| Dialog        | `nativeDialog:*`, `dialog:*`                                               | `Configuration/Source/IPC/WindServiceHandlers/Native/NativeDialog`                     |
| Clipboard     | `nativeHost:*`                                                             | `Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost`                       |
| Extension     | `extensions:*`, `extension:*`, `extensionLock:*`                           | `Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement`                     |
| Search        | `search:*`                                                                 | `Configuration/Source/Environment/Workspace/SearchProvider`                            |
| Window        | `window:*`, `editor:*`                                                     | `Configuration/Source/IPC/WindServiceHandlers/Editor/UI`                               |
| Lifecycle     | `lifecycle:advancePhase`, `nativeHost:quit`, `nativeHost:exit`             | `Configuration/Source/Binary/Shutdown` and lifecycle handlers                          |

`Configuration/Source/IPC/TauriIPCServer` exposes the envelope and
correlated-invoke commands (`mountain_ipc_invoke`,
`mountain_ipc_receive_message`, status and performance), while
`Configuration/Source/IPC/ChannelServer` serves the `MountainChannelFrame`
channel protocol when `RouteIPC` is compiled in: single-frame `{ frame }` and
compact batch `{ batch: string }` invokes (base64 of big-endian length-prefixed
concatenated frames), with batch frames processed in arrival order and every
produced reply frame returned in order.

---

## gRPC Service ([`Vine`][Vine] 🌿) 🌐

```mermaid
graph LR
    CLIENT["Cocoon, Wind or Air client"] --> VINE["Vine gRPC server<br/>MountainService, CocoonService, RendererService"]
    VINE --> HANDLERS["Service handlers<br/>Vine/Server and RPC/"]
    HANDLERS --> STATE["ApplicationState"]
    HANDLERS --> ENV["Environment providers"]
    HANDLERS --> PROC["ProcessManagement<br/>Cocoon and Air"]
```

[`Mountain`][Mountain] ⛰️ hosts the [`Vine`][Vine] 🌿 gRPC server for
[`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁 and renderer communication.

### Server Configuration ⚙️

```rust
// Server listens on 127.0.0.1:50051 with a per-session token and optional TLS
let _SessionToken = Vine::Security::Token::SessionToken::Fn();
let RoutePolicy = Vine::Route::PolicyResolve::Policy_From_Env::Fn();

let Interceptor =
    Vine::Server::Security::SessionInterceptor::SecuritySessionInterceptor::FromPolicy(&RoutePolicy);

let mut Builder = match Vine::Security::TLS::ServerTLSFromEnv::Fn()? {
    Some(TLS) => Server::builder().tls_config(TLS)?,
    None => Server::builder(),
};

let Router = Builder
    .accept_http1(true)
    .add_service(gRPCWebLayer.layer(InterceptedService::new(
        MountainServiceServer::new(MountainService),
        Interceptor.clone(),
    )))
    .add_service(gRPCWebLayer.layer(InterceptedService::new(
        CocoonServiceServer::new(cocoon_service_impl),
        Interceptor.clone(),
    )))
    .add_service(gRPCWebLayer.layer(InterceptedService::new(
        RendererServiceServer::new(renderer_service_impl),
        Interceptor,
    )));

Vine::Server::SpawnBindTask::Fn("MountainService".to_string(), MountainAddress, Router)?;
```

- Both the [`Mountain`][Mountain] ⛰️ address and the [`Cocoon`][Cocoon] 🦋
  address are validated as loopback socket addresses; the [`Cocoon`][Cocoon] 🦋
  address is logged only and never bound by [`Mountain`][Mountain] ⛰️
- The per-session shared secret is read from `VINE_AUTH_TOKEN` when set and
  generated otherwise; clients send it in the `x-vine-auth-token` metadata key
- Optional TLS is enabled with `MOUNTAIN_ENABLE_TLS` and certificate paths from
  `Vine::Security::Env`
- Every mounted service shares the session interceptor, the 4 MB message-size
  cap, the connection limit and the `gRPCWebLayer` adapter
- `Server::accept_http1(true)` plus `gRPCWebLayer` accept binary gRPC-Web
  (`ConnectWeb`) on the same loopback port; `application/grpc-web-text` is
  refused with 415

### Service Handlers 📋

| Service         | RPC                                 | Handler Module                                                                                                                                  |
| --------------- | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| MountainService | ProcessCocoonRequest                | `Configuration/Source/Vine/Server/MountainVinegRPCService`                                                                                      |
| MountainService | SendCocoonNotification              | `Configuration/Source/Vine/Server/MountainVinegRPCService`                                                                                      |
| MountainService | CancelOperation                     | `Configuration/Source/Vine/Server/MountainVinegRPCService`                                                                                      |
| MountainService | OpenChannelFromCocoon               | `Configuration/Source/Vine/Server/MountainVinegRPCService`                                                                                      |
| CocoonService   | ProcessMountainRequest              | `Configuration/Source/RPC/Cocoon/CocoonService`                                                                                                 |
| CocoonService   | SendMountainNotification            | `Configuration/Source/RPC/Cocoon/CocoonService`                                                                                                 |
| CocoonService   | CancelOperation                     | `Configuration/Source/RPC/Cocoon/CocoonService`                                                                                                 |
| CocoonService   | OpenChannelFromMountain             | `Configuration/Source/RPC/Cocoon/CocoonService`                                                                                                 |
| RendererService | Call/Notify/Cancel/OpenStream/Watch | `Configuration/Source/Vine/Server/RendererService` (shared `dispatch_renderer_method` seam in `Configuration/Source/Transport/RendererAdapter`) |

All three services are mounted on the same authenticated `tonic` router
(`Configuration/Source/Vine/Server/Initialize.rs`). `RendererService` is
selected by the `VinegRPC`/`VinegRPCWeb` routes through [`Wind`][Wind] 🍃's
`gRPCChannelClient`, while the Tauri invoke transport stays the default. The
router accepts HTTP/1.1 and installs `gRPCWebLayer` so the renderer's
`ConnectWeb` transport can reach the same loopback port; the Tauri window
injects the endpoint, session token and shell into `window.__LAND_GRPC_*`. Those
`__LAND_GRPC_*` names are frozen `__LAND_*` SCREAMING_SNAKE_CASE renderer wire
globals (`GRPC` uppercase by convention), preserved verbatim across
Mountain/Sky/Wind.

### Port Map 🔌

| Endpoint                   | Default address   | Owner                                                              |
| -------------------------- | ----------------- | ------------------------------------------------------------------ |
| MountainService            | `127.0.0.1:50051` | `Configuration/Source/Vine/Server/Initialize.rs`                   |
| [`Cocoon`][Cocoon] 🦋 gRPC | `127.0.0.1:50052` | [`Cocoon`][Cocoon] process, connected by [`Mountain`][Mountain] ⛰️ |
| [`Air`][Air] 🪁 gRPC       | `[::1]:50053`     | [`Air`][Air] process, connected by [`Mountain`][Mountain] ⛰️       |

---

## Process Management ⚙️

### [`Cocoon`][Cocoon] 🦋 Management 🔄

The `CocoonManagement` module handles the [`Cocoon`][Cocoon] 🦋 sidecar
lifecycle:

1. **Entry resolution**:
   `Configuration/Source/ProcessManagement/CocoonManagement/Launch/ResolveBootstrapScript.rs`
   finds [`Cocoon`][Cocoon] 🦋's
   `Target/Bootstrap/Implementation/Cocoon/Main.js` in the Tauri resource
   directory, executable-relative dev paths or cwd-relative paths
2. **Init data**:
   `Configuration/Source/ProcessManagement/InitializationData/ExtensionHost`
   builds the `IExtensionHostInitData` payload, writes `CocoonInitData.json`
   under the application data directory and passes its path as
   `LAND_INIT_DATA_FILE`
3. **Environment construction**:
   `Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs`
   sets `VSCODE_PIPE_LOGGING`, `VSCODE_VERBOSE_LOGGING`, `VSCODE_PARENT_PID`,
   `CocoonSessionID`, `LAND_EXTHOST_SOCKET`, `LAND_EXTHOST_TRANSPORT=Pipe`,
   `MOUNTAIN_GRPC_PORT`, `COCOON_GRPC_PORT`, `VINE_AUTH_TOKEN`, optional
   `COCOON_WS_PORT`/`COCOON_WS_SECRET`, `PATH`, `HOME`, `Product*`/`Tier*`/
   `Network*` variables and the diagnostics allowlist
4. **Process spawn**: `tokio::process::Command` spawns the resolved Node binary
   with the [`Cocoon`][Cocoon] 🦋 entry script, a cleared environment, the built
   environment map and piped stdin/stdout/stderr; `ForwardCocoonLogs` forwards
   output to the dev log
5. **Handshake**: the sidecar hosts the vanilla VS Code extension host and
   self-handshakes over `RPCProtocol` (`Ready` -> `IExtensionHostInitData` ->
   `Initialized`); [`Mountain`][Mountain] ⛰️'s [`Vine`][Vine] 🌿 client connects
   as `cocoon-main` to `http://127.0.0.1:50052` with a 30-second connect budget
6. **Post-connect pushes**: once connected, [`Mountain`][Mountain] ⛰️ sends the
   telemetry level, language ids, default terminal profile and status-bar
   entries across the handshake window
7. **Health monitoring**: `Health::MonitorCocoonHealthTask` watches the child;
   crashes schedule a restart through `SpawnRestartHandler` with a 200 ms
   initial backoff, 2 s ceiling and a restart budget of 5 attempts in 300
   seconds
8. **Shutdown**: deliberate shutdown suppresses restart, `HardKillCocoon` force
   terminates the stored child and clears the extension provider and
   subscription registries, and `SweepStaleCocoon` removes a stale listener on
   the [`Cocoon`][Cocoon] 🦋 port before launch

### [`Air`][Air] 🪁 Management 🔄

The `AirStart` module handles the [`Air`][Air] 🪁 sidecar lifecycle:

1. **Gating**: spawn is gated on the `AirIntegration` Cargo feature and the
   `Spawn` environment variable; `Spawn=0` or `Spawn=false` skips it
2. **Process spawn**:
   `Configuration/Source/Binary/Service/AirStart/LaunchAndConnectAir.rs`
   resolves the [`Air`][Air] 🪁 binary and spawns it detached with
   `VINE_AUTH_TOKEN`, `AIR_GRPC_ADDRESS`, `AIR_GRPC_BIND_ADDRESS` and
   `AIR_LOG_DIR`
3. **gRPC connection**: connects via [`Vine`][Vine] 🌿 as `air-main` to
   `http://[::1]:50053`
4. **Log drain and reaping**: [`Air`][Air] 🪁 stdout/stderr are forwarded to
   [`Mountain`][Mountain] ⛰️'s dev log and the child is reaped in a detached
   task
5. **Degradation**: `AirStart` returns `Ok(())` on every failure path; the
   workbench runs without [`Air`][Air] 🪁 and its background capabilities

`Configuration/Source/ProcessManagement/ServerManagement` owns the vanilla Node
server lifecycle for the `Workbench=Server` route when `RouteServer` is compiled
in.

---

## IPC and Event System 📡

[`Mountain`][Mountain] ⛰️ pushes state to [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌
through `Configuration/Source/IPC/SkyEmit`, which emits `sky://` channels over
`Tauri`'s event system:

```rust
// Emit a configuration change channel through the logged renderer wrapper
crate::IPC::SkyEmit::LogSkyEmit(
    AppHandle,
    "sky://configuration/changed",
    serde_json::json!({ "keys": ["editor.fontSize", "workbench.colorTheme"] }),
)?;
```

### Event Catalog 📜

| Channel family        | Examples                                                                            | Trigger                            |
| --------------------- | ----------------------------------------------------------------------------------- | ---------------------------------- |
| Lifecycle             | `sky://lifecycle/phaseChanged`, `sky://lifecycle/willShutdown`                      | Startup phase and shutdown         |
| Configuration         | `sky://configuration/changed`                                                       | Configuration save                 |
| Extensions            | `sky://extensions/installed`, `sky://extensions/uninstalled`                        | Extension install or remove        |
| Terminal              | `sky://terminal/create`, `sky://terminal/data`, `sky://terminal/property-changed`   | PTY lifecycle and output           |
| Editor                | `sky://editor/active-changed`, `sky://editor/revealRange`, `sky://editor/tab-close` | Editor state changes               |
| Output and progress   | `sky://output/*`, `sky://progress/*`, `sky://notification/*`                        | Channels, progress and notices     |
| Storage and workspace | `sky://storage/changed`, `sky://workspace/enter`                                    | Storage writes and workspace entry |
| Webview               | `sky://webview/configuration-update`, `sky://webview/theme-update`                  | Webview configuration changes      |

Incoming renderer requests arrive through `Tauri` commands and are dispatched by
`Configuration/Source/IPC/WindServiceHandlers` category routers into `Track` and
`ApplicationRunTime`. `Configuration/Source/IPC/Common` owns the shared request
and response envelope, and `Configuration/Source/IPC/Cancellation` owns
correlation-id cooperative cancellation for the invoke and envelope paths.

---

## Telemetry and Diagnostics 📊

Telemetry is OTLP-only and dev-opt-in.

### Configuration ⚙️

The build reads the Land root `.env.Land.Telemetry` keys `Pipe`, `Emit`,
`Capture`, `Trace` and `Record`. The checked-in Land root overlay sets:

| Key       | Value                   | Meaning                                                                                        |
| --------- | ----------------------- | ---------------------------------------------------------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318` | OTLP HTTP collector endpoint                                                                   |
| `Emit`    | `false`                 | Per-tier OTLP switch (`Configuration/Source/Binary/Build/Support/Telemetry/Constants/OTLP.rs`) |
| `Capture` | `false`                 | Master telemetry kill switch                                                                   |
| `Trace`   | empty                   | Span and tag filter                                                                            |
| `Record`  | `0`                     | Dev-log file sink switch, not an OTLP payload mirror                                           |

Code fallback defaults are `Emit=true`, `Capture=true` and `Trace=all`; the
checked-in overlay overrides them to the off state. `Record` is read by
`Configuration/Source/IPC/DevLog/Sink/WriteToFile` and gates the session dev-log
file sink.

### Build Constants and Runtime Gates 🧪

- `Configuration/Source/Binary/Build/Support/Telemetry/Constants` declares
  `Capture`, `Endpoint`, `OTLP` and `Trace`; each value is fixed at compile time
  with `env!`
- `Configuration/Source/Binary/Build/Support/Telemetry/HydrateRuntimeEnvironment.rs`
  copies non-empty `Pipe`, `Emit` and `Capture` values into the process
  environment in debug builds when the variable is unset
- `Diagnostics` owns `debug_log!`, `ResearchPreview!`, `otel_span!` and
  `otel_event!`, plus the runtime gates `DebugEnabled`, `TelemetryEnabled`,
  `TraceAllows`, `TraceTagEnabled` and `EmissionAllowed`
- `Configuration/Source/Diagnostics/Emit/EmitSpan.rs` and
  `Configuration/Source/Diagnostics/Emit/EmitEvent.rs` emit completed spans
  through `Console::Telemetry`;
  `Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs` is the gated span path
- `Configuration/Source/RPC/Service/Telemetry/TelemetryService` captures the
  OTLP gate at construction and records events, metrics and spans through the
  `telemetry` dev-log tag
- Span timestamps are Unix-epoch nanoseconds from
  `Configuration/Source/Diagnostics/NowNano.rs` and
  `Configuration/Source/IPC/DevLog/NowNano.rs`; event spans have zero duration
  because the OTLP path carries only start and end nanoseconds
- Release builds compile telemetry out: `EmissionAllowed`, `EmitOTLPSpan`,
  `TelemetryEnabled` and `HydrateRuntimeEnvironment` all require
  `debug_assertions`, and the `Telemetry` Cargo feature is off by default
- `Trace` is a comma-separated tag list: `all` enables everything, `otel` and
  `telemetry` enable every span, and a tag matches a span name or its leading
  segment; an unset `Trace` emits telemetry spans while
  `Configuration/Source/IPC/DevLog/IsEnabled` treats an unset or empty `Trace`
  as disabling every dev-log tag

---

## Extension Management 🧩

| Operation  | Implementation                                                                                               |
| ---------- | ------------------------------------------------------------------------------------------------------------ |
| Scan       | `Configuration/Source/ExtensionManagement/Scanner` walks extension directories and parses `package.json`     |
| Install    | `Configuration/Source/ExtensionManagement/VSIXInstaller` extracts VSIX archives into the extension directory |
| Uninstall  | `Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension` removes the extension directory |
| List       | `Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsGetInstalled`         |
| Gallery    | `Configuration/Source/ExtensionManagement/Gallery` queries the gallery and downloads VSIX packages           |
| Enablement | `Configuration/Source/ExtensionManagement/Enablement` tracks global and workspace scoped enablement          |

### Boot-Time Cache ⚡

The build pipeline ensures `extensions.manifest.json` is produced with the
bundle resources. At runtime
`Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache`
reads that manifest from the binary directory or the bundled resources
directory.

- Bundled caches skip the 24-hour staleness check
- A missing, stale, unreadable, unparseable, wrong-version or empty cache
  returns `Ok(None)` and falls back to `ScanAndPopulateExtensions`
- `ScanAndPopulateExtensions` scans every extension root in parallel and writes
  the result for subsequent runs

### Per-Request Cache 📦

`ExtensionsGetInstalled` caches installed-extension results per
`ExtensionTypeFilter` (builtin, user, all) and per scan generation, so the first
call pays the scan cost and later calls reuse the cached result.

---

## Shim Compatibility 🛡️

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level (🟠
> orange) and the application service level (🔵 blue). Gated behind `TierShim`
> env var (default: `None` - zero overhead). See the [Shim documentation][Shim].

**Shim Modules:** `Configuration/Source/Shim/` contains `Gate`, `NativeBus` and
`SwallowMap`. `Gate` reads the compile-time `TierShim` value, `NativeBus`
provides direct Rust handlers for redirected IPC methods, and `SwallowMap`
decides whether an IPC method is swallowed, passed through or redirected.

---

## Related Documentation 📚

- [README][README] - [`Mountain`][Mountain] ⛰️ documentation index and source
  map
- [Deep Dive][DeepDive] - Module-level implementation details
- [Naming Conventions][NamingConventions] - PascalCase, provider and DTO rules
- [Common][CommonArchitecture] 🧑🏻‍🏭 - Abstract trait definitions
- [Echo][EchoArchitecture] 📣 - Task scheduler integration
- [Mist][MistArchitecture] 🌫️ - DNS isolation
- [Air][AirArchitecture] 🪁 - Background daemon
- [Vine][VineArchitecture] 🌿 - `gRPC` protocol definitions
- [Cocoon][CocoonArchitecture] 🦋 - Node.js extension host
- [BuildPipeline][BuildPipeline] - Build pipeline
- [InterComponentProtocol][InterComponentProtocol] - Protocol specification

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mountain) |
[Report an Issue](https://github.com/CodeEditorLand/Mountain/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[DeepDive]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/DeepDive.md
[README]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[NamingConventions]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/NamingConventions.md
[CommonArchitecture]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[EchoArchitecture]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[VineArchitecture]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[CocoonArchitecture]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/Architecture.md
[AirArchitecture]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[MistArchitecture]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/Architecture.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[Shim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md

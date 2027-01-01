# [`Mountain`][Mountain] ⛰️ Deep Dive and Architecture

[`Mountain`][Mountain] ⛰️ provides the native foundation for the Land services:
it implements the abstract service traits from [`Common`][Common] 🧑🏻‍🏭, hosts the
[`Vine`][Vine] 🌿 gRPC server, manages application state, dispatches `Tauri`
commands and orchestrates the [`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁
sidecars. This document details the concrete modules behind the
[Architecture][Architecture] overview.

---

## Table of Contents 📑

1. [Core Architecture Principles](#core-architecture-principles)
2. [ApplicationRunTime and Dispatch](#applicationruntime-and-dispatch)
3. [ApplicationState and Persistence](#applicationstate-and-persistence)
4. [Vine gRPC Communication](#vine-grpc-communication)
5. [Process Management and Cocoon](#process-management-and-cocoon)
6. [Initialization Data](#initialization-data)
7. [IPC Handler Architecture](#ipc-handler-architecture)
8. [Encryption Provider](#encryption-provider)
9. [Extension Scanning and Cache](#extension-scanning-and-cache)
10. [Telemetry and Diagnostics](#telemetry-and-diagnostics)
11. [Security and Boundaries](#security-and-boundaries)
12. [Development Guidelines](#development-guidelines)
13. [Related Documentation](#related-documentation)

---

## Core Architecture Principles 🏗️

| Principle                         | Description                                                                                                                                                       | Key Components Involved                                                                                                            |
| :-------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------------------------------------------- |
| **Native Service Implementation** | Provide concrete implementations of the abstract service `trait`s defined in the [`Common`][Common] 🧑🏻‍🏭 crate.                                                     | `Environment/*` providers                                                                                                          |
| **Effect System Execution**       | Execute declarative `ActionEffect`s through `ApplicationRunTime`, which bridges effect descriptions with native capabilities and the [`Echo`][Echo] 📣 scheduler. | `RunTime/*`, `Track/*`, [`Common`][Common] 🧑🏻‍🏭                                                                                      |
| **Centralized State Management**  | Maintain a single, thread-safe `ApplicationState` struct managed by `Tauri` for consistency across the application lifecycle.                                     | `ApplicationState/*`                                                                                                               |
| **gRPC-Powered IPC**              | Use `tonic`-based gRPC for communication with the [`Cocoon`][Cocoon] 🦋 sidecar and the renderer, with a shared loopback, token-authenticated router.             | `Vine/*`, `RPC/*`, `Transport/*`                                                                                                   |
| **Tauri Integration**             | Use `Tauri` for windowing, system integration, menus, tray, deep links and secure renderer communication.                                                         | `Binary/*`, Tauri plugins                                                                                                          |
| **Sidecar Orchestration**         | Launch, manage, monitor and connect the [`Cocoon`][Cocoon] 🦋 Node.js extension host and the optional [`Air`][Air] 🪁 daemon.                                     | `ProcessManagement/*`, `Binary/Service/*`                                                                                          |
| **Derived Surface Layering**      | Resolve surfaces through manual tiles, the RPC family, the authored override table and the Maintain-generated surface table, with a Passthrough relay fallback.   | `Configuration/Source/Path.rs`, `Configuration/Source/Tile.rs`, `Configuration/Source/TileSet.rs`, `Configuration/Source/Relay.rs` |
| **Product-Plane Boundary**        | Keep research keys, driver crates and local classification ledgers out of the product build; scan generated row counts and silent nulls.                          | `Boundary/*`                                                                                                                       |

---

## ApplicationRunTime and Dispatch ⚙️

`Configuration/Source/RunTime/ApplicationRunTime` is the bridge between
declarative effects defined in [`Common`][Common] 🧑🏻‍🏭 and the concrete providers
in `MountainEnvironment`:

```rust
#[derive(Clone)]
pub struct Struct {
    pub Scheduler: Arc<Scheduler>,
    pub Environment: Arc<MountainEnvironment>,
}
```

`Configuration/Source/RunTime/ApplicationRunTime/Create.rs` constructs the
runtime from the shared [`Echo`][Echo] 📣 scheduler and environment.
`ApplicationRunTime::Create` is called from
`Configuration/Source/Binary/Main/AppLifecycle/Services.rs`, which manages the
runtime in `Tauri` state so both `Tauri` commands and the gRPC services can
resolve it.

### Effect Execution Flow 🔄

```mermaid
sequenceDiagram
    participant UI as Wind UI or Cocoon
    participant IPC as Tauri IPC or Vine RPC
    participant Track as Track Dispatcher
    participant Runtime as ApplicationRunTime
    participant Env as MountainEnvironment
    participant Native as Native OS

    UI->>IPC: Tauri invoke or gRPC request
    IPC->>Track: Route request to a domain handler
    Track->>Runtime: Run ActionEffect
    Runtime->>Env: Require capability provider
    Env->>Native: Perform native operation
    Native->>Env: Return native result
    Env->>Runtime: Return effect result
    Runtime->>Track: Provide response
    Track->>UI: Tauri event, response or gRPC reply
```

`Configuration/Source/RunTime/Execute` contains the execution strategies:

| Module                                                   | Behaviour                                                                                                                       |
| :------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/RunTime/Execute/Run.rs`            | Applies the effect inline on an [`Echo`][Echo] 📣 worker, otherwise submits it at `Priority::Normal` and awaits a oneshot reply |
| `Configuration/Source/RunTime/Execute/RunWithRetry.rs`   | Retries a failing effect up to a maximum count, doubling the initial delay after each failure                                   |
| `Configuration/Source/RunTime/Execute/RunWithTimeout.rs` | Bounds effect execution with a timeout                                                                                          |

`Configuration/Source/RunTime/Shutdown` owns graceful shutdown.
`ShutdownWithRecovery` runs [`Cocoon`][Cocoon] 🦋 shutdown, terminal disposal,
state save and pending-operation flush in order and collects sub-step failures
into one summary; `Shutdown::Shutdown` emits `sky://lifecycle/willShutdown`
before calling it.

`Track` is the central request dispatcher:

| Module                                         | Responsibility                                                             |
| :--------------------------------------------- | :------------------------------------------------------------------------- |
| `Configuration/Source/Track/Effect`            | Effect creation and routing for frontend, sidecar, UI and webview requests |
| `Configuration/Source/Track/FrontendCommand`   | `DispatchFrontendCommand` Tauri command and frontend routing               |
| `Configuration/Source/Track/SideCarRequest.rs` | Sidecar RPC request dispatch through `EffectClaims`                        |
| `Configuration/Source/Track/UIRequest`         | `ResolveUIRequest` response handling                                       |
| `Configuration/Source/Track/Webview`           | Webview message forwarding                                                 |
| `Configuration/Source/Track/Predicate.rs`      | Predicate grammar for domain `Matches` declarations                        |
| `Configuration/Source/Track/Evaluation.rs`     | Three-valued predicate answers                                             |
| `Configuration/Source/Track/Evaluate.rs`       | One derived predicate against one method name                              |
| `Configuration/Source/Track/Projection.rs`     | Dispatch model derived from the dispatcher source                          |

---

## ApplicationState and Persistence 🗄️

`Configuration/Source/ApplicationState/State/ApplicationState` is the aggregated
state container:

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

### State Groups 🧩

| Module                                                           | Responsibility                                                                 |
| :--------------------------------------------------------------- | :----------------------------------------------------------------------------- |
| `Configuration/Source/ApplicationState/State/WorkspaceState`     | Workspace folders, trust and active document                                   |
| `Configuration/Source/ApplicationState/State/ConfigurationState` | Configuration and storage state                                                |
| `Configuration/Source/ApplicationState/State/ExtensionState`     | Extension registry, provider registration and scanned extensions               |
| `Configuration/Source/ApplicationState/State/FeatureState`       | Diagnostics, documents, terminals, webviews, markers, editor and runtime state |
| `Configuration/Source/ApplicationState/State/UIState`            | User interface request state                                                   |
| `Configuration/Source/ApplicationState/State/TestProviderState`  | Test controller registry and active runs                                       |

`FeatureState` is further split into `Diagnostics`, `Editor`,
`ExtensionMetadata`, `Runtime` and `Surface`. `Surface` owns output channels,
terminals, tree views and webviews; `Runtime` owns lifecycle phase, tasks, debug
state, main-thread feature registries and test runs; `Editor` owns documents,
decorations, keybindings, navigation history and working-copy state.

### Persistence and Recovery 💾

- `Configuration/Source/ApplicationState/Internal/Persistence/MementoStore.rs`
  binds the `"memento"` schema over `Hosted::Persistence::Store`, which owns
  record serialization, legacy migration, corruption backups, atomic writes,
  per-path ordering and debounced coalescing; exposes `Load`, `Load_Result`,
  `Save`, `Queue`, `Flush` and `Flush_All`
- `Configuration/Source/Binary/Main/AppLifecycle/Memento.rs` publishes the
  global memento path and hydrates the global map at boot, while
  `Configuration/Source/Binary/Main/AppLifecycle/MementoWorkSpace.rs` resolves,
  hydrates and reconciles the workspace memento path and snapshot
- `Configuration/Source/Binary/Main/AppLifecycle/MementoFlush.rs` registers the
  persistence flush hook;
  `Configuration/Source/RunTime/Shutdown/PersistMementos.rs` and
  `Configuration/Source/RunTime/Shutdown/SaveApplicationState.rs` flush pending
  writes and save both memento scopes through `MementoStore::Save`
- `Configuration/Source/ApplicationState/State/ConfigurationState` owns the
  in-memory global and workspace memento maps, change notifications and the
  flush-hook registry;
  `Configuration/Source/ApplicationState/State/ConfigurationState/ReactorMemento/MementoReactor.rs`
  solely owns one scope's map under the `ReactorMementos` feature
- `Configuration/Source/ApplicationState/Internal/Recovery/RecoverState`
  validates and cleans state with retry and timeout helpers
- `Configuration/Source/ApplicationState/Internal/ExtensionScanner` loads the
  extension manifest cache and performs the live scan fallback
- `Configuration/Source/ApplicationState/Internal/PathResolution.rs` resolves
  memento storage paths for global and workspace scope, while
  `Configuration/Source/ApplicationState/Internal/Serialization.rs` and
  `Configuration/Source/ApplicationState/Internal/TextProcessing.rs` provide URL
  serialization and line/EOL helpers

`GetWorkSpaceIdentifier` hashes the configuration path or first workspace folder
URI to a 16-hex-digit id and returns `"NO_WORKSPACE"` when neither exists. The
digest uses `DefaultHasher`, so it is an identifier, not a cryptographic value.

---

## [`Vine`][Vine] 🌿 gRPC Communication

[`Vine`][Vine] 🌿 is the gRPC layer. `Configuration/Source/Vine/Server`
implements the server and `Configuration/Source/Vine/Client` implements sidecar
connections and dispatch.

```mermaid
graph LR
    subgraph "Vine gRPC Server"
        SERVER["Vine/Server/Initialize<br/>tonic router"]
        MOUNTAIN["MountainVinegRPCService<br/>MountainService"]
        COCOON["RPC/Cocoon/CocoonService<br/>CocoonService"]
        RENDERER["Vine/Server/RendererService<br/>RendererService"]
        AUTH["Session interceptor<br/>x-vine-auth-token"]
        WEB["gRPCWebLayer<br/>binary gRPC-Web + CORS"]

        SERVER --> MOUNTAIN
        SERVER --> COCOON
        SERVER --> RENDERER
        SERVER --> AUTH
        SERVER --> WEB
    end

    subgraph "Vine Client"
        CONNECT["Vine/Client/Connection<br/>ConnectToSideCar"]
        DISPATCH["Vine/Client/Dispatch<br/>SendRequest, SendNotification"]
    end
```

### Server 📡

`Configuration/Source/Vine/Server/Initialize.rs` validates the
[`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 socket addresses, retrieves
`Arc<ApplicationRunTime>` from `Tauri` state, creates the three service
implementations and mounts them on one authenticated router:

- `MountainService` handles `ProcessCocoonRequest`, `SendCocoonNotification`,
  `CancelOperation` and `OpenChannelFromCocoon`
- `CocoonService` handles `ProcessMountainRequest`, `SendMountainNotification`,
  `CancelOperation` and `OpenChannelFromMountain`
- `RendererService` handles `Call`, `Notify`, `Cancel`, `OpenStream` and `Watch`

The router:

- validates both addresses as non-empty, at most 256 characters, parseable and
  loopback; port `0` is accepted as ephemeral and a port below 1024 logs a
  warning
- never binds the [`Cocoon`][Cocoon] 🦋 address; that address is validated and
  logged only
- keeps the session-token interceptor and the 4 MB message-size cap on every
  service
- accepts HTTP/1.1 with `Server::accept_http1(true)` and installs `gRPCWebLayer`
  for binary gRPC-Web; `application/grpc-web-text` is refused with 415
- uses `Configuration/Source/Vine/Server/gRPCWeb` for CORS headers, trailer
  framing and status encoding

### Security 🔐

- The per-session shared secret comes from
  `Vine::Security::Token::SessionToken`: it reads `VINE_AUTH_TOKEN` when set and
  non-empty, otherwise generates and caches a token for the process lifetime
- Clients send the token in the `x-vine-auth-token` metadata key
- Optional TLS is enabled with `MOUNTAIN_ENABLE_TLS`; certificate, key and CA
  paths come from `Vine::Security::Env`
- Route policy from `Vine::Route::PolicyResolve::Policy_From_Env` refuses
  non-loopback binds on loopback-only routes and requires TLS on remote routes

### Ports 🔌

| Endpoint                   | Default           | Source                                                                                |
| :------------------------- | :---------------- | :------------------------------------------------------------------------------------ |
| MountainService            | `127.0.0.1:50051` | `Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs` passes `127.0.0.1:50051` |
| [`Cocoon`][Cocoon] 🦋 gRPC | `127.0.0.1:50052` | `Configuration/Source/ProcessManagement/CocoonManagement/Contract/CocoongRPCPort.rs`  |
| [`Air`][Air] 🪁 gRPC       | `[::1]:50053`     | `Vine::Policy::Endpoint::AirAddress`                                                  |

`NetworkMountainPort` and `NetworkCocoonPort` override the
[`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 ports at compile time.
`CocoongRPCPort` and `MountaingRPCPort` use those overrides when present and
fall back to the [`Vine`][Vine] 🌿 endpoint defaults.

### Client 🔗

`Configuration/Source/Vine/Client/Connection/ConnectToSideCar.rs` owns the retry
and backoff loop for sidecar connections with a 30-second budget, 200 ms initial
delay and 2-second ceiling.
`Configuration/Source/Vine/Client/Connection/WaitForClientConnection.rs` lets
IPC handlers wait for a named client such as `cocoon-main` or `air-main`.
`Configuration/Source/Vine/Client/Dispatch` sends requests and notifications and
subscribes to notifications.

---

## Process Management and [`Cocoon`][Cocoon] 🦋

`Configuration/Source/ProcessManagement/CocoonManagement` owns the
[`Cocoon`][Cocoon] 🦋 sidecar lifecycle.

### Launch Sequence 🚀

| Step              | Module                                                                                                                | Notes                                                                                                                                     |
| :---------------- | :-------------------------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------- |
| Resolve entry     | `Configuration/Source/ProcessManagement/CocoonManagement/Launch/ResolveBootstrapScript.rs`                            | Probes resources, executable-relative and cwd-relative paths for [`Cocoon`][Cocoon] 🦋's `Target/Bootstrap/Implementation/Cocoon/Main.js` |
| Build init data   | `Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | Writes `CocoonInitData.json` under the application data directory                                                                         |
| Build environment | `Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs`                            | Builds the child environment map                                                                                                          |
| Spawn Node        | `Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs`                      | `tokio::process::Command` with the resolved Node binary and piped IO                                                                      |
| Forward IO        | `Configuration/Source/ProcessManagement/CocoonManagement/Launch/ForwardCocoonLogs.rs`                                 | Classifies and forwards correlated Cocoon stdout/stderr records into the dev log                                                          |
| Connect           | `Configuration/Source/Vine/Client/Connection/ConnectToSideCar.rs`                                                     | Connects as `cocoon-main` to `http://127.0.0.1:50052`                                                                                     |
| Monitor           | `Configuration/Source/ProcessManagement/CocoonManagement/Health/MonitorCocoonHealthTask`                              | Polls health and schedules restarts                                                                                                       |
| Restart           | `Configuration/Source/ProcessManagement/CocoonManagement/Launch/SpawnRestartHandler.rs`                               | Sleeps the backoff delay then respawns                                                                                                    |
| Shutdown          | `Configuration/Source/ProcessManagement/CocoonManagement/Lifecycle`                                                   | Suppresses restart, hard-kills the child and clears extension registries                                                                  |

### [`Cocoon`][Cocoon] 🦋 Runtime Model 🧵

[`Cocoon`][Cocoon] 🦋's default hosting path is a single-process Node.js host of
the vanilla VS Code extension host compiled by [`Rest`][Rest] ⛱️; the Child,
Worker and Stdio hosting variants remain available for opt-in configurations. On
the default path, the sidecar imports `extensionHostProcess.js`, drives the
`RPCProtocol` handshake (`Ready` -> `IExtensionHostInitData` -> `Initialized`)
and serves its own gRPC server on the [`Cocoon`][Cocoon] 🦋 port.
[`Mountain`][Mountain] ⛰️ launches the Node sidecar, writes the init payload to
`CocoonInitData.json` and passes its path in `LAND_INIT_DATA_FILE`. The child
environment map includes:

| Variable                        | Purpose                                                                     |
| :------------------------------ | :-------------------------------------------------------------------------- |
| `VSCODE_PIPE_LOGGING`           | Enables pipe logging for the extension host                                 |
| `VSCODE_VERBOSE_LOGGING`        | Enables verbose extension-host logging                                      |
| `VSCODE_PARENT_PID`             | Parent process id for extension-host shutdown semantics                     |
| `CocoonSessionID`               | Shares [`Mountain`][Mountain] ⛰️'s session identity with the extension host |
| `LAND_EXTHOST_SOCKET`           | Deterministic named pipe or Unix socket path for extension-host IPC         |
| `LAND_EXTHOST_TRANSPORT`        | Pinned to `Pipe`                                                            |
| `MOUNTAIN_GRPC_PORT`            | [`Mountain`][Mountain] ⛰️'s [`Vine`][Vine] 🌿 port                          |
| `COCOON_GRPC_PORT`              | [`Cocoon`][Cocoon] 🦋's own gRPC port                                       |
| `VINE_AUTH_TOKEN`               | Per-session shared secret for [`Vine`][Vine] 🌿 authentication              |
| `COCOON_WS_PORT`                | Optional WebSocket port when `TierWebSocket` is not `Disabled`              |
| `COCOON_WS_SECRET`              | Optional WebSocket shared secret                                            |
| `PATH`, `HOME`                  | Host paths forwarded to the child                                           |
| `Product*`, `Tier*`, `Network*` | Forwarded configuration and tier prefixes                                   |
| `NODE_ENV`, `TAURI_ENV_DEBUG`   | Node and Tauri environment hints                                            |

### Health and Restart ❤️

| Constant                          | Value    | Meaning                                             |
| :-------------------------------- | :------- | :-------------------------------------------------- |
| `HealthCheckIntervalSeconds`      | `5`      | Interval between [`Cocoon`][Cocoon] 🦋 health polls |
| `gRPCConnectBudgetMilliseconds`   | `30_000` | Total Mountain-to-Cocoon gRPC connect budget        |
| `gRPCConnectInitialMilliseconds`  | `200`    | Initial connect retry delay                         |
| `gRPCConnectMaxDelayMilliseconds` | `2_000`  | Maximum connect retry delay                         |
| `HandshakeTimeoutMilliseconds`    | `60_000` | Timeout constant for extension-host initialization  |
| `MaxRestartAttempts`              | `5`      | Crash-loop restart ceiling                          |
| `RestartWindowSeconds`            | `300`    | Quiet window after which the restart budget resets  |

The health monitor records crash exits, applies backoff and asks the restart
handler to respawn the sidecar. Deliberate shutdown and close suppress restart;
a reload request clears the suppression and requests one budget-bypassing
restart. `SweepStaleCocoon` probes the [`Cocoon`][Cocoon] 🦋 port and terminates
a stale listener before a fresh launch.

### Post-Connect Pushes 📤

After the `cocoon-main` connection is established, [`Mountain`][Mountain] ⛰️
sends:

- `ExtHostTelemetry$initializeTelemetryLevel` with the configured telemetry
  level
- language ids through `LanguageFeatureProvider::NotifyLanguageIDs`
- the resolved default terminal profile through
  `TerminalProvider::Profiles::Launch::SendDefaultProfileAtInit`
- existing status-bar entries through
  `StatusBarProvider::EntryManagement::ReplayStatusBarEntries`

Each push is repeated across a short handshake window (500 ms, 1.5 s, 3 s and 6
s) so an early notification dropped before the reverse bridge is installed does
not leave the extension host without state.

### [`Air`][Air] 🪁 Sidecar

`Configuration/Source/Binary/Service/AirStart` spawns [`Air`][Air] 🪁 only when
the `AirIntegration` feature is compiled in and `Spawn` is not `0` or `false`.
`Configuration/Source/Binary/Service/AirStart/LaunchAndConnectAir.rs` resolves
the [`Air`][Air] 🪁 binary, spawns it detached with `VINE_AUTH_TOKEN`,
`AIR_GRPC_ADDRESS`, `AIR_GRPC_BIND_ADDRESS` and `AIR_LOG_DIR`, drains stdout and
stderr, reaps the child and connects as `air-main` to `http://[::1]:50053`.
Failure is non-fatal: the workbench continues without [`Air`][Air] 🪁.

---

## Initialization Data 🧾

`Configuration/Source/ProcessManagement/InitializationData` builds the startup
payloads:

| Builder                               | Module                                                                                                                | Consumer                                    |
| :------------------------------------ | :-------------------------------------------------------------------------------------------------------------------- | :------------------------------------------ |
| `ISandboxConfiguration`               | `Configuration/Source/ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs`                  | [`Sky`][Sky] 🌌 workbench frontend          |
| `IExtensionHostInitData`              | `Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | [`Cocoon`][Cocoon] 🦋 extension host        |
| `IConfigurationInitData`              | `Configuration/Source/ProcessManagement/InitializationData/Configuration/ConstructConfigurationInitializationData.rs` | [`Cocoon`][Cocoon] 🦋 configuration service |
| Session, machine and install identity | `Configuration/Source/ProcessManagement/InitializationData/Identity`                                                  | Both payloads                               |

`ConstructSandboxConfiguration` builds the `ISandboxConfiguration` payload from
the application handle and state: host paths, platform and architecture mapping,
versions, machine and session ids, user environment, storage paths, profiles,
product configuration, `appLanguage` and `appUriScheme`.
`ConstructExtensionHostInitializationData` builds the extension-host payload
with environment URLs, resolved language and URI scheme, enabled extensions,
workspace folders, telemetry ids, version, quality and commit, plus
`landConfiguration`. Both builders reuse one session id and one cached machine
id.

### Critical ISandboxConfiguration Fields ⚠️

Several fields that VS Code's `NativeWorkbenchEnvironmentService` reads without
null guards must be present. Omitting any of them causes a boot crash in the
bundled workbench:

| Field                  | Consumer                                                          | Notes                                                  |
| :--------------------- | :---------------------------------------------------------------- | :----------------------------------------------------- |
| `logsPath`             | `NativeWorkbenchEnvironmentService.logsHome`                      | URI string                                             |
| `dataFolderName`       | Extension path construction - primary crash source when undefined | `URI.joinPath(userHome, dataFolderName, "extensions")` |
| `sharedDataFolderName` | `appSharedDataHome`                                               |                                                        |
| `version`              | Extension compatibility checks                                    |                                                        |
| `perfMarks`            | Required non-optional array                                       | Must be `[]`                                           |
| `colorScheme`          | Window theming                                                    | Must be `{ dark: bool, highContrast: bool }`           |
| `loggers`              | Required non-optional array                                       | Must be `[]`                                           |
| `mainPID`              | Shared-process communication                                      | `std::process::id()` as number                         |
| `os`                   | OS-specific code paths                                            | `{ release, hostname, arch }`                          |
| `profiles`             | `reviveProfile()` called on every URI field                       | See below                                              |

### Profiles Section 👤

`profiles` must contain `home`, `all` (array) and a default `profile` object.
The default profile carries all 13 URI fields, including
`languageModelsResource`, as `{ scheme, authority, path, query, fragment }`
objects, because VS Code calls `.with(...)` on every one without a null check.

To avoid hitting `json!` macro recursion limits, the sub-objects
(`ProfilesSection`, `ProductConfig`, `NLSSection`, `OSSection`) are pre-built as
`serde_json::Value` bindings before the main `json!({...})` call.

### Configuration Init Data ⚙️

`ConstructConfigurationInitializationData` builds the vanilla
`IConfigurationInitData` shape (`defaults`, `policy`, `application`,
`userLocal`, `userRemote`, `workspace`, `folders`, `configurationScopes`) from
[`Mountain`][Mountain] ⛰️'s merged configuration plus the user, workspace and
per-folder `settings.json` files, normalizing dotted keys into the nested tree
`ConfigurationModel` expects. Its user, workspace and per-folder layers are read
through the shared
`ConfigurationProvider::Loading::ReadAndParseConfigurationFile` owner, so they
reuse the `SettingsFileCache` parse cache and its write-invalidated 250 ms TTL
instead of parsing settings files again. `SendCocoonConfigurationChanged` sends
the full configuration plus the vanilla `IConfigurationChange` to `cocoon-main`
as `configuration.changed`.

---

## IPC Handler Architecture 🔌

### Atomization Pattern 🧱

Every IPC command exposed to the Wind/Sky frontend lives in its own dedicated
`.rs` file. Each category router at the root of
`Configuration/Source/IPC/WindServiceHandlers` imports the handler atoms and
dispatches by command string.
`Configuration/Source/IPC/WindServiceHandlers/Entry/RegisterWindIPCHandlers.rs`
registers the routers, and
`Configuration/Source/IPC/WindServiceHandlers/DispatchMatch` handles the invoke
and envelope entry points. Nothing is implemented inline in a router except
trivially short responses that are not reused anywhere.

**File and struct naming** follow PascalCase throughout:

```text
Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Clipboard/ClipboardWriteText.rs -> pub async fn Fn(Arguments)
Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/LocalPTY/LocalPTYCreateProcess.rs -> pub async fn Fn(RunTime, Arguments)
Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key/Dispatch/Fn.rs -> pub fn Fn() -> Result<[u8;32], String>
```

**Domain subdirectories** under `Configuration/Source/IPC/WindServiceHandlers/`:

| Directory                                                           | Responsibility                                                                                                                                                                                                                                     |
| :------------------------------------------------------------------ | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/IPC/WindServiceHandlers/Dispatch/`            | Shared argument, checksum, command and [`Sky`][Sky] 🌌 dispatch helpers                                                                                                                                                                            |
| `Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/`       | Invoke, model, tab, test and tier dispatch matching                                                                                                                                                                                                |
| `Configuration/Source/IPC/WindServiceHandlers/Editor/`              | Configuration, model, output, search, storage, tree view, UI, webview, workbench and workspace handlers                                                                                                                                            |
| `Configuration/Source/IPC/WindServiceHandlers/Entry/`               | `MountainIPCInvoke`, `MountainIPCInvokeCorrelated` and `RegisterWindIPCHandlers`                                                                                                                                                                   |
| `Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/` | [`Cocoon`][Cocoon] 🦋, `Extension`, `ExtensionGalleryManifest`, `ExtensionHost`, `ExtensionLock`, `Extensions`, `ExtensionTipsService`, [`Grove`][Grove] 🌳, `LanguageDetection`, `LanguageFeatures`, `LanguagePacks`, `SharedWebContentExtractor` |
| `Configuration/Source/IPC/WindServiceHandlers/Native/`              | External terminal, file system, keyboard layout, native dialog, native host, terminal and watcher handlers                                                                                                                                         |
| `Configuration/Source/IPC/WindServiceHandlers/Process/`             | `MCP`, `Playwright`, `ProcessTunnel`, `RemoteTunnel`, `UtilityProcessWorker`                                                                                                                                                                       |
| `Configuration/Source/IPC/WindServiceHandlers/Shared/`              | Channels, encryption, logger registry, platform opener, policy, signing, URL handler, URL service and utilities                                                                                                                                    |
| `Configuration/Source/IPC/WindServiceHandlers/SourceControl/`       | Debug, diagnostic and Git handlers                                                                                                                                                                                                                 |
| `Configuration/Source/IPC/WindServiceHandlers/Telemetry/`           | Browser view group, diagnostics, telemetry, test results and V8 inspect profiling                                                                                                                                                                  |
| `Configuration/Source/IPC/WindServiceHandlers/UserData/`            | Download, update, user data profiles, user data sync and sync utilities                                                                                                                                                                            |
| `Configuration/Source/IPC/WindServiceHandlers/Workspace/`           | History, keybinding, label, lifecycle, managed settings, navigation, notification and themes                                                                                                                                                       |

### Request Entry Points 🚪

- `Configuration/Source/IPC/TauriIPCServer` exposes `mountain_ipc_invoke`,
  `mountain_ipc_receive_message` and the status and performance commands
- `Configuration/Source/IPC/ChannelServer` serves the `MountainChannelFrame`
  channel protocol when `RouteIPC` is compiled in (legacy `{ frame: number[] }`
  and compact batch `{ batch: string }` invokes; batch frames run in arrival
  order with every produced reply frame returned in order)
- `Configuration/Source/IPC/AdvancedFeatures` tracks collaboration sessions,
  message cache, performance metrics and lifecycle monitoring
- `Configuration/Source/IPC/Cancellation` provides correlation-id cooperative
  cancellation shared by the invoke and envelope paths
- `Configuration/Source/IPC/WindServiceAdapters` and
  `Configuration/Source/IPC/WindAdvancedSync` bridge [`Wind`][Wind] 🍃 sync and
  advanced feature commands
- `Configuration/Source/IPC/StatusReporter` records IPC status history and
  health snapshots

---

## Encryption Provider 🔐

Three files in `Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/`
back the `encryption:encrypt` and `encryption:decrypt` IPC commands that
[`Cocoon`][Cocoon] 🦋 uses for `context.secrets`.

### Key Derivation 🗝️

`Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key` derives a
machine-stable 256-bit key once per process:

```text
key = SHA-256("Land-Encryption-v1" ++ machine_id)
```

The machine ID is read from the OS-native source:

- **macOS**: `ioreg -rd1 -c IOPlatformExpertDevice` -> `IOPlatformUUID`
- **Linux**: `/etc/machine-id` or `/var/lib/dbus/machine-id`
- **Windows**: Registry `HKLM\SOFTWARE\Microsoft\Cryptography\MachineGuid`

If the machine ID cannot be obtained, `Dispatch::Fn` returns
`"encryption unavailable: machine ID lookup failed"` so callers surface a
meaningful error instead of using a predictable constant. The derived key is
cached for the process lifetime in
`Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key/State/DerivedKey.rs`,
including a failed lookup.

### Encrypt and Decrypt 🔏

AES-256-GCM symmetric encryption:

- `encryption:encrypt` encrypts the plaintext with a fresh random 12-byte nonce
  and answers a base64 blob of `<12-byte nonce><ciphertext+tag>`; empty input
  answers `""`
- `encryption:decrypt` accepts the base64 blob and returns the plaintext
- Additional authenticated data is empty and ciphertext is not deterministic
- [`Cocoon`][Cocoon] 🦋's `context.secrets` calls route through
  [`Mountain`][Mountain] ⛰️ storage backed by these handlers

---

## Extension Scanning and Cache ⚡

### Boot-Time Cache 🚀

`Maintain::Build::Transaction::Mountain` ensures the extension manifest is
present for the bundle. At runtime
`Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache`
reads `extensions.manifest.json` from the binary directory or the bundled
resources directory and hydrates the extension descriptors.

- Bundled caches skip the 24-hour staleness check
- A missing, stale, unreadable, unparseable, wrong-version or empty cache
  returns `Ok(None)` and falls back to the live scan
- Only version 1 of the cache format is accepted
- Installation metadata that the cache blob does not store is hydrated with
  neutral defaults

### Fallback Scan 🔍

`Configuration/Source/ApplicationState/Internal/ExtensionScanner/ScanAndPopulateExtensions`
scans every extension root in parallel and writes the result for subsequent
runs. `Configuration/Source/ExtensionManagement/Scanner` parses `package.json`,
resolves NLS placeholders, stamps locations and identifiers, applies persisted
metadata and collects extension configuration defaults.

### Per-Request Cache 📦

`ExtensionsGetInstalled` is called on every `extensions:getInstalled` IPC
request. Results are cached per `ExtensionTypeFilter` (builtin, user, all) and
per scan generation through
`Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsGetInstalled/Cache/CacheIndex.rs`
and
`Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsGetInstalled/State/InstalledCache.rs`,
so the first call per filter pays the scan cost and subsequent calls reuse the
cached result. The cache exposes size and generation state so a rescan
invalidates older entries.

---

## Telemetry and Diagnostics 📊

Telemetry is OTLP-only and dev-opt-in.

### Configuration ⚙️

The build reads the Land root `.env.Land.Telemetry` keys `Pipe`, `Emit`,
`Capture`, `Trace` and `Record`. The checked-in overlay sets
`Pipe=http://127.0.0.1:4318`, `Emit=false`, `Capture=false`, `Trace=` (empty)
and `Record=0`. Code fallback defaults are `Emit=true`, `Capture=true` and
`Trace=all`; the overlay overrides them to the off state.

`Record` gates [`Mountain`][Mountain] ⛰️'s session dev-log file sink
(`Configuration/Source/IPC/DevLog/Sink/WriteToFile`), not an OTLP payload
mirror. The sink is enabled when `Record` is `1`, `true`, `yes` or `on`, or when
`Record` is unset and both debug assertions and a `Trace` selection hold.

### Instrumentation Macros 🧪

`Diagnostics` declares four macros:

| Macro                                       | Purpose                                                                     |
| :------------------------------------------ | :-------------------------------------------------------------------------- |
| `debug_log!`                                | Tag-filtered dev logging to stderr and the session file sink                |
| `ResearchPreview!`                          | Research-preview instrumentation, gated by `ResearchPreview` or `DebugREPL` |
| `otel_span!(Name, StartNano[, Attributes])` | Emits one completed span with Unix-epoch nanosecond start and end           |
| `otel_event!(Name[, Attributes])`           | Emits a zero-duration span for a point-in-time event                        |

Span names follow the conventions `lifecycle:*`, `extensions:*`, dotted IPC
names (`webview.postMessage`) and `mountain:<subsystem>:<verb>` parity probes.
`Configuration/Source/Diagnostics/NowNano.rs` and
`Configuration/Source/IPC/DevLog/NowNano.rs` produce Unix-epoch nanosecond
timestamps. Event spans have zero duration because the OTLP emission path
carries only start and end nanoseconds.

### Emission and Gating 🚦

- `Configuration/Source/Diagnostics/Emit/EmitSpan.rs` and
  `Configuration/Source/Diagnostics/Emit/EmitEvent.rs` emit through
  `Console::Telemetry`;
  `Configuration/Source/Diagnostics/Emit/EmissionAllowed.rs` applies the
  `Capture` and `OTLP` constants plus `debug_assertions`
- `Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs` is the gated span path; it
  refuses release builds and disabled capture or OTLP
- `Configuration/Source/RPC/Service/Telemetry/TelemetryService` captures
  `Common::Telemetry::Allowed::OTLP` at construction and records events, metrics
  and spans through the `telemetry` dev-log tag
- `Configuration/Source/Diagnostics/Gate/TelemetryEnabled.rs` requires the
  `Telemetry` feature, debug assertions and a `Trace` value that selects the
  span tag; an unset `Trace` emits telemetry spans
- `Configuration/Source/IPC/DevLog/IsEnabled` parses `Trace` into lowercase
  tags: `all` enables everything, `short` enables everything outside the muted
  tag list, and an unset or empty `Trace` disables every dev-log tag
- `Configuration/Source/Binary/Build/Support/Telemetry/HydrateRuntimeEnvironment.rs`
  copies non-empty `Pipe`, `Emit` and `Capture` values into the process
  environment in debug builds when the variable is unset
- Release builds compile telemetry out: the `Telemetry` feature is off by
  default and every emission path requires `debug_assertions`

---

## Security and Boundaries 🛡️

### [`Vine`][Vine] 🌿 Security

The [`Vine`][Vine] 🌿 gRPC contract is loopback-only, token-authenticated and
optionally TLS-wrapped. Address validation rejects non-loopback or unparseable
addresses before binding. The session token is generated once per session or
read from `VINE_AUTH_TOKEN`, is never logged and is attached by the interceptor
in the `x-vine-auth-token` metadata key.
`Vine::Security::Loopback::AssertLoopback` enforces loopback for default
endpoints, and route policy refuses non-loopback binds on loopback-only routes.

### Product-Plane Boundary 🧱

`Boundary` is the product-plane gate. It scans `Configuration/Source`,
`Configuration/Override/Surface`, `Configuration/Generated/Surface`,
`Configuration/Generated/Rest` and `Configuration/Build.rs` for:

- forbidden research artifacts (`Keys.json`, `Keys.rs`, `Research`,
  `Policy.json`, `Schema.json`, `Dictionary.json`, `Protocol.json`,
  `Shortcuts.json`)
- forbidden research and driver dependencies ([`Water`][Water] 💧, `Schema`,
  `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`, `Coverage`, `Parity`,
  `Reverse`, `Flow`, `Addon`, `Script`, `Compile`, `Keys`, `Research`, `Driver`)
- local classification ledgers and cross-plane `pub use` facades
- Maintain Codegen Surface generated rows non-empty and 0 legacy candidate rows,
  and silent nulls

`Configuration/Source/Boundary/Check.rs` exposes the hard gate through its `Fn`,
and `Configuration/Source/Boundary/Report.rs` produces the deterministic summary
through its `Fn`.

### Extension Install Security 📦

`Configuration/Source/ExtensionManagement/VSIXInstaller/Verify/Verify_SHA256.rs`
compares a VSIX file's SHA-256 with an expected hex value when the gallery
metadata or install request carries one. `Verify_Signature` is the explicit
refusal a request that requires CMS/PKCS#7 signature verification receives: it
returns `InstallError::SignatureUnsupported` because no CMS/PKCS#7 verifier
exists in the crate's dependencies.

### Shim Layer 🛡️

`Configuration/Source/Shim/Gate` reads the compile-time `TierShim` value and
reports no shim active when it is `None`. `Configuration/Source/Shim/SwallowMap`
holds the ordered rule table deciding whether an IPC method is swallowed, passed
through or redirected, and `Configuration/Source/Shim/NativeBus` provides direct
Rust handlers for redirected methods.

---

## Development Guidelines 🛠️

### Adding a Provider 🧩

1. Define or extend the trait in [`Common`][Common] 🧑🏻‍🏭
2. Add the provider under `Environment/<Group>/<Domain>Provider`
3. Implement the trait in
   `Configuration/Source/Environment/Core/MountainEnvironment/ProviderImpl` and
   register it through
   `Configuration/Source/Environment/Core/ProviderTraitImplMacro.rs`
4. Add the provider module to the group router in `Environment/<Group>.rs`
5. Use the provider through `Common::Environment::Requires<T>` from
   `ApplicationRunTime` or a handler

### Adding an IPC Handler 🔌

1. Create one `.rs` file per command under the matching
   `IPC/WindServiceHandlers/<Category>/<Domain>` directory
2. Add the module to the domain router and the command string to the category
   router
3. Add the Tauri command to the `generate_handler!` list in
   `Configuration/Source/Binary/Main/Entry/Window/Build.rs` when it is invoked
   directly
4. Route the handler through `Configuration/Source/Track` and
   `ApplicationRunTime` when it needs an effect or provider
5. Add tests under the domain's `Test.rs` or `Test/` directory

### Adding a Surface 🗺️

1. Add the hand-authored file under `Configuration/Source/<Surface>.rs` or
   `Configuration/Source/<Surface>/...` for a manual tile
2. Or add the authored override row to the typed policy
   `Element/Maintain/CodegenSurface/Source/Surface/Policy.rs`;
   `Maintain Codegen Surface` emits it into
   `Configuration/Override/Surface/Surfaces.rs`
3. Let `Maintain Codegen Surface` emit the generated row into the fixed
   `Configuration/Generated/Surface/Surfaces.rs` table; never edit generated
   files by hand
4. Register the surface in the manual tile registry when it is a manual tile
5. Verify the lookup order: manual -> `RPC::Family` -> override -> generated ->
   `Relay` Passthrough fallback

### Build and Check 🏗️

[`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI.
`Maintain Build` accepts `--Profile <name>` and `--Variant <name>`, and its
[`Mountain`][Mountain] ⛰️ transaction runs the ordered pipeline that emits the
derived tables and hands the configuration to `tauri_build::build()`.
`Configuration/Build.rs` is the thin Tauri hook.
`Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template` is
[`Mountain`][Mountain] ⛰️'s shell helper and stays in the source tree.

### Naming and Layout 📝

Follow the rules in [Naming Conventions][NamingConventions]: PascalCase for Rust
types, modules, functions, fields and locals; `Struct` for the primary type of a
one-item module; camelCase wire fields through
`serde(rename_all = "camelCase")`; one module per item in a hierarchy with
nameless leaves; and the provider, DTO and handler naming patterns described
there.

---

## Related Documentation 📚

- [README][README] - [`Mountain`][Mountain] ⛰️ documentation index and source
  map
- [Architecture][Architecture] - System architecture and lifecycle
- [Naming Conventions][NamingConventions] - Naming rules and source layout
- [Common][CommonArchitecture] 🧑🏻‍🏭 - Abstract trait definitions
- [Vine][VineArchitecture] 🌿 - `gRPC` protocol definitions
- [Cocoon][CocoonArchitecture] 🦋 - Node.js extension host
- [Air][AirArchitecture] 🪁 - Background daemon
- [Echo][EchoArchitecture] 📣 - Work-stealing scheduler

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mountain) |
[Report an Issue](https://github.com/CodeEditorLand/Mountain/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[AirArchitecture]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[Architecture]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[NamingConventions]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/NamingConventions.md
[README]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[CommonArchitecture]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[VineArchitecture]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[CocoonArchitecture]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/Architecture.md
[EchoArchitecture]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md

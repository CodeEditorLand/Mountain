# [`Mountain`][Mountain] ⛰️ - Native Tauri Backend

[`Mountain`][Mountain] ⛰️ is the primary `Tauri` v2 application and native
`Rust` backend of [Land](https://Editor.Land) 🏞️. It implements the abstract
service traits from [`Common`][Common] 🧑🏻‍🏭, hosts the [`Vine`][Vine] 🌿 gRPC
server, manages application state, dispatches `Tauri` commands and orchestrates
the [`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁 sidecars.

This directory is the [`Mountain`][Mountain] ⛰️ documentation index:

- [Architecture.md][Architecture] - system architecture, lifecycle, module map,
  state, providers, gRPC, sidecars, IPC, telemetry and boundaries
- [DeepDive.md][DeepDive] - module-level details for the runtime, state,
  [`Vine`][Vine] 🌿, process management, initialization data, IPC handlers,
  encryption, extension scanning and telemetry
- [NamingConventions.md][NamingConventions] - PascalCase rules, provider and DTO
  naming, module and file layout, exceptions and checks

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Current Shape](#current-shape)
3. [Source Map](#source-map)
4. [Boundaries](#boundaries)
5. [Documentation Index](#documentation-index)
6. [Related Documentation](#related-documentation)

---

## Overview 📋

[`Mountain`][Mountain] ⛰️ is the native process that owns OS-level capabilities
(file system, terminal PTY, clipboard, dialogs) and coordinates the extension
host and background daemon:

- It is the primary `Tauri` application and native `Rust` backend for
  [`Land`][Land] 🏞️
- It implements every provider trait defined in [`Common`][Common] 🧑🏻‍🏭
- It hosts the [`Vine`][Vine] 🌿 gRPC server for [`Cocoon`][Cocoon] 🦋,
  [`Air`][Air] 🪁 and renderer communication
- It manages `ApplicationState` and persists mementos
- It dispatches `Tauri` commands and pushes `sky://` events to
  [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌
- It launches and supervises the [`Cocoon`][Cocoon] 🦋 Node.js extension host
  and the optional [`Air`][Air] 🪁 daemon

The crate root lives at `Configuration/Source/Library.rs` and the binary target
at `Configuration/Source/Main.rs`. The source tree lives under
`Configuration/Source/`; build-derived tables live under
`Configuration/Generated/`, the Maintain-generated surface tables under
`Configuration/Generated/Surface/`, and the authored override table under
`Configuration/Override/Surface/`.

---

## Current Shape 🧭

- **Single native process.** One `Tauri` v2 binary hosts the window, the native
  providers, the state container, the IPC dispatcher and the [`Vine`][Vine] 🌿
  gRPC server.
- **Provider implementation.**
  `Configuration/Source/Environment/Core/MountainEnvironment` implements the
  [`Common`][Common] 🧑🏻‍🏭 traits through six provider groups under
  `Configuration/Source/Environment/`: `Core`, `Workspace`, `Language`,
  `Runtime`, `Interface` and `Transport`.
- **Effect execution.** `Configuration/Source/RunTime/ApplicationRunTime` runs
  `ActionEffect` pipelines on the shared [`Echo`][Echo] 📣 scheduler; `Track`
  routes requests from the frontend, sidecars, UI and webviews into effects.
- **State.** `Configuration/Source/ApplicationState/State/ApplicationState`
  aggregates workspace, configuration, extension, feature, UI and test-provider
  state; `DTO`, `Internal` and `State` tiers separate wire shapes, persistence
  and live state.
- **Tauri IPC.** `Configuration/Source/Binary/Main/Entry/Window/Build.rs`
  registers the invoke handler. `Configuration/Source/IPC/TauriIPCServer`
  exposes the envelope and status commands,
  `Configuration/Source/IPC/WindServiceHandlers` atomizes one handler per `.rs`
  file under category routers, and `Configuration/Source/IPC/SkyEmit` emits
  `sky://` channels.
- **[`Vine`][Vine] 🌿 gRPC.** `Configuration/Source/Vine/Server/Initialize.rs`
  mounts `MountainService`, `CocoonService` and `RendererService` on one
  authenticated router at `127.0.0.1:50051`. The router is loopback-only,
  authenticated by the per-session `VINE_AUTH_TOKEN` in the `x-vine-auth-token`
  metadata key, optionally TLS-wrapped through `MOUNTAIN_ENABLE_TLS`, and
  accepts binary gRPC-Web over HTTP/1.1 through `gRPCWebLayer`.
- **[`Cocoon`][Cocoon] 🦋.**
  `Configuration/Source/ProcessManagement/CocoonManagement` resolves
  `Target/Bootstrap/Implementation/Cocoon/Main.js` in the [`Cocoon`][Cocoon] 🦋
  element, writes `CocoonInitData.json` under the application data directory,
  passes its path as `LAND_INIT_DATA_FILE` and spawns the Node sidecar with a
  built environment map. [`Cocoon`][Cocoon] 🦋's default hosting path is
  single-process, hosting the vanilla VS Code extension host compiled by
  [`Rest`][Rest] ⛱️; the Child, Worker and Stdio hosting variants remain
  available for opt-in configurations. On the default path it self-handshakes
  over `RPCProtocol` (`Ready` -> `IExtensionHostInitData` -> `Initialized`).
  [`Mountain`][Mountain] ⛰️ connects as `cocoon-main` to `127.0.0.1:50052` with
  a 30-second connect budget, then pushes the telemetry level, language ids,
  default terminal profile and status-bar entries across the handshake window. A
  health monitor polls every 5 seconds and restarts on crash within a budget of
  5 attempts per 300 seconds.
- **[`Air`][Air] 🪁.** `Configuration/Source/Binary/Service/AirStart` spawns
  [`Air`][Air] 🪁 behind the `AirIntegration` feature, connects as `air-main` to
  `[::1]:50053`, drains its output and continues without it on any failure.
- **Telemetry.** OTLP-only and dev-opt-in. The Land root `.env.Land.Telemetry`
  carries `Pipe`, `Emit`, `Capture`, `Trace` and `Record`; the checked-in file
  sets `Pipe=http://127.0.0.1:4318`, `Emit=false`, `Capture=false`, `Trace=`
  (empty) and `Record=0`. Code fallback defaults are `Emit=true`, `Capture=true`
  and `Trace=all`. `Record` gates [`Mountain`][Mountain] ⛰️'s session dev-log
  file sink, not an OTLP payload mirror. Build constants live under
  `Configuration/Source/Binary/Build/Support/Telemetry`; emission lives in
  `Diagnostics`, `Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs` and
  `Configuration/Source/RPC/Service/Telemetry`; span timestamps are Unix-epoch
  nanoseconds. Release builds compile telemetry out.
- **Build.** [`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI
  with `Maintain Build --Profile <name>` and `Maintain Build --Variant <name>`.
  `Configuration/Build.rs` is the thin Tauri hook into
  `Maintain::Build::Transaction::Mountain`, which emits the derived tables and
  hands the configuration to `tauri_build::build()`. [`Maintain`][Maintain] 💪🏻's
  `Codegen Surface`/`Protocol`/ `LanguageFeatureSurface` generators emit
  `Configuration/Generated/Surface/` and `Configuration/Override/Surface/`;
  [`Mountain`][Mountain] ⛰️ keeps its shell helper
  `Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template` where
  needed.
- **Surfaces.** Manual tiles live under `Configuration/Source/`; authored
  overrides live under `Configuration/Override/Surface/`; generated rows live
  under `Configuration/Generated/Surface/`. Lookup order is manual ->
  `RPC::Family` -> override -> generated -> `Relay` Passthrough fallback.
- **Product-plane gate.** `Boundary` scans the product source, override and
  generated trees for forbidden research artifacts, driver crates,
  classification ledgers and silent nulls.

---

## Source Map 🗺️

| Path                                            | Role                                                                                                                                                                                                  |
| :---------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`               | Crate root: module index, crate-wide allow list, embeddable `main`                                                                                                                                    |
| `Configuration/Source/Main.rs`                  | Binary target root: one call into the library                                                                                                                                                         |
| `Configuration/Source/Binary/Main/Entry`        | Boot, pre-runtime parse, event loop, setup, state and window build                                                                                                                                    |
| `Configuration/Source/Binary/Main/AppLifecycle` | Setup hook, registrations, services, post-setup, window and close intercept                                                                                                                           |
| `Configuration/Source/Binary/Service`           | `ConfigurationInitialize`, `VineStart`, `CocoonStart`, `AirStart`                                                                                                                                     |
| `Configuration/Source/Binary/Shutdown`          | `Exit`, `RuntimeShutdown`, `SchedulerShutdown`                                                                                                                                                        |
| `Configuration/Source/Binary/Build`             | Tauri builder, plugins, window builder, service registry, certificate manager, telemetry constants                                                                                                    |
| `Configuration/Source/ApplicationState`         | DTOs, state groups, persistence, recovery, extension scanner, path resolution, serialization                                                                                                          |
| `Configuration/Source/Environment`              | Provider groups: `Core`, `Workspace`, `Language`, `Runtime`, `Interface`, `Transport`                                                                                                                 |
| `Configuration/Source/RunTime`                  | `ApplicationRunTime`, effect execution, shutdown                                                                                                                                                      |
| `Configuration/Source/Track`                    | Frontend, sidecar, UI and webview dispatch; effect routing and predicates                                                                                                                             |
| `Configuration/Source/Vine`                     | gRPC server and client, gRPC-Web framing, security and route policy                                                                                                                                   |
| `Configuration/Source/RPC`                      | `CocoonService`, generated dispatch, `Commands`, `Configuration`, `Telemetry`, `Terminals`, [`Vine`][Vine] 🌿, `Windows`, `Workspace`                                                                 |
| `Configuration/Source/Transport`                | `RendererAdapter` over Tauri and gRPC renderer transports                                                                                                                                             |
| `Configuration/Source/ProcessManagement`        | `CocoonManagement`, `InitializationData`, `NodeResolver`, `ServerManagement`, `ExtractDevTag`                                                                                                         |
| `Configuration/Source/IPC`                      | `TauriIPCServer`, `WindServiceHandlers`, `SkyEmit`, `ChannelServer`, `AdvancedFeatures`, `Cancellation`, `ConfigurationBridge`, `StatusReporter`, `WindAdvancedSync`, `WindServiceAdapters`, `DevLog` |
| `Configuration/Source/Command`                  | `Bootstrap`, `Registry`, `Composition`, `Relay`, `Keybinding`, `LanguageFeature`, `SourceControlManagement`, `TreeView`                                                                               |
| `Configuration/Source/ExtensionManagement`      | `Enablement`, `Gallery`, `Scanner`, `VSIXInstaller`                                                                                                                                                   |
| `Configuration/Source/FileSystem`               | Native read-only workspace tree-view provider                                                                                                                                                         |
| `Configuration/Source/Diagnostics`              | `debug_log!`, `ResearchPreview!`, `otel_span!`, `otel_event!`, gates, writers and OTLP emitters                                                                                                       |
| `Configuration/Source/VSCode`                   | Manual VS Code module and symbol surfaces                                                                                                                                                             |
| `Configuration/Source/VSCodeAPI`                | Manual VSCodeAPI tiles implementing generated contracts                                                                                                                                               |
| `Configuration/Source/ExtHostRPC`               | Manual ExtHostRPC tiles                                                                                                                                                                               |
| `Configuration/Source/Shim`                     | `Gate`, `NativeBus`, `SwallowMap`                                                                                                                                                                     |
| `Configuration/Source/Boundary`                 | Product-plane boundary gate                                                                                                                                                                           |
| `Configuration/Source/Route`                    | Route dimensions, presets, resolution and branches                                                                                                                                                    |
| `Configuration/Source/Surface.rs`               | Derived-table store and walker over `Configuration/Generated/Rest/`                                                                                                                                   |
| `Configuration/Source/Tile.rs`                  | Manual tile registry and evidence checks                                                                                                                                                              |
| `Configuration/Source/TileSet.rs`               | Surface layer rows and precedence lookup                                                                                                                                                              |
| `Configuration/Source/FactTable.rs`             | Generic row sets over generated [`Rest`][Rest] ⛱️ tables                                                                                                                                              |
| `Configuration/Source/Path.rs`                  | Surface path roots and manual source/tile-id mapping                                                                                                                                                  |
| `Configuration/Source/Relay.rs`                 | Generic `Passthrough` relay tile                                                                                                                                                                      |
| `Configuration/Source/Wiring.rs`                | Mountain-local `$executeCommand` wiring graph declaration                                                                                                                                             |
| `Configuration/Source/AtlasNodes.rs`            | Atlas manifest for the wiring graph                                                                                                                                                                   |
| `Configuration/Source/Editor.rs`                | Projected editor primitives                                                                                                                                                                           |
| `Configuration/Source/Assembly.rs`              | Element assembly wiring                                                                                                                                                                               |
| `Configuration/Source/LandFixTier.rs`           | Tier boot banner                                                                                                                                                                                      |
| `Configuration/Source/CLI.rs`                   | CLI query surface                                                                                                                                                                                     |
| `Configuration/Generated/Surface`               | Maintain-generated surface tables; never edited by hand                                                                                                                                               |
| `Configuration/Generated/Rest`                  | Build-derived tables                                                                                                                                                                                  |
| `Configuration/Generated/Transport`             | Generated transport manifest rows                                                                                                                                                                     |
| `Configuration/Override/Surface`                | Authored overlay that wins over generated rows                                                                                                                                                        |
| `Configuration/Build.rs`                        | Thin Tauri build hook into `Maintain::Build::Transaction::Mountain`                                                                                                                                   |
| `Proto/Vine.proto`                              | `MountainService`, `CocoonService` and `RendererService` contract                                                                                                                                     |
| `Test`                                          | Assembly, boundary, provider, route, surface, tile and wiring tests                                                                                                                                   |
| `Documentation/GitHub`                          | Architecture, DeepDive, NamingConventions and this index                                                                                                                                              |

---

## Boundaries 🛡️

- **Element ownership.** [`Mountain`][Mountain] ⛰️ is one of the 17 Elements of
  [`Land`][Land] 🏞️: [`Air`][Air] 🪁, [`Cache`][Cache] 📦,
  [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣,
  [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻,
  [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️,
  [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
  [`Water`][Water] 💧, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩. There is no
  `Output` Element. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree;
  [`Cocoon`][Cocoon] 🦋 hosts its extension host; [`Grove`][Grove] 🌳 is the
  separate Rust/WASM extension host; [`Air`][Air] 🪁 is the optional background
  daemon.
- **Product plane.** [`Mountain`][Mountain] ⛰️ is a product-plane owner. It
  consumes Maintain Codegen Surface/Protocol generated tables and typed
  `Store::Derived` rows, and never reads research keys, driver crates or
  `Research` artifacts. `Boundary` audits this boundary.
- **[`Vine`][Vine] 🌿 transport.** The gRPC contract is loopback-only,
  token-authenticated and optionally TLS-wrapped. [`Mountain`][Mountain] ⛰️
  binds the [`Mountain`][Mountain] ⛰️ port, [`Cocoon`][Cocoon] 🦋 binds its own
  port, and [`Air`][Air] 🪁 binds its own address; each side connects to the
  other as a client.
- **Generated trees.** `Configuration/Generated/Surface/` and
  `Configuration/Override/Surface/` are emitted by [`Maintain`][Maintain] 💪🏻's
  `Codegen Surface`/`Protocol`/ `LanguageFeatureSurface` generators (the
  override table from the typed surface policy); manual surfaces are owned by
  `Configuration/Source/`. No hand edit belongs in a generated tree.
- **Telemetry.** OTLP-only and dev-opt-in; release builds compile telemetry out.
- **Documentation.** This directory documents the [`Mountain`][Mountain] ⛰️
  implementation. `Documentation/Rust` is generated API output and is not edited
  by hand.

---

## Documentation Index 📚

| Document                                  | Contents                                                                                                                                                                                                                      |
| :---------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Architecture.md][Architecture]           | Overview, lifecycle, module map, state, providers, Tauri commands, [`Vine`][Vine] 🌿, sidecars, IPC, telemetry, extension management and shim compatibility                                                                   |
| [DeepDive.md][DeepDive]                   | Runtime and dispatch, state persistence, [`Vine`][Vine] 🌿 details, [`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁, initialization data, IPC handlers, encryption, extension cache, telemetry, security and development guidelines |
| [NamingConventions.md][NamingConventions] | PascalCase patterns, leaf item names, provider and DTO naming, handler naming, module layout, exceptions and checks                                                                                                           |

---

## Related Documentation 🔗

- [Mountain README](https://github.com/CodeEditorLand/Mountain) - project
  overview and build entry
- [Common][CommonArchitecture] 🧑🏻‍🏭 - abstract traits and `ActionEffect` system
- [Echo][EchoArchitecture] 📣 - work-stealing scheduler
- [Vine][VineArchitecture] 🌿 - gRPC protocol and security policy
- [Cocoon][CocoonArchitecture] 🦋 - Node.js extension host
- [Air][AirArchitecture] 🪁 - background daemon
- [`Rest`][Rest] ⛱️ - compiled VS Code tree
- [BuildPipeline][BuildPipeline] - build pipeline
- [InterComponentProtocol][InterComponentProtocol] - protocol specification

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

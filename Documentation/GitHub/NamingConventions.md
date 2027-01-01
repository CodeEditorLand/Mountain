# Naming Conventions 📝

This document defines the naming conventions used throughout the
[`Mountain`][Mountain] ⛰️ codebase and the broader [`Land`][Land] 🏞️ ecosystem.
The conventions keep the `Rust` backend consistent with its `TypeScript`,
`Node.js` and `Protocol Buffer` counterparts and make cross-language boundaries
predictable.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Rationale](#rationale)
3. [Complete Naming Patterns](#complete-naming-patterns)
4. [Provider and DTO Naming](#provider-and-dto-naming)
5. [Module and File Layout](#module-and-file-layout)
6. [Allowed Exceptions](#allowed-exceptions)
7. [Enforcement and Checks](#enforcement-and-checks)
8. [Quick Reference Card](#quick-reference-card)
9. [Further Reading](#further-reading)

---

## Overview 📋

[`Mountain`][Mountain] ⛰️ uses **PascalCase** as the primary naming convention
for `Rust` identifiers and files. The crate-wide allow list at the top of
`Configuration/Source/Library.rs` permits this style:

```rust
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    // ...
)]
```

The allow list is declared once at the crate root so every module compiles with
the convention without repeating a per-file attribute. Individual modules add a
local allow only when they need a narrower exception, such as
`Configuration/Source/Binary/Shutdown/Exit.rs`.

The convention covers:

- **Cross-language DTO alignment**: `Rust` DTOs map to `TypeScript` interfaces
  and `Protocol Buffer` messages
- **gRPC and Protocol Buffer compatibility**: service and message names use
  PascalCase and this project's `.proto` fields also use PascalCase
- **Ecosystem consistency**: [`Common`][Common] 🧑🏻‍🏭, [`Cocoon`][Cocoon] 🦋,
  [`Wind`][Wind] 🍃, [`Vine`][Vine] 🌿 and [`Mountain`][Mountain] ⛰️ share the
  same type names
- **TypeScript interoperability**: generated and hand-written interfaces use the
  same identifiers on both sides of the wire

Wire JSON fields are the one deliberate exception: DTO structs use
`#[serde(rename_all = "camelCase")]` so the JSON consumed by
[`Cocoon`][Cocoon] 🦋 and the workbench uses camelCase field names while the
`Rust` fields remain PascalCase.

---

## Rationale 🧭

### 1. Ecosystem Consistency 🌍

The Land ecosystem consists of multiple language-specific components that
interoperate:

| Component                   | Language           | Naming Convention                  |
| --------------------------- | ------------------ | ---------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Rust               | **PascalCase** (this convention)   |
| [**Cocoon**][Cocoon] 🦋     | Node.js/TypeScript | **PascalCase**                     |
| [**Wind**][Wind] 🍃         | TypeScript/React   | **PascalCase**                     |
| [**Common**][Common] 🧑🏻‍🏭     | Rust (shared)      | **PascalCase**                     |
| **[`Vine`][Vine] 🌿 gRPC**    | Protocol Buffers   | **PascalCase** services and fields |

Using PascalCase across the components eliminates cognitive overhead during
cross-language development and keeps gRPC contracts type-safe.

### 2. DTO Alignment 📐

Data Transfer Objects in `Rust` map directly to:

- **Protocol Buffer Messages** (gRPC service contracts)
- **TypeScript Interfaces** ([`Wind`][Wind] 🍃 UI and workbench payloads)
- **JSON** (serialization and deserialization with camelCase wire fields)

Example of DTO alignment:

```rust
// Rust DTO in Configuration/Source/ApplicationState/DTO/Workspace
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
    pub URI: url::Url,
    pub Name: String,
    pub Index: usize,
}
```

```protobuf
// Protocol Buffer message
message WorkSpaceFolderStateDTO {
    string URI = 1;
    string Name = 2;
    uint32 Index = 3;
}
```

```typescript
// TypeScript interface
interface WorkSpaceFolderStateDTO {
	URI: string;
	Name: string;
	Index: number;
}
```

### 3. gRPC Compatibility 🌿

`Proto/Vine.proto` declares service names, message names and fields in
PascalCase, matching the `Rust` and `TypeScript` types on either side of the
wire. The generic `MountainService`, `CocoonService` and `RendererService`
contracts use `GenericRequest`, `GenericResponse`, `GenericNotification` and
`Envelope` messages with the same field spellings in every language.

### 4. Implementation Benefits ✅

- **Direct mapping**: DTO field names align with generated types and wire
  contracts
- **Type safety**: shared spellings prevent mismatches between `Rust` and
  `TypeScript`
- **Developer experience**: one naming vocabulary across the stack
- **Readable paths**: module paths mirror the domain hierarchy and type names

---

## Complete Naming Patterns 📏

| Element Type            | Convention                  | Example                        | Notes                                                  |
| ----------------------- | --------------------------- | ------------------------------ | ------------------------------------------------------ |
| **Structs**             | PascalCase                  | `WorkSpaceFolderStateDTO`      | Leaf modules often name the type `Struct`              |
| **Enums**               | PascalCase                  | `CommandHandler`               | Enum variants use PascalCase                           |
| **Traits**              | PascalCase                  | `ConfigurationProvider`        | Trait names match their [`Common`][Common] 🧑🏻‍🏭 contract |
| **Functions**           | PascalCase                  | `GetConfigurationValue`        | Leaf modules expose `Fn`                               |
| **Methods**             | PascalCase                  | `CreateWorkSpace`              | Instance and associated methods                        |
| **Modules**             | PascalCase                  | `ApplicationState`             | File and module names use PascalCase                   |
| **Constants**           | PascalCase module + `Const` | `MaxRestartAttempts::Const`    | One constant per leaf module                           |
| **Static Items**        | PascalCase                  | `CocoonState::Const`           | Static cells use `Const`                               |
| **Type Aliases**        | PascalCase                  | `CocoonClient`                 | Aliases and generic types                              |
| **Generics**            | PascalCase                  | `TCapabilityProvider`          | Type parameters use a `T` prefix                       |
| **Lifetimes**           | lowercase with `'` prefix   | `'a`, `'result`                | Standard Rust lifetime convention                      |
| **Local Variables**     | PascalCase                  | `WorkSpaceIdentifier`          | Locals inside functions                                |
| **Function Parameters** | PascalCase                  | `ApplicationHandle: AppHandle` | Parameters use the same style                          |
| **Fields**              | PascalCase                  | `ActiveDocuments`              | Struct fields, including DTOs                          |
| **File Names**          | PascalCase                  | `ApplicationState.rs`          | Rust source files                                      |
| **Wire JSON Fields**    | camelCase                   | `languageIdentifier`           | Via `serde(rename_all = "camelCase")`                  |

### Leaf Item Names 🍃

The codebase decomposes modules into one item per file. A leaf file usually
names its primary item by its role rather than repeating the file name:

```rust
// Configuration/Source/RunTime/ApplicationRunTime/Create.rs
impl Struct {
    pub fn Create(
        Scheduler: Arc<Scheduler>,
        Environment: Arc<MountainEnvironment>,
    ) -> Self {
        Self { Environment, Scheduler }
    }
}
```

```rust
// Configuration/Source/ApplicationState/DTO/Document/DocumentStateDTO.rs
pub struct Struct {
    pub URI: Url,
    pub LanguageIdentifier: String,
    pub Version: i64,
    // ...
}
```

The module path (`ApplicationState::DTO::Document::DocumentStateDTO`) carries
the semantic name, the file holds `Struct`, and the behaviour lives in child
modules such as `Create`, `GetText`, `ApplyChanges` and `ToDTO`. Handler files
follow the same pattern and expose `pub async fn Fn` or a named command type.

### Module Header Comments 📝

Each file opens with a `//! # LibraryMountain::<ModulePath>: <summary>` header
followed by `## Contract`, `## Limits` and, where useful, `## Hierarchy` or
`## Runtime gates` sections. The header states the function contract, the
refusal mechanism and the boundaries of the module.

```rust
//! # LibraryMountain::RunTime::ApplicationRunTime::Create: construct runtime
//!
//! ## Contract
//!
//! - `Create(Scheduler, Environment) -> Struct`: constructs the runtime from
//!   both handles.
//!
//! ## Limits
//!
//! - Infallible: neither handle is validated.
```

---

## Provider and DTO Naming 🧩

### Provider Naming ⚙️

Providers live under the six `Environment` groups and are named after the
capability they implement:

```text
Configuration/Source/Environment/Core/MountainEnvironment        - dependency injection container
Configuration/Source/Environment/Workspace/FileSystemProvider    - FileSystem::Reader/Writer
Configuration/Source/Environment/Workspace/ConfigurationProvider - Configuration::Provider
Configuration/Source/Environment/Workspace/DocumentProvider      - Document::Provider
Configuration/Source/Environment/Runtime/TerminalProvider        - Terminal::Provider
Configuration/Source/Environment/Interface/WindowProvider        - Window::SurfaceWindow
Configuration/Source/Environment/Transport/StorageProvider       - Storage::Provider
```

- Provider files use the `<Domain>Provider.rs` pattern
- Provider trait implementations live under
  `Configuration/Source/Environment/Core/MountainEnvironment/ProviderImpl/<Group>/`
  as `ImplProvider_<Trait>.rs`
- `Configuration/Source/Environment/Core/ProviderTraitImplMacro.rs` generates
  the `Requires<dyn T>` boilerplate through `impl_provider!`
- A provider group router (`Configuration/Source/Environment/Workspace.rs`,
  `Configuration/Source/Environment/Language.rs` and so on) declares its
  provider modules and is the provider registry for that group

### DTO Naming 📦

DTOs live under `Configuration/Source/ApplicationState/DTO/<Group>/` and use the
`*DTO` suffix:

| Group       | Example DTOs                                                                                         |
| ----------- | ---------------------------------------------------------------------------------------------------- |
| `Document`  | `DocumentStateDTO`, `CustomDocumentStateDTO`, `RPCModelContentChangeDTO`, `RPCRangeDTO`              |
| `Extension` | `ExtensionDescriptionStateDTO`, `ProviderRegistrationDTO`                                            |
| `Marker`    | `MarkerDataDTO`, `MarkerSeverity`                                                                    |
| `Surface`   | `OutputChannelStateDTO`, `TerminalStateDTO`, `TreeViewStateDTO`, `WebviewStateDTO`, `WindowStateDTO` |
| `Workspace` | `WorkSpaceFolderStateDTO`, `MergedConfigurationStateDTO`                                             |

- The DTO type is `pub struct Struct` in a module named after the DTO
- DTO fields are PascalCase in `Rust` and camelCase on the wire through
  `#[serde(rename_all = "camelCase")]`
- A DTO's validation and conversion helpers live in child modules beside the
  type, for example `New`, `Create`, `ToDTO` and `Validate`
- `Configuration/Source/ApplicationState/DTO.rs` is the group router; each group
  has its own `<Group>.rs` router

### Handler Naming 🔌

Handlers live under
`Configuration/Source/IPC/WindServiceHandlers/<Category>/<Domain>/` and are
named after the command or operation they serve:

```text
Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Clipboard/ClipboardWriteText.rs
Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/LocalPTY/LocalPTYCreateProcess.rs
Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key/Dispatch/Fn.rs
Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsGetInstalled.rs
```

- Category routers at the root of `Configuration/Source/IPC/WindServiceHandlers`
  (`Editor.rs`, `Native.rs`, `Workspace.rs` and so on) dispatch command strings
  to the domain handlers
- Domain routers use the `<Domain>Router.rs` pattern, for example
  `Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/TerminalRouter.rs`
- Handler atoms expose `pub async fn Fn(Arguments)` or a command type and are
  registered through
  `Configuration/Source/IPC/WindServiceHandlers/Entry/RegisterWindIPCHandlers.rs`

---

## Module and File Layout 🗂️

Source files live under `Configuration/Source/`; the crate root is
`Configuration/Source/Library.rs` and the binary root is
`Configuration/Source/Main.rs`. Module roots are files named after the module,
with a sibling directory holding the children:

```text
Configuration/Source/
├── ApplicationState/
│   ├── ApplicationState.rs          # module root
│   ├── DTO/
│   │   ├── Document/
│   │   │   ├── DocumentStateDTO.rs
│   │   │   └── DocumentStateDTO/    # nameless leaves for the DTO
│   │   └── Workspace/
│   │       └── WorkSpaceFolderStateDTO.rs
│   ├── Internal/
│   │   ├── ExtensionScanner/
│   │   │   ├── LoadFromCache.rs
│   │   │   └── ScanAndPopulateExtensions.rs
│   │   └── Persistence/
│   └── State/
│       ├── ApplicationState.rs
│       ├── FeatureState.rs
│       └── FeatureState/
│           ├── State.rs
│           └── Surface/
├── Environment/
│   ├── Core/
│   │   └── MountainEnvironment/
│   ├── Workspace/
│   │   └── FileSystemProvider.rs
│   └── ...
├── RunTime/
│   ├── ApplicationRunTime.rs
│   └── ApplicationRunTime/
│       └── Create.rs
└── IPC/
    ├── TauriIPCServer.rs
    └── WindServiceHandlers/
        ├── Native.rs
        └── Native/
            └── NativeHost/
```

- Every directory has a matching `<Name>.rs` module root; `mod.rs` is used only
  at `Configuration/Source/IPC/WindServiceHandlers/Shared/Product/mod.rs`
- Leaf modules hold one item and are named after that item's role (`Create`,
  `Get`, `State`, `Fn`, `Struct`)
- Secondary items live as nameless leaves under the same-named directory as the
  primary item
- Generated trees follow their own owners: `Configuration/Generated/Surface/` is
  emitted by [`Maintain`][Maintain] 💪🏻's `Codegen Surface`/`Protocol`/
  `LanguageFeatureSurface` generators, `Configuration/Override/Surface/` is
  emitted by `Maintain Codegen Surface` from its typed policy and wins over the
  generated tables, and `Configuration/Generated/Rest/` holds build-derived
  tables walked by `Configuration/Source/Surface.rs`
- `Configuration/Source/VSCode/`, `Configuration/Source/VSCodeAPI/` and
  `Configuration/Source/ExtHostRPC/` are derived at compile time by
  `Grammar::ModuleTree!` from their files and the Maintain-generated surface
  tables

---

## Allowed Exceptions ⚠️

### 1. External Crate Types 📦

Types from external crates retain their original naming conventions:

```rust
// tokio::spawn, tokio::time::sleep - retain original crate conventions
tokio::spawn(async move { /* ... */ });
tokio::time::sleep(Duration::from_millis(500)).await;

// tauri::AppHandle, tauri::Manager - retain Tauri's conventions
pub struct Struct {
    pub ApplicationHandle: AppHandle<Wry>,
}

// serde_json::Value, serde_json::json - retain serde conventions
let Data: Value = json!({ "Key": "Value" });
```

### 2. Standard Library Types 📚

Standard library types and methods retain Rust conventions:

```rust
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    path::PathBuf,
};

let Map: HashMap<String, Value> = HashMap::new();
let Path = PathBuf::from("/path/to/file");
```

### 3. Lifetime Parameters ⏳

Lifetime parameters use the Rust convention (lowercase with a `'` prefix):

```rust
pub struct BorrowHolder<'a> {
    Data: &'a str,
}

pub fn Compare<'a, 'b>(First: &'a str, Second: &'b str) -> bool {
    First == Second
}
```

### 4. Attributes and Macros 🏷️

Built-in attributes and macros retain Rust conventions:

```rust
#[derive(Debug, Clone, Serialize)]
pub struct Struct { /* ... */ }

#[async_trait]
impl Trait for Struct { /* ... */ }

#[command]
pub async fn MyCommand(Payload: Value) -> Result<Value, String> {
    // Implementation
}
```

### 5. Raw Identifiers and System Constants 🔤

Raw identifiers and system-level constants may use lowercase:

```rust
// Raw identifiers for keywords
pub mod r#async { /* ... */ }

// System-level constants
const PATH_SEPARATOR: char = std::path::MAIN_SEPARATOR;

// Environment variables
std::env::var("PATH")?;
```

### 6. Wire Field Names 📡

DTOs that cross the [`Cocoon`][Cocoon] 🦋 or workbench boundary use camelCase
JSON field names through `#[serde(rename_all = "camelCase")]`; the `Rust` field
identifiers stay PascalCase. Protocol Buffer fields keep PascalCase to match the
`Rust` and `TypeScript` names.

---

## Enforcement and Checks ✅

- **Crate allow list**: `Configuration/Source/Library.rs` declares the
  crate-wide
  `#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, ...)]`
  list so PascalCase compiles everywhere
- **Local allows**: a module adds its own `#![allow(...)]` only for a narrower
  exception, as `Configuration/Source/Binary/Shutdown/Exit.rs` does for its
  generated terminal table
- **Module tree checks**: `Grammar::ModuleTree!` derives the `VSCodeAPI`,
  `ExtHostRPC` and `VSCode` module trees from their files and the
  Maintain-generated surface tables, so a file that does not follow the layout
  is rejected at compile time
- **Path checks**: `Configuration/Source/Tile.rs` validates that every manual
  tile's source file exists and that the surface id round-trips through the path
  scheme
- **Evidence checks**: manual tiles carry `file:line` evidence rows checked by
  `Configuration/Source/Tile/Evidence/Evidence_Errors.rs`
- **Boundary checks**: `Boundary` rejects cross-plane facades and forbidden
  artifacts in the product source
- **Module headers**: each file states its contract and limits in the
  `//! # LibraryMountain::...` header, and the naming rules apply to the
  identifiers and module paths named there

---

## Quick Reference Card 🗺️

```text
Rust in Mountain/Cocoon/Wind
├── Structs:        PascalCase    WorkSpaceFolderStateDTO
├── Enums:          PascalCase    CommandHandler
├── Traits:         PascalCase    ConfigurationProvider
├── Functions:      PascalCase    GetConfigurationValue
├── Methods:        PascalCase    CreateWorkSpace
├── Modules:        PascalCase    ApplicationState
├── Constants:      PascalCase    MaxRestartAttempts::Const
├── TypeAlias:      PascalCase    CocoonClient
├── Generics:       PascalCase    T (single), TCapability (multi)
├── Fields:         PascalCase    ActiveDocuments
├── Variables:      PascalCase    WorkSpaceIdentifier
├── Parameters:     PascalCase    ApplicationHandle
├── File Names:     PascalCase    ApplicationState.rs
├── Module Roots:   PascalCase    ApplicationState.rs + ApplicationState/
├── Leaf Items:     Role name     Struct, Fn, Create, Get
├── Wire JSON:      camelCase     languageIdentifier
└── Attributes:     PascalCase    #[allow(non_snake_case, non_camel_case_types)]
```

---

## Further Reading 📚

- [README][README] - [`Mountain`][Mountain] ⛰️ documentation index and source map
- [Architecture][Architecture] - System architecture and lifecycle
- [Deep Dive][DeepDive] - Module-level implementation details
- [Common Crate Documentation](https://github.com/CodeEditorLand/Common)
- [gRPC Best Practices](https://grpc.io/docs/guides/)
- [Protocol Buffers Style Guide](https://developers.google.com/protocol-buffers/docs/style)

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

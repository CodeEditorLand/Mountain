//! # LibraryMountain::Environment::Workspace::FileSystemProvider: file system provider facade
//!
//! ## Contract
//!
//! - `FileSystem::Reader::ContractReader` and `Writer::ContractWriter` for `MountainEnvironment`:
//!   the impls delegate `ReadFile`, `StatFile`, `ReadDirectory`, `WriteFile`,
//!   `CreateDirectory`, `Delete`, `Rename`, `Copy` and `CreateFile` to
//!   `ReadOperations`/`WriteOperations`, which enforce
//!   `Utility::PathSecurity::Fn` before disk access.
//! - `MUST` route a path whose text carries a non-`file` URI scheme through
//!   `Registry::Lookup::Lookup::Fn` and `Bridge` to the extension host's
//!   `ExtHostFileSystem` proxy instead of local disk; `file:` and bare paths
//!   keep the local `ReadOperations`/`WriteOperations` path (mechanism:
//!   `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - `Common::FileSystem::Provider::Trait` for `MountainEnvironment`:
//!   `RegisterFileSystemProvider` stores scheme → handle/capabilities/options
//!   in `Registry`, `UnregisterFileSystemProvider` removes it, and the resource
//!   operations forward `URL`-addressed non-`file` resources through `Bridge`
//!   (`file:` resources delegate to the local operations).
//! - `MUST` refuse an unregistered non-`file` scheme with
//!   `Error_Common::Enum::InvalidArgument` naming the scheme, and a failed
//!   reverse call with `Error_Common::Enum::IPCError` carrying the bridge
//!   message (mechanism: `RequireRegistration` / `BridgeFailure`).
//! - `MUST` propagate path security and IO errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - A provider-scheme path is not checked by `Utility::PathSecurity::Fn`: the
//!   provider owns its path model, and the local security policy only covers
//!   local disk paths.
//! - Cross-scheme `Rename`/`Copy` (for example `memfs:` → `file:`) is refused
//!   with `InvalidArgument`; the provider bridge only forwards same-scheme
//!   operations.
//! - `CreateDirectory` on a provider scheme with `Recursive == true` walks the
//!   path segments with `fs.mkdir`/`fs.stat`; a provider with non-path
//!   addressing may create more requests than one call.
//! - The provider trait's `RegisterFileSystemProvider` accepts `Options` with
//!   `capabilities` (the ext-host bitmask) or the boolean
//!   `isReadonly`/`isCaseSensitive` flags; it does not validate that the
//!   capabilities match the provider implementation.
//!
//! Cohesive mechanism: the Reader/Writer impls and the provider trait impl
//! share the same scheme detection and bridge helpers; splitting them would
//! duplicate the forwarding rules.

/// File read, stat and directory listing operations.
mod ReadOperations;

/// File write, create, delete, rename and copy operations.
mod WriteOperations;

/// Scheme → extension file-system provider registry.
pub mod Registry;

/// Reverse-bridge forwarding to the extension host `ExtHostFileSystem` proxy.
pub mod Bridge;

pub mod Contract;

pub mod Helpers;

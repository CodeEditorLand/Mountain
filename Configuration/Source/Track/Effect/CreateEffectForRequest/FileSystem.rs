//! # CreateEffectForRequest::FileSystem: the filesystem methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `FileSystem.ReadFile`, `WriteFile`,
//!   `ReadDirectory`, `Stat`, `CreateDirectory`, `Delete`, `Rename`, `Copy`,
//!   the aliases `openDocument`, `readFile` and `stat`, and the MainThread
//!   `ensureActivation` and `onFileSystemChange` methods.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for the eight `FileSystem.*` methods.
//! - `MUST` reject an empty path in `ReadFile`, `WriteFile`, `ReadDirectory`
//!   and `Stat` before requiring the environment.
//! - `ReadFile` MUST return an empty schema list for
//!   `vscode://schemas-associations/`; `WriteFile` MUST accept only a
//!   base64-encoded string and MUST refuse a byte array.
//! - `FileSystem.ReadFile`, `WriteFile`, `ReadDirectory`, `Stat`,
//!   `CreateDirectory`, `Delete`, `Rename` and `Copy` pass the request path to
//!   the `Reader`/`Writer` trait impls unchanged; a path whose text carries a
//!   non-`file` URI scheme is forwarded there to the extension-host provider
//!   through `Environment::FileSystemProvider::Bridge` (mechanism:
//!   `StripFileURI` leaves non-`file` schemes verbatim).
//! - `ensureActivation` reports whether the scheme has a registered provider
//!   (mechanism: `Registry::Lookup`), asks the extension host to fire
//!   `onFileSystem:<scheme>` activation through `$activateByEvent` when the
//!   scheme is non-empty, and still acknowledges so activation requests do not
//!   stall; `onFileSystemChange` emits `sky://vfs/fileChange` with `{handle,
//!   changes}` and fans the same batch to correlated provider-scheme watchers
//!   as `$onFileEvent` through `FileWatcher::EmitProviderFileEvents::Fn` (the
//!   original ext-host session is restored from the provider watch table).
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `readFile`/`stat` accept the Relay-normalised `{path, uri}` object and the
//!   positional path; `openDocument` emits `sky://editor/openDocument` and does
//!   not wait for the renderer.
//! - `WriteFile` writes empty bytes when the content argument is missing or
//!   neither a string nor an array.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Filesystem method predicate.
#[path = "FileSystem/Matches.rs"]
pub mod Matches;

/// Filesystem effect constructors.
#[path = "FileSystem/CreateEffect.rs"]
pub mod CreateEffect;

/// Path validation and conversion helpers.
#[path = "FileSystem/Paths.rs"]
pub mod Paths;

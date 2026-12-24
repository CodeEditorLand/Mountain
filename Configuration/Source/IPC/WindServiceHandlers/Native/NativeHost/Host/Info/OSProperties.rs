//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSProperties: returns host properties
//!
//! ## Contract
//!
//! - `Fn::Fn() -> Result<Value, String>`: returns Electron-shaped `{arch, cpus,
//!   platform, release, type}` with `Darwin`/`Windows_NT`/`Linux` for `type`,
//!   the release from `sw_vers -productVersion` / `cmd /c ver` / `uname -r`,
//!   and each CPU's `model` and `speed`; caches the result for the process
//!   lifetime in `OSPropertiesCache::Const`.
//! - `MUST` return the fallback release (`14.0`, `10.0.0`, `6.1.0`, `0.0.0` off
//!   the three hosts) when the command fails or cannot be parsed (mechanism:
//!   `unwrap_or_else` and `unwrap_or`).
//! - `MUST` answer `Ok` always; a failed `System::new()` yields an empty `cpus`
//!   array (mechanism: `M!(... |> Default)`).
//!
//! ## Limits
//!
//! - The cache is never invalidated; later calls return the first computed
//!   value.
//! - Does not guarantee the platform command is present or its output is
//!   well-formed.
//!
//! Implementation detail: `OSPropertiesCache::Const` is read only by `Fn::Fn`;
//! `ComputeOSProperties::Fn::Fn` is its private helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "OSProperties/OSPropertiesCache.rs"]
pub mod OSPropertiesCache;

#[path = "OSProperties/ComputeOSProperties.rs"]
pub mod ComputeOSProperties;

#[path = "OSProperties/Fn.rs"]
pub mod Fn;

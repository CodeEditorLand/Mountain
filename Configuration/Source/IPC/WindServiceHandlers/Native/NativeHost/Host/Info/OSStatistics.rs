//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics: returns memory and load averages
//!
//! ## Contract
//!
//! - `Fn::Fn() -> Result<Value, String>`: returns Electron-shaped `{freemem,
//!   loadavg, totalmem}` from `sysinfo::System`, cached for
//!   `CacheTTL::Const` (10 s) in `OSStatisticsCache::Const`; `loadavg` is the
//!   Unix triple and `[0, 0, 0]` elsewhere.
//! - `MUST` answer zeroed figures with a well-formed `loadavg` array when
//!   `System::new()` fails (mechanism: early `return json!(...)` in
//!   `ComputeOSStatistics::Fn::Fn`).
//! - `MUST` answer `Ok` always; a poisoned cache mutex is ignored (mechanism:
//!   empty `Err(_)` match arms).
//!
//! ## Limits
//!
//! - Does not refresh a cached snapshot within `CacheTTL::Const`.
//! - A lock failure skips the cache read/write and recomputes uncached.
//!
//! Implementation detail: `OSStatisticsCache::Const`, `CacheTTL::Const` and
//! `ComputeOSStatistics::Fn::Fn` are read only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod OSStatisticsCache;

pub mod CacheTTL;

pub mod ComputeOSStatistics;

pub mod Fn;

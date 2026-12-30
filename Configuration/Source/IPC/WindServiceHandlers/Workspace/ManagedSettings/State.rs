//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State: native managed-settings state and policy reads
//!
//! ## Contract
//!
//! - `Definitions::Fn() -> &'static Mutex<BBTreeMap<String, Kind::Enum>>`:
//!   returns the watched definition table, seeded with `Controls::Fn()`.
//! - `Controls::Fn() -> &'static [(&'static str, Kind::Enum)]`: returns the
//!   transport/control definitions that are always watched.
//! - `Managed::Fn() -> Value`: reads every watched definition from the
//!   OS-native policy store and returns the present values as a JSON object.
//! - `NativeValue::Fn(<Key>, <Kind::Enum>) -> Option<Value>`: reads one
//!   definition from macOS `defaults` (`com.github.copilot`, then
//!   `/Library/Managed Preferences/com.github.copilot.plist`), Windows
//!   `HKLM\SOFTWARE\Policies\GitHubCopilot` via `reg query`, or returns `None`
//!   on other platforms.
//! - `MUST` only read keys in `Definitions::Fn()` when building the bag
//!   (mechanism: `Managed::Fn` iterates the watched snapshot).
//! - Refuses a value whose text does not parse as the declared kind by omitting
//!   it from the bag (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `NativeValue::Fn` shells out to `defaults`/`reg`; a missing tool, failed
//!   command or unparseable output yields `None`.
//! - The table is process-wide and shared; `updatePolicyDefinitions` owns
//!   pruning keys that are no longer watched.
//! - Windows `REG_DWORD` values are returned as numbers regardless of the
//!   declared kind; `REG_SZ` parsing honours `Kind::Enum`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Policy;

pub mod Platform;

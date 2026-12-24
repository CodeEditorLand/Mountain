//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled: return workbench-shaped installed extensions
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(<RunTime>, <Arguments>) -> Result<Value, String>`:
//!   handles wire method
//!   `extensions:getInstalled(type?, profileLocation?, productVersion?)`; the
//!   optional second argument selects the profile-scoped persisted metadata
//!   entry (`<id>@<location>`, falling back to the base `<id>`) and bypasses
//!   the profile-agnostic per-type cache; wraps scanned manifests as
//!   `ILocalExtension[]` (identifier, manifest with publisher/name/version
//!   defaults, normalized location) and filters by type (0 System, 1 User, any
//!   other value all).
//! - `MUST` carry persisted install metadata onto the envelope:
//!   `targetPlatform` (from the DTO/platform folder suffix, `"undefined"` when
//!   universal), `preRelease`, `pinned`, `isApplicationScoped`,
//!   `isMachineScoped`, `isWorkspaceScoped`, `hasPreReleaseVersion`,
//!   `isPreReleaseVersion`, `publisherId`, `uuid`, `installedTimestamp`,
//!   `source` and `validations`, with the persisted metadata store overriding
//!   the scanned DTO fields.
//! - `Generation::BumpScanGeneration::Fn() -> ()`: advances the scan
//!   generation, invalidating every cached response.
//! - `MUST` cache only non-empty responses, keyed by type filter and tagged
//!   with the generation captured before reading extension state.
//! - `MUST` await `ScanReady` (5 s cap) when the registry is empty, subscribing
//!   before `GetExtensions` so a notification cannot be lost.
//! - Refuses a `GetExtensions` failure by returning `"extensions:getInstalled
//!   failed: ..."` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The 5 s wait does not guarantee the background scan finishes; an empty
//!   result after the cap is returned and not cached.
//! - A call carrying a `profileLocation` bypasses the per-type cache and
//!   rebuilds from the scanned state on every call; the profile-agnostic
//!   response stays cached by type, and a profile-scoped request never
//!   overwrites that cache entry.
//! - `size` is the recursive on-disk size of the extension directory at the
//!   time the response is built (symlinks are not followed); a missing or
//!   unreadable location reports `0`. `updated`, `private` and
//!   `forceAutoUpdate` are fixed defaults.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod State;

pub mod Cache;

pub mod Dispatch;

pub mod Generation;

pub mod Size;

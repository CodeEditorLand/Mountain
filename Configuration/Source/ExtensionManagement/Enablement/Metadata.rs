//! # LibraryMountain::ExtensionManagement::Enablement::Metadata: persisted extension metadata
//!
//! ## Contract
//!
//! - `Record::Get::Fn(<ID>) -> Option<Value>`: returns the stored metadata
//!   object for one extension id (case-insensitive), or `None` when the
//!   extension has no persisted metadata.
//! - `Record::All::Fn() -> Map<String, Value>`: returns the whole persisted map
//!   keyed by lowercased extension id in one read.
//! - `Record::Merge::Fn(<ID>, <Fields>) -> Value`: merges every field of
//!   `Fields` into the persisted object for the id (creating the entry when
//!   missing), writes the file atomically and returns the merged object.
//! - `Record::Remove::Fn(<ID>)`: drops the base entry for the id and every
//!   profile-scoped `<id>@<profile location>` entry; a missing id is a no-op.
//! - `Overlay::Apply::Fn(<Description>)`: overlays the persisted metadata
//!   fields (`pinned`, `preRelease`, `isApplicationScoped`, `isMachineScoped`,
//!   `isWorkspaceScoped`, `hasPreReleaseVersion`, `publisherId`, `uuid`,
//!   `installedTimestamp`, `source`, `validations`) onto a scanned
//!   `ExtensionDescriptionStateDTO`.
//! - `Overlay::Apply_With::Fn(<Description>, <Persisted>)`: the same overlay
//!   against a map already loaded with `All::Fn`, for callers scanning many
//!   extensions.
//! - `Record::Merge_Profile::Fn(<ID>, <Fields>, <ProfileLocation>) -> Value`:
//!   merges the fields into the base entry for the id and, when
//!   `ProfileLocation` is `Some`, into a profile-scoped entry keyed
//!   `<lowercased id>@<location>`; both are written atomically. The base entry
//!   stays the scan default.
//! - `Overlay::Apply_With_Profile::Fn(<Description>, <Persisted>,
//!   <ProfileLocation>)`: the overlay selects the profile-scoped entry when one
//!   exists and otherwise falls back to the base entry, so a caller that knows
//!   the profile sees that profile's pinned/preRelease/scope flags.
//! - `Store::Path::Fn() -> PathBuf`: the metadata file is
//!   `<FiddeeRoot>/extensions.metadata.json`.
//! - Refuses a missing, unreadable or malformed metadata file by treating it as
//!   empty (mechanism: `match` on read/parse), and a failed write is logged and
//!   swallowed (mechanism: best-effort `dev_log!`).
//!
//! ## Limits
//!
//! - The store is a JSON object keyed by lowercased extension id; a
//!   profile-scoped entry is an additional `<id>@<profile location>` key beside
//!   the base id key. There is no per-workspace scope, and a scan overlay that
//!   does not pass a profile location sees only the base entry.
//! - Writes are serialised in-process by the shared `Hosted::Persistence`
//!   store's per-path gate (record operations run atomic `Modify`
//!   transactions), but two processes writing the same file can still lose an
//!   update.
//! - Only the listed fields are projected onto the DTO; unknown keys stay in
//!   the JSON file untouched.
//! - `Record::Remove::Fn` is called by the uninstall handler; an install does
//!   not clear a stale entry.

/// Metadata file path, store open and load helpers.
pub mod Store;

/// Read, merge and remove persisted metadata entries.
pub mod Record;

/// Overlay persisted metadata onto scanned descriptions.
pub mod Overlay;

//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::FolderLocations: workspace folder-location notifications
//!
//! ## Contract
//!
//! - `SendWorkspaceFolderLocations::Fn(&MountainEnvironment)`: builds the
//!   `IWorkspaceFolderLocationsDTO[]` payload for every workspace folder and
//!   sends `ExtHostWorkspace$acceptWorkspaceFolderLocations` to `cocoon-main`;
//!   best-effort.
//!
//! ## Limits
//!
//! - Each folder's own URI is its only location; no resolver contributes
//!   additional or renamed locations.
//! - A failed notification send is ignored.

/// Workspace folder-location notification sender.
#[path = "FolderLocations/SendWorkspaceFolderLocations.rs"]
pub mod SendWorkspaceFolderLocations;

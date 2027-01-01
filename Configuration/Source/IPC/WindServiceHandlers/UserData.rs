//! # LibraryMountain::IPC::WindServiceHandlers::UserData: user-data and update channel index
//!
//! ## Contract
//!
//! - `MUST` declare the user-data handlers (`UserDataProfiles`, `UserDataSync`,
//!   `UserDataSyncUtil`) and the update handlers (`Update`, `Download`).
//! - `UserDataSync` owns the Land sync-store backend and answers the stock
//!   workbench shared-process channel surface (store record at
//!   `<FiddeeRoot>/sync/store`, product `configurationSync.store.url:
//!   fiddee://sync-store`); `UserDataSyncUtil` answers the upstream sync util
//!   defaults. Sky's `WorkbenchCapabilityOf(Variant)` reports `SettingsSync:
//!   Stock` per shell variant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `download:download` - fetch a URL to a local path.
pub mod Download;

pub mod Update;

/// User data profiles channel (`userDataProfiles`).
pub mod UserDataProfiles;

/// User data sync family (`userDataSync`, `userDataSyncAccount`,
/// `userDataSyncStoreManagement`, `userDataAutoSync`, `userDataSyncMachines`,
/// `IUserDataSyncResourceProviderService`); explicitly disabled in Land.
pub mod UserDataSync;

/// User data sync util channel (`userDataSyncUtil`); refused while Settings
/// Sync is disabled.
pub mod UserDataSyncUtil;

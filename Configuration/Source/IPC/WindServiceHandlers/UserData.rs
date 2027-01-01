//! # LibraryMountain::IPC::WindServiceHandlers::UserData: user-data and update channel index
//!
//! ## Contract
//!
//! - `MUST` declare the user-data handlers (`UserDataProfiles`, `UserDataSync`,
//!   `UserDataSyncUtil`) and the update handlers (`Update`, `Download`).
//! - `UserDataSync` and `UserDataSyncUtil` own the explicit Settings Sync
//!   disable: `Element/Sky/Public/product.json` sets
//!   `"configurationSync.store": null` so the stock workbench registers no
//!   sync UI, and both handlers refuse sync operations with a clear disabled
//!   error while reporting the upstream no-store bootstrap state. Sky's
//!   `WorkbenchCapabilityOf(Variant)` exposes the same truthful `Disabled`
//!   capability cell per shell variant.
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

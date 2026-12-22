//! # LibraryMountain::IPC::WindServiceHandlers::UI: schema index for UI IPC handlers
//!
//! ## Contract
//!
//! - Schema index: declares the UI-layer handler modules (decorations,
//!   keybindings, lifecycle, notifications, progress, quick input, themes,
//!   working copy and workspaces); holds no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod DecorationsClear;

pub mod DecorationsGet;

pub mod DecorationsGetMany;

pub mod DecorationsSet;

pub mod KeybindingAdd;

pub mod KeybindingEvaluateWhen;

pub mod KeybindingGetAll;

pub mod KeybindingLookup;

pub mod KeybindingRemove;

pub mod KeybindingResolve;

pub mod LifecycleGetPhase;

pub mod LifecycleRequestShutdown;

pub mod LifecycleWhenPhase;

pub mod NotificationEndProgress;

pub mod NotificationShow;

pub mod NotificationShowProgress;

pub mod NotificationUpdateProgress;

pub mod ProgressBegin;

pub mod ProgressEnd;

pub mod ProgressReport;

pub mod QuickInputShowInputBox;

pub mod QuickInputShowQuickPick;

pub mod ThemesGetActive;

pub mod ThemesList;

pub mod ThemesSet;

pub mod WorkingCopyGetAllDirty;

pub mod WorkingCopyGetDirtyCount;

pub mod WorkingCopyIsDirty;

pub mod WorkingCopySetDirty;

pub mod WorkSpacesAddFolder;

pub mod WorkSpacesGetFolders;

pub mod WorkSpacesGetName;

pub mod WorkSpacesRemoveFolder;

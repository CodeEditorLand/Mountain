//! # Mountain::IPC::WindServiceHandlers::UI: UI-layer IPC handlers
//!
//! ## What this is
//!
//! UI-layer IPC handlers, one `pub async fn Fn` per child: decorations
//! (`DecorationsClear`, `DecorationsGet`, `DecorationsGetMany`,
//! `DecorationsSet`), keybindings (`KeybindingAdd`, `KeybindingEvaluateWhen`,
//! `KeybindingGetAll`, `KeybindingLookup`, `KeybindingRemove`,
//! `KeybindingResolve`), lifecycle (`LifecycleGetPhase`,
//! `LifecycleRequestShutdown`, `LifecycleWhenPhase`), notifications and
//! progress (`NotificationEndProgress`, `NotificationShow`,
//! `NotificationShowProgress`, `NotificationUpdateProgress`, `ProgressBegin`,
//! `ProgressEnd`, `ProgressReport`), quick input (`QuickInputShowInputBox`,
//! `QuickInputShowQuickPick`), themes (`ThemesGetActive`, `ThemesList`,
//! `ThemesSet`), working copy (`WorkingCopyGetAllDirty`,
//! `WorkingCopyGetDirtyCount`, `WorkingCopyIsDirty`, `WorkingCopySetDirty`) and
//! workspaces (`WorkSpacesAddFolder`, `WorkSpacesGetFolders`,
//! `WorkSpacesGetName`, `WorkSpacesRemoveFolder`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

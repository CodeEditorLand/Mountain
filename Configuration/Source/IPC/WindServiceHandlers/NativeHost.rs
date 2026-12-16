//! NativeHost atoms - native OS-layer handlers.
//!
//! One `pub async fn Fn` per file. This mod.rs only declares sub-modules.
//!
//! The window family is compiled only when the `Window` capability is on
//! (`land_cap_window`, emitted from the store's `Capability`/`Subscription`
//! rows). The router answers a refusal for those commands when it is off.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ClipboardHas;

pub mod ClipboardReadBuffer;

pub mod ClipboardReadFindText;

pub mod ClipboardReadImage;

pub mod ClipboardReadText;

pub mod ClipboardTriggerPaste;

pub mod ClipboardWriteBuffer;

pub mod ClipboardWriteFindText;

pub mod ClipboardWriteText;

#[cfg(land_cap_window)]
pub mod CloseWindow;

pub mod Exit;

pub mod FindFreePort;

#[cfg(land_cap_window)]
pub mod FocusWindow;

pub mod GetColorScheme;

pub mod GetEnvironmentPaths;

pub mod GetSystemIdleState;

pub mod GetSystemIdleTime;

pub mod GetWebSocketConfig;

#[cfg(land_cap_window)]
pub mod GetWindows;

pub mod HasWSLFeatureInstalled;

pub mod InstallShellCommand;

#[cfg(land_cap_window)]
pub mod IsFullscreen;

#[cfg(land_cap_window)]
pub mod IsMaximized;

pub mod IsPortFree;

pub mod IsRunningUnderARM64Translation;

pub mod KillProcess;

#[cfg(land_cap_window)]
pub mod MaximizeWindow;

#[cfg(land_cap_window)]
pub mod MinimizeWindow;

pub mod MoveItemToTrash;

#[cfg(land_cap_window)]
pub mod OnDidChangeMaximizeState;

pub mod OpenDevTools;

pub mod OpenExternal;

pub mod OSProperties;

pub mod OSStatistics;

pub mod PickFolder;

#[cfg(land_cap_window)]
pub mod PositionWindow;

pub mod Quit;

pub mod Relaunch;

pub mod Reload;

pub mod ResolveProxy;

pub mod Router;

#[cfg(land_cap_window)]
pub mod SetDocumentEdited;

#[cfg(land_cap_window)]
pub mod SetMinimumSize;

#[cfg(land_cap_window)]
pub mod SetRepresentedFilename;

#[cfg(land_cap_window)]
pub mod SetTitle;

#[cfg(land_cap_window)]
pub mod SetWindowAlwaysOnTop;

pub mod ShowItemInFolder;

pub mod ShowMessageBox;

pub mod ShowOpenDialog;

pub mod ShowSaveDialog;

pub mod ShowSaveDialogUI;

pub mod StartPowerSaveBlocker;

pub mod ToggleDevTools;

#[cfg(land_cap_window)]
pub mod ToggleFullScreen;

#[cfg(land_cap_window)]
pub mod ToggleWindowAlwaysOnTop;

pub mod UninstallShellCommand;

#[cfg(land_cap_window)]
pub mod UnmaximizeWindow;

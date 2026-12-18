//! # Mountain::IPC::WindServiceHandlers::NativeHost: native OS handlers
//!
//! ## What this is
//!
//! Native OS-layer handlers, one `pub async fn Fn` per child: clipboard
//! (`ClipboardHas`, `ClipboardReadBuffer`, `ClipboardReadFindText`,
//! `ClipboardReadImage`, `ClipboardReadText`, `ClipboardTriggerPaste`,
//! `ClipboardWriteBuffer`, `ClipboardWriteFindText`, `ClipboardWriteText`),
//! window family gated by `#[Rail::when("Capability/Window")]`
//! (`CloseWindow`, `FocusWindow`, `GetWindows`, `IsFullscreen`, `IsMaximized`,
//! `MaximizeWindow`, `MinimizeWindow`, `OnDidChangeMaximizeState`,
//! `PositionWindow`, `SetDocumentEdited`, `SetMinimumSize`,
//! `SetRepresentedFilename`, `SetTitle`, `SetWindowAlwaysOnTop`,
//! `ToggleFullScreen`, `ToggleWindowAlwaysOnTop`, `UnmaximizeWindow`) and the
//! rest (`Exit`, `FindFreePort`, `GetColorScheme`, `GetEnvironmentPaths`,
//! `GetSystemIdleState`, `GetSystemIdleTime`, `GetWebSocketConfig`,
//! `HasWSLFeatureInstalled`, `InstallShellCommand`, `IsPortFree`,
//! `IsRunningUnderARM64Translation`, `KillProcess`, `MoveItemToTrash`,
//! `OpenDevTools`, `OpenExternal`, `OSProperties`, `OSStatistics`,
//! `PickFolder`, `Quit`, `Relaunch`, `Reload`, `ResolveProxy`,
//! `Router`, `ShowItemInFolder`, `ShowMessageBox`, `ShowOpenDialog`,
//! `ShowSaveDialog`, `ShowSaveDialogUI`, `StartPowerSaveBlocker`,
//! `ToggleDevTools`, `UninstallShellCommand`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ClipboardHas;

/// Minimal PNG encoder for clipboard images (RGBA8 to PNG bytes).
pub mod ClipboardPng;

pub mod ClipboardReadBuffer;

pub mod ClipboardReadFindText;

pub mod ClipboardReadImage;

pub mod ClipboardReadText;

pub mod ClipboardTriggerPaste;

pub mod ClipboardWriteBuffer;

pub mod ClipboardWriteFindText;

pub mod ClipboardWriteText;

#[Rail::when("Capability/Window")]
pub mod CloseWindow;

pub mod Exit;

pub mod FindFreePort;

#[Rail::when("Capability/Window")]
pub mod FocusWindow;

pub mod GetColorScheme;

pub mod GetEnvironmentPaths;

pub mod GetSystemIdleState;

pub mod GetSystemIdleTime;

pub mod GetWebSocketConfig;

#[Rail::when("Capability/Window")]
pub mod GetWindows;

pub mod HasWSLFeatureInstalled;

pub mod InstallShellCommand;

#[Rail::when("Capability/Window")]
pub mod IsFullscreen;

#[Rail::when("Capability/Window")]
pub mod IsMaximized;

pub mod IsPortFree;

pub mod IsRunningUnderARM64Translation;

pub mod KillProcess;

#[Rail::when("Capability/Window")]
pub mod MaximizeWindow;

#[Rail::when("Capability/Window")]
pub mod MinimizeWindow;

pub mod MoveItemToTrash;

#[Rail::when("Capability/Window")]
pub mod OnDidChangeMaximizeState;

/// Opens a new workbench window at the main window's URL.
pub mod OpenAuxiliaryWindow;

/// Power-save blockers (`caffeinate` children) and the battery probe.
pub mod PowerSaveBlocker;

/// Host probes: window count, thermal state, admin check, always-on-top flag.
pub mod HostProbe;

/// Window-level nativeHost atoms: hide/show, badge, position, disk space, open.
pub mod WindowExtras;

/// Remaining nativeHost atoms: toasts, zip files, title double-click, probes.
pub mod HostMisc;

/// Clipboard image write (PNG decode to RGBA8, arboard set_image).
pub mod ClipboardWriteImage;

/// Screenshot capture via `screencapture` (screen rect or app window id).
pub mod ScreenCapture;

pub mod OpenDevTools;

pub mod OpenExternal;

pub mod OSProperties;

pub mod OSStatistics;

pub mod PickFolder;

#[Rail::when("Capability/Window")]
pub mod PositionWindow;

pub mod Quit;

pub mod Relaunch;

pub mod Reload;

pub mod ResolveProxy;

pub mod Router;

#[Rail::when("Capability/Window")]
pub mod SetDocumentEdited;

#[Rail::when("Capability/Window")]
pub mod SetMinimumSize;

#[Rail::when("Capability/Window")]
pub mod SetRepresentedFilename;

#[Rail::when("Capability/Window")]
pub mod SetTitle;

#[Rail::when("Capability/Window")]
pub mod SetWindowAlwaysOnTop;

pub mod ShowItemInFolder;

pub mod ShowMessageBox;

pub mod ShowOpenDialog;

pub mod ShowSaveDialog;

pub mod ShowSaveDialogUI;

pub mod StartPowerSaveBlocker;

pub mod ToggleDevTools;

#[Rail::when("Capability/Window")]
pub mod ToggleFullScreen;

#[Rail::when("Capability/Window")]
pub mod ToggleWindowAlwaysOnTop;

pub mod UninstallShellCommand;

#[Rail::when("Capability/Window")]
pub mod UnmaximizeWindow;

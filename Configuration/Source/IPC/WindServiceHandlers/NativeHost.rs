//! # Mountain::IPC::WindServiceHandlers::NativeHost: native OS handlers
//!
//! ## What this is
//!
//! Native OS-layer handlers, one `pub async fn Fn` per child: clipboard
//! (`ClipboardHas`, `ClipboardReadBuffer`, `ClipboardReadFindText`,
//! `ClipboardReadImage`, `ClipboardReadText`, `ClipboardTriggerPaste`,
//! `ClipboardWriteBuffer`, `ClipboardWriteFindText`, `ClipboardWriteText`),
//! window family gated by `#[LandRail::when("Capability/Window")]`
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

pub mod ClipboardReadBuffer;

pub mod ClipboardReadFindText;

pub mod ClipboardReadImage;

pub mod ClipboardReadText;

pub mod ClipboardTriggerPaste;

pub mod ClipboardWriteBuffer;

pub mod ClipboardWriteFindText;

pub mod ClipboardWriteText;

#[LandRail::when("Capability/Window")]
pub mod CloseWindow;

pub mod Exit;

pub mod FindFreePort;

#[LandRail::when("Capability/Window")]
pub mod FocusWindow;

pub mod GetColorScheme;

pub mod GetEnvironmentPaths;

pub mod GetSystemIdleState;

pub mod GetSystemIdleTime;

pub mod GetWebSocketConfig;

#[LandRail::when("Capability/Window")]
pub mod GetWindows;

pub mod HasWSLFeatureInstalled;

pub mod InstallShellCommand;

#[LandRail::when("Capability/Window")]
pub mod IsFullscreen;

#[LandRail::when("Capability/Window")]
pub mod IsMaximized;

pub mod IsPortFree;

pub mod IsRunningUnderARM64Translation;

pub mod KillProcess;

#[LandRail::when("Capability/Window")]
pub mod MaximizeWindow;

#[LandRail::when("Capability/Window")]
pub mod MinimizeWindow;

pub mod MoveItemToTrash;

#[LandRail::when("Capability/Window")]
pub mod OnDidChangeMaximizeState;

pub mod OpenDevTools;

pub mod OpenExternal;

pub mod OSProperties;

pub mod OSStatistics;

pub mod PickFolder;

#[LandRail::when("Capability/Window")]
pub mod PositionWindow;

pub mod Quit;

pub mod Relaunch;

pub mod Reload;

pub mod ResolveProxy;

pub mod Router;

#[LandRail::when("Capability/Window")]
pub mod SetDocumentEdited;

#[LandRail::when("Capability/Window")]
pub mod SetMinimumSize;

#[LandRail::when("Capability/Window")]
pub mod SetRepresentedFilename;

#[LandRail::when("Capability/Window")]
pub mod SetTitle;

#[LandRail::when("Capability/Window")]
pub mod SetWindowAlwaysOnTop;

pub mod ShowItemInFolder;

pub mod ShowMessageBox;

pub mod ShowOpenDialog;

pub mod ShowSaveDialog;

pub mod ShowSaveDialogUI;

pub mod StartPowerSaveBlocker;

pub mod ToggleDevTools;

#[LandRail::when("Capability/Window")]
pub mod ToggleFullScreen;

#[LandRail::when("Capability/Window")]
pub mod ToggleWindowAlwaysOnTop;

pub mod UninstallShellCommand;

#[LandRail::when("Capability/Window")]
pub mod UnmaximizeWindow;

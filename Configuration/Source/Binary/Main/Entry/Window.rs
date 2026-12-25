//! # LibraryMountain::Binary::Main::Entry::Window: Tauri builder, schemes and invoke handler
//!
//! ## Contract
//!
//! - `Build::Fn(Prepared) -> Option<tauri::App>`: resolves the log level,
//!   builds the Tauri builder with the logging and conditional localhost
//!   plugins, manages the shared state, installs the setup hook, registers the
//!   `fcd` / `vscode-*` URI scheme protocols, adds the dialog and fs plugins,
//!   registers the invoke handler and builds the application.
//! - `MountainChannelFrame::MountainChannelFrameCommand`: Tauri command
//!   delegating to
//!   `IPC::ChannelServer::Dispatch::Command::MountainChannelFrame` when
//!   `RouteIPC` is compiled, or returning an explicit error when it is off.
//! - Refuses a Tauri build failure by logging and returning `None`.
//!
//! ## Limits
//!
//! - Does not run the setup hook body (`Setup`) or the event loop (`Run`).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Tauri command `MountainChannelFrame` (R5 channel frame invoke).
pub mod MountainChannelFrame;

/// Builds the Tauri application from the prepared boot state.
pub mod Build;

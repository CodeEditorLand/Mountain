//! # LibraryMountain::Binary::Build::Support::AppMenu: macOS Edit menu override
//!
//! ## Contract
//!
//! - `SetAppMenu::Fn(<App>)`: on macOS installs an Edit submenu with Cut, Copy,
//!   Paste, Separator and Select All and sets it as the application menu; on
//!   other platforms it is a no-op.
//! - `MUST NOT` include Undo or Redo in the Edit submenu so Cmd+Z and
//!   Cmd+Shift+Z reach the WKWebView JS layer where Monaco handles them.
//! - Refuses menu-install failure as fatal: any `Err` is matched, logged and
//!   the default menu retained (mechanism: `match` over `Result`).
//!
//! ## Limits
//!
//! - When menu construction or installation fails the default menu remains, so
//!   Cmd+Z may trigger native undo instead of Monaco undo.
//! - Non-macOS builds expose a no-op `SetAppMenu::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Install a custom app menu on `App`.
pub mod SetAppMenu;

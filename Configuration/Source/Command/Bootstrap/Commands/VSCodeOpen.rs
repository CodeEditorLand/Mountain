//! # LibraryMountain::Command::Bootstrap::Commands::VSCodeOpen: vscode.open command family
//!
//! ## Contract
//!
//! - `CommandVSCodeOpen::Fn`: the built-in `vscode.open(uri,
//!   columnOrOptions?, label?)` command every extension uses to jump to a file
//!   or open an external URL.
//! - `IsExternalVSCodeOpenScheme::Fn`, `VSCodeOpenScheme::Fn` and
//!   `VSCodeOpenViewColumnFromPosition::Fn`: the scheme and view-column helpers
//!   the command uses to route external schemes to `NativeHost::OpenExternal`
//!   and editor schemes to `sky://window/showTextDocument`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the command and
//!   its helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `vscode.open(uri, columnOrOptions?, label?)` command.
pub mod CommandVSCodeOpen;

/// External schemes `vscode.open` sends to the OS opener.
pub mod IsExternalVSCodeOpenScheme;

/// Lowercase scheme of a URI string.
pub mod VSCodeOpenScheme;

/// Maps the ext-host 0-based `position` to Mountain's 1-based view column.
pub mod VSCodeOpenViewColumnFromPosition;

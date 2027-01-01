//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard: clipboard handler index
//!
//! ## Contract
//!
//! - `MUST` declare the clipboard handlers: `ClipboardHas`, `ClipboardPNG`,
//!   `ClipboardReadBuffer`, `ClipboardReadFindText`, `ClipboardReadImage`,
//!   `ClipboardReadText`, `ClipboardText`, `ClipboardTriggerPaste`,
//!   `ClipboardWriteBuffer`, `ClipboardWriteFindText`, `ClipboardWriteText` and
//!   `ClipboardWriteImage`.
//! - `Access` is the single clipboard owner: every handler, the environment
//!   provider and the Track clipboard/authentication effects read and write
//!   through `Access`; no other module opens `arboard::Clipboard` directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! ## Categories
//!
//! - `Images` groups the clipboard image handlers and PNG helpers:
//!   `ClipboardPNG`, `ClipboardReadImage` and `ClipboardWriteImage`.
//! - `Text` groups the text and find-text handlers: `ClipboardText`,
//!   `ClipboardReadText`, `ClipboardReadFindText`, `ClipboardWriteText`,
//!   `ClipboardWriteFindText` and `ClipboardTriggerPaste`.
//! - `General` groups the general clipboard handlers: `ClipboardHas`,
//!   `ClipboardReadBuffer` and `ClipboardWriteBuffer`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Clipboard::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Images;

pub mod Text;

pub mod General;

pub mod Access;

pub use Images::*;

pub use Text::*;

pub use General::*;

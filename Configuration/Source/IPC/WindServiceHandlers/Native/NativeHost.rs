//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost: native OS handler index
//!
//! ## Contract
//!
//! - `MUST` declare the native OS handler categories: clipboard modules
//!   (`Clipboard`), window modules (`Window`, split into `Geometry` and
//!   `Chrome` and gated by `#[Rail::when("Capability/Window")]` where their
//!   declarations require it), host information and process modules (`Host`),
//!   shell/dialog modules (`Shell`) and power-save modules (`Power`), plus the
//!   `Router` dispatch table.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Clipboard;

pub mod Host;

pub mod Power;

pub mod Router;

pub mod Shell;

pub mod Window;

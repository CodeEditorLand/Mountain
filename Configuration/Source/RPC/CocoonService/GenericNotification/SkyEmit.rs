//! # Mountain::RPC::CocoonService::GenericNotification::SkyEmit: sky-emit notifications
//!
//! ## What this is
//!
//! Sky-emit notification handlers for `CocoonService`, each forwarding a
//! Cocoon notification to its `sky://…` channel: `DisposeStatusBarItem`,
//! `OnDidReceiveMessage`, `OpenExternal`, `OutputAppend`, `OutputAppendLine`,
//! `OutputClear`, `OutputCreate`, `OutputDispose`, `OutputShow`,
//! `ProgressComplete`, `ProgressStart`, `ProgressUpdate`,
//! `SetLanguageConfiguration`, `SetStatusBarText`, `WebviewDispose` and
//! `WebviewPostMessage`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   emit.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DisposeStatusBarItem;

pub mod OnDidReceiveMessage;

pub mod OpenExternal;

pub mod OutputAppend;

pub mod OutputAppendLine;

pub mod OutputClear;

pub mod OutputCreate;

pub mod OutputDispose;

pub mod OutputShow;

pub mod ProgressComplete;

pub mod ProgressStart;

pub mod ProgressUpdate;

pub mod SetLanguageConfiguration;

pub mod SetStatusBarText;

pub mod WebviewDispose;

pub mod WebviewPostMessage;

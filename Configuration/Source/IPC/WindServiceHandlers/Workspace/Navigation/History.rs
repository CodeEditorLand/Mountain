//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::History: History handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod HistoryCanGoBack;

pub mod HistoryCanGoForward;

pub mod HistoryClear;

pub mod HistoryGetStack;

pub mod HistoryGoBack;

pub mod HistoryGoForward;

pub mod HistoryPush;

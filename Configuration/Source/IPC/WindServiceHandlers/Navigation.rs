//! # LibraryMountain::IPC::WindServiceHandlers::Navigation: history and URI label handlers
//!
//! ## Contract
//!
//! - Declares the navigation-history handlers `HistoryCanGoBack`,
//!   `HistoryCanGoForward`, `HistoryClear`, `HistoryGetStack`, `HistoryGoBack`,
//!   `HistoryGoForward` and `HistoryPush`.
//! - Declares the URI-label handlers `LabelGetBase`, `LabelGetURI` and
//!   `LabelGetWorkSpace`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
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

pub mod LabelGetBase;

pub mod LabelGetURI;

pub mod LabelGetWorkSpace;

//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation: history and URI label handlers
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

pub mod History;

pub mod Label;

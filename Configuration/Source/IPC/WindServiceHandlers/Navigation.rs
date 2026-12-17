//! # Mountain::IPC::WindServiceHandlers::Navigation: history and URI labels
//!
//! ## What this is
//!
//! Two related responsibilities sharing the dispatcher family: `History*`
//! (back/forward chain over editor URIs in
//! `ApplicationState.Feature.NavigationHistory` driving the back/forward
//! buttons and Cmd+Alt+- jump list) and `Label*` (URI → human-readable label
//! for tabs, breadcrumbs and quick-open). It declares `HistoryCanGoBack`,
//! `HistoryCanGoForward`, `HistoryClear`, `HistoryGetStack`, `HistoryGoBack`,
//! `HistoryGoForward`, `HistoryPush`, `LabelGetBase`, `LabelGetURI` and
//! `LabelGetWorkSpace`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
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

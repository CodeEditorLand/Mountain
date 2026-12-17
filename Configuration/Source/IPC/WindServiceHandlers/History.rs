//! # Mountain::IPC::WindServiceHandlers::History: history handler router
//!
//! ## What this is
//!
//! Declaration file for the Wind history command handlers; it declares
//! `HistoryRouter` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `HistoryRouter` owns
//!   dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod HistoryRouter;

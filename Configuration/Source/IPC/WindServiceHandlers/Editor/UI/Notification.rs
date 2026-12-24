//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Notification: notification UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the notification UI handlers: `NotificationEndProgress`,
//!   `NotificationShow`, `NotificationShowProgress` and
//!   `NotificationUpdateProgress`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod NotificationEndProgress;

pub mod NotificationShow;

pub mod NotificationShowProgress;

pub mod NotificationUpdateProgress;

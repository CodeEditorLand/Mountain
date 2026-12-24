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

#[path = "Notification/NotificationEndProgress.rs"]
pub mod NotificationEndProgress;

#[path = "Notification/NotificationShow.rs"]
pub mod NotificationShow;

#[path = "Notification/NotificationShowProgress.rs"]
pub mod NotificationShowProgress;

#[path = "Notification/NotificationUpdateProgress.rs"]
pub mod NotificationUpdateProgress;

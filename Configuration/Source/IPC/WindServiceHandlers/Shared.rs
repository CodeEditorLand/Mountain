//! # LibraryMountain::IPC::WindServiceHandlers::Shared: shared handler utilities and services
//!
//! ## Contract
//!
//! - `MUST` declare the shared handler utilities (`Utilities`), the logger
//!   registry (`LoggerRegistry`), the secret encryption handlers
//!   (`Encryption`), the shared OS URI opener (`PlatformOpener`), the product
//!   channel (`Product`) and the URL channels (`URLHandler`, `URLService`), and
//!   the policy and signing channels (`Policy`, `Sign`) under the `Channels`
//!   category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! ## Categories
//!
//! - `Channels` groups the policy and signing channels: `Policy` and `Sign`.
//!
//! `Channels` is public and re-exported at this root, so every original path
//! (`Shared::<Child>`) remains valid. `Encryption`, `LoggerRegistry`,
//! `PlatformOpener`, `Product`, `URLHandler`, `URLService` and `Utilities` stay
//! direct children because each owns a nested child directory.
//!
//! Schema index: this file declares its category and direct children and holds
//! no definition of its own.

pub mod Channels;

pub mod Encryption;

/// Registered logger registry for `logger:registerLogger` /
/// `getRegisteredLoggers`.
pub mod LoggerRegistry;

/// Shared OS URI opener (`Open_Detached`, `Open_And_Wait`).
pub mod PlatformOpener;

/// Product channel (`product:getProductConfiguration`,
/// `product:getSystemVersion`).
pub mod Product;

/// URL handler channel (`urlHandler`).
pub mod URLHandler;

/// URL service channel (`url`: `open`, `create`, `registerHandler`).
pub mod URLService;

pub mod Utilities;

pub use Channels::*;

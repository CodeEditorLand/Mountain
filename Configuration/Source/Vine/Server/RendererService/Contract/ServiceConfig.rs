//! # LibraryMountain::Vine::Server::RendererService::Contract::ServiceConfig: service limits
//!
//! ## Contract
//!
//! - Declares the renderer service limits: `MaxMethodNameLength`,
//!   `MaxParameterBytes`, `StreamBuffer` and `WatchBuffer`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod MaxMethodNameLength;

pub mod MaxParameterBytes;

pub mod StreamBuffer;

pub mod WatchBuffer;

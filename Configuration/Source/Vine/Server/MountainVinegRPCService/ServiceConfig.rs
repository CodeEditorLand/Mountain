//! # LibraryMountain::Vine::Server::MountainVinegRPCService::ServiceConfig: service limits
//!
//! ## Contract
//!
//! - Declares the MountainService limits: `CancellationTimeoutMilliseconds`,
//!   `MaxConcurrentOperations` and `MaxMethodNameLength`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CancellationTimeoutMilliseconds;

pub mod MaxConcurrentOperations;

pub mod MaxMethodNameLength;

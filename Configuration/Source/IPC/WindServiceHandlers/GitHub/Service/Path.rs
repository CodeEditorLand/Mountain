//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path: GitHub API, raw-content, redirect and Link URL resolution
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one path safety
//!   check, URL resolution or header parser.
//! - `MUST` refuse paths that escape the configured API endpoint (mechanism:
//!   `ReadUrl::Fn`), require an immutable commit path for raw-content
//!   downloads (`RawContentUrl::Fn`) and validate a `redirect: 'manual'`
//!   `Location` target as an https URL without credentials
//!   (`ManualRedirectTarget::Fn`).
//! - `MUST` read the `x-github-request-id` header (`ValidRequestID::Fn`) and
//!   the `Link` `rel="next"` page (`NextLinkOf::Fn`/`NextPagePath::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each check and
//!   parser.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PathUnsafe;

pub mod ReadUrl;

pub mod RawContentUrl;

pub mod ManualRedirectTarget;

pub mod ValidRequestID;

pub mod NextLinkOf;

pub mod NextPagePath;

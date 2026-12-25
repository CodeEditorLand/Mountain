//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Payload: language-feature payload readers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one payload
//!   reader.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each reader.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod UriOf;

pub mod TaggedUri;

pub mod HandleOf;

pub mod FieldOf;

pub mod JsonOf;

pub mod RequestIdOf;

pub mod PreviousResultIdOf;

//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire: shared utility wire handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod JSONValueHelpers;

pub mod NewID;

pub mod MetadataEncoding;

pub mod ChannelPriority;

pub mod BufferBytes;

pub mod CocoonPayload;

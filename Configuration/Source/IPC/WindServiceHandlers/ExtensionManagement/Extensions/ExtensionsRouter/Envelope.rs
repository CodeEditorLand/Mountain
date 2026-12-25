//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Envelope: extension envelopes and installation
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one envelope
//!   helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Local_Envelope;

pub mod Overlay_Metadata;

pub mod Install_From_Gallery;

pub mod Copy_Directory;

//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Documents: document and edit methods
//!
//! Router for the open-file, document-mirror, diff, encoding and
//! edit-sequence methods; each child owns one trait method implementation.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod OpenFile;

pub mod GetTextDocuments;

pub mod GetTextDiff;

pub mod Decode;

pub mod Encode;

pub mod ApplyEditSequence;

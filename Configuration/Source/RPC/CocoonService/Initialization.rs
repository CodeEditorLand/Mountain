//! Initialization-domain handlers for `CocoonService`.
//! `CancelOperation::Fn`, `InitialHandshake::Fn`, `InitExtensionHost::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// CancelOperation handler: cancels a pending operation by its cancellation
/// token.
pub mod CancelOperation;

/// InitExtensionHost handler: initializes a new extension host connection.
pub mod InitExtensionHost;

/// InitialHandshake handler: performs the initial handshake with an extension
/// host.
pub mod InitialHandshake;

//! # Mountain::ApplicationState::DTO: state DTOs
//!
//! ## What this is
//!
//! Serializable DTOs for state persistence and IPC transmission, one file per
//! type with `pub struct Struct` matching the Cocoon wire format: it declares
//! `CustomDocumentStateDTO`, `DocumentStateDTO`,
//! `ExtensionDescriptionStateDTO`, `MarkerDataDTO`, `MarkerSeverity`,
//! `MergedConfigurationStateDTO`, `OutputChannelStateDTO`,
//! `ProviderRegistrationDTO`, `RPCRangeDTO`, `RPCModelContentChangeDTO`,
//! `TerminalStateDTO`, `TreeViewStateDTO`, `WebviewStateDTO`, `WindowStateDTO`
//! and `WorkSpaceFolderStateDTO`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   DTO.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Custom document state DTO.
pub mod CustomDocumentStateDTO;

/// Standard document state DTO.
pub mod DocumentStateDTO;

/// Extension description state DTO.
pub mod ExtensionDescriptionStateDTO;

/// Marker (diagnostic) data DTO.
pub mod MarkerDataDTO;

/// Marker severity levels enumeration.
pub mod MarkerSeverity;

/// Merged configuration state DTO.
pub mod MergedConfigurationStateDTO;

/// Output channel state DTO.
pub mod OutputChannelStateDTO;

/// Provider registration state DTO.
pub mod ProviderRegistrationDTO;

/// LSP-compatible range DTO for IPC transmission.
pub mod RPCRangeDTO;

/// Model content change DTO for IPC transmission.
pub mod RPCModelContentChangeDTO;

/// Terminal instance state DTO.
pub mod TerminalStateDTO;

/// Tree view panel state DTO.
pub mod TreeViewStateDTO;

/// Webview panel state DTO.
pub mod WebviewStateDTO;

/// Window state DTO.
pub mod WindowStateDTO;

/// Workspace folder state DTO.
pub mod WorkSpaceFolderStateDTO;

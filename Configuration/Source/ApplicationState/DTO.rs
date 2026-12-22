//! # LibraryMountain::ApplicationState::DTO: state DTOs
//!
//! ## Contract
//!
//! - `MUST` declare one module per DTO, each matching the Cocoon wire format in
//!   camelCase JSON.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own each DTO.
//!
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

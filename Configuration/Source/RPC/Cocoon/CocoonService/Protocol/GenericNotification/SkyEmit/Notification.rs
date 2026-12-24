//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::Notification: notification emits
//!
//! ## Contract
//!
//! - Declares the six notification sky-emit handler modules:
//!   `LanguageServerStatus`, `MarkersChange`, `OpenExternal`, `SecurityIncident`,
//!   `SetLanguageConfiguration` and `WindowShowMessage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit.

/// Emits `sky://language/server-status` with the parameters verbatim.
pub mod LanguageServerStatus;

/// Applies `markers.change` to the diagnostics provider.
pub mod MarkersChange;

/// Emits `sky://native/openExternal` with the URL.
pub mod OpenExternal;

/// Emits `sky://security/incident` with the parameters verbatim.
pub mod SecurityIncident;

/// Emits `sky://language/configure` with the parameters verbatim.
pub mod SetLanguageConfiguration;

/// Emits `sky://notification/show` with the parameters verbatim.
pub mod WindowShowMessage;

//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::CocoonBundleProbe: bundled entry probe
//!
//! ## Contract
//!
//! - `Const: &str`: resource-root-relative path to the bundled entry module,
//!   read from the generated `ResourcePath::Tauri::Cocoon_Main_Script`
//!   constant; `ResolveBootstrapScript` uses it as a resource probe.
//!
//! ## Limits
//!
//! - Resource-root-relative only; the caller joins `Resource_Root` for an
//!   executable-relative probe.

/// Resource-root-relative path to the bundled entry module; generated from the
/// one typed resource table (`ResourcePath::Tauri::Cocoon_Main_Script`).
pub(crate) const Const: &str = crate::ResourcePath::Tauri::Cocoon_Main_Script;

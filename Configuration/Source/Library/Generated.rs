//! # LibraryMountain::Generated: Maintain-generated tile tree
//!
//! ## Contract
//!
//! - The generated `ProviderType` -> VS Code surface map
//!   (`Configuration/Generated/Surface/ILanguageFeaturesService.rs`).
//! - `RPC`: the generated RPC handler, method, dispatch and gap rows
//!   (`Configuration/Generated/Surface/RPC.rs`).
//! - Surface dispatch rows come from the canonical SurfaceDescriptor projection
//!   (`crate::Surface::Projection::Surfaces`); no generated surface table,
//!   contract or module index exists in this tree any more.
//! - `MUST NOT` edit the generated files by hand: Maintain Codegen Protocol and
//!   Maintain Codegen LanguageFeatureSurface own the tree, and the default
//!   build compiles without it.
//!
//! ## Limits
//!
//! - Only compiled with `Surface_Generated`.

// Generated `ProviderType` -> VS Code surface map
// (`Configuration/Generated/Surface/ILanguageFeaturesService.rs`).
include!("../../Generated/Surface/ILanguageFeaturesService.rs");

/// Generated RPC handler, method, dispatch and gap rows
/// (`Configuration/Generated/Surface/RPC.rs`). Declared directly so dispatch
/// consumers reach `Generated::RPC` without a `pub use` re-export.
#[path = "../../Generated/Surface/RPC.rs"]
pub mod RPC;

use Common::LanguageFeature::DTO::ProviderType;

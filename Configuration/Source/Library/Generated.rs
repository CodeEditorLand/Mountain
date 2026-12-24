//! # LibraryMountain::Generated: Water-generated tile tree
//!
//! ## Contract
//!
//! - `Index`: the generated module index (`Configuration/Generated/Water/
//!   Module.rs`).
//! - The generated `ProviderType` -> VS Code surface map
//!   (`Configuration/Generated/Water/ILanguageFeaturesService.rs`).
//! - `Matrix`: the active tile table emitted by Water
//!   (`Configuration/Generated/Water/Matrix.rs`).
//! - `RPC`: the generated RPC handler, method, dispatch and gap rows
//!   (`Configuration/Generated/Water/RPC.rs`).
//! - `MUST NOT` edit the generated files by hand: Water owns the tree, and the
//!   default build compiles without it.
//!
//! ## Limits
//!
//! - Only compiled with `Water_Generated`.

// Included as a module file because Water emits inner doc comments at its
// top; `include!` rejects those after the module opening brace.
#[path = "../../Generated/Water/Module.rs"]
pub mod Index;

// Generated `ProviderType` -> VS Code surface map
// (`Configuration/Generated/Water/ILanguageFeaturesService.rs`).
include!("../../Generated/Water/ILanguageFeaturesService.rs");

/// Active tile table emitted by Water
/// (`Configuration/Generated/Water/Matrix.rs`).
pub mod Matrix {
	include!("../../Generated/Water/Matrix.rs");
}

/// Generated RPC handler, method, dispatch and gap rows
/// (`Configuration/Generated/Water/RPC.rs`). Declared directly so dispatch
/// consumers reach `Generated::RPC` without a `pub use` re-export.
#[path = "../../Generated/Water/RPC.rs"]
pub mod RPC;

use Common::LanguageFeature::DTO::ProviderType;

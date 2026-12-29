//! # LibraryMountain::Generated: Maintain-generated tile tree
//!
//! ## Contract
//!
//! - `Index`: the generated module index (`Configuration/Generated/Surface/
//!   Module.rs`).
//! - The generated `ProviderType` -> VS Code surface map
//!   (`Configuration/Generated/Surface/ILanguageFeaturesService.rs`).
//! - `RPC`: the generated RPC handler, method, dispatch and gap rows
//!   (`Configuration/Generated/Surface/RPC.rs`).
//! - `MUST NOT` edit the generated files by hand: Maintain Codegen Surface and
//!   Maintain Codegen Protocol own the tree, and the default build compiles
//!   without it.
//!
//! ## Limits
//!
//! - Only compiled with `Surface_Generated`.

// Included as a module file because the generator emits inner doc comments at its
// top; `include!` rejects those after the module opening brace.
#[path = "../../Generated/Surface/Module.rs"]
pub mod Index;

// Generated `ProviderType` -> VS Code surface map
// (`Configuration/Generated/Surface/ILanguageFeaturesService.rs`).
include!("../../Generated/Surface/ILanguageFeaturesService.rs");

/// Generated RPC handler, method, dispatch and gap rows
/// (`Configuration/Generated/Surface/RPC.rs`). Declared directly so dispatch
/// consumers reach `Generated::RPC` without a `pub use` re-export.
#[path = "../../Generated/Surface/RPC.rs"]
pub mod RPC;

use Common::LanguageFeature::DTO::ProviderType;

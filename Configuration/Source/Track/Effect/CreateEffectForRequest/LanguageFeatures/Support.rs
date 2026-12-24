//! # CreateEffectForRequest::LanguageFeatures::Support: language-feature helper leaves
//!
//! ## Contract
//!
//! - `ProviderOf::Fn`: looks up the provider kind for a snake-case
//!   registration wire in `Registration::Const`.
//! - `CreateProviderEffect::Fn`: builds the registration effect for a provider
//!   kind from either the object notification shape or the positional
//!   MainThread shape.
//! - `Params::*`: positional/named argument readers shared by the
//!   `provide*`/`prepare*` arms.
//! - `Shapes::*`: URI, position, hierarchy-item, selector and outcome
//!   normalisers shared by the effect constructors.
//!
//! ## Limits
//!
//! - This router holds no logic; each child leaf owns one helper.

#[path = "Support/Params.rs"]
pub mod Params;

#[path = "Support/Shapes.rs"]
pub mod Shapes;

#[path = "Support/ProviderOf.rs"]
pub mod ProviderOf;

#[path = "Support/CreateProviderEffect.rs"]
pub mod CreateProviderEffect;

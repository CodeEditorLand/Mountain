//! # Mountain::Environment::ProviderTraitImplMacro
//!
//! ## What this is
//!
//! Declarative macro `impl_provider!` generating
//! `Requires<dyn T>::Require` for `MountainEnvironment` by cloning self into an
//! `Arc`, removing the boilerplate of 25+ identical provider impls with zero
//! runtime overhead.
//!
//! ## What it refuses
//!
//! - A trait `MountainEnvironment` does not implement: the compiler reports the
//!   error on the generated impl block.

/// Macro that generates `Requires<dyn T>` trait implementations for
/// `MountainEnvironment`.
///
/// # Arguments
///
/// * `$trait_name` - The canonical leaf path of the trait (without `dyn`).
///
/// # Example
///
/// ```rust,ignore
/// impl_provider!(Command::Executor::Trait);
/// ```
///
/// Expands to:
///
/// ```rust,ignore
/// impl Requires<dyn Command::Executor::Trait> for MountainEnvironment {
///     fn Require(&self) -> Arc<dyn Command::Executor::Trait> {
///         Arc::new(self.clone())
///     }
/// }
/// ```
#[macro_export]
macro_rules! impl_provider {
	($trait_name:path) => {
		impl Requires::Trait<dyn $trait_name> for MountainEnvironment {
			fn Require(&self) -> Arc<dyn $trait_name> { Arc::new(self.clone()) }
		}
	};
}

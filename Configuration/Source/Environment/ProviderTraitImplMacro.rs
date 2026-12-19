//! # Mountain::Environment::ProviderTraitImplMacro: `impl_provider!` macro
//!
//! ## Contract
//!
//! - `impl_provider!(<TraitPath>)`: implements
//!   `Requires::Trait<dyn <TraitPath>> for MountainEnvironment`, with
//!   `Require(&self) -> Arc<dyn <TraitPath>>` returning `Arc::new(self.clone())`.
//! - Refuses a trait `MountainEnvironment` does not implement: the generated
//!   impl block fails to compile (mechanism: compiler error at the expansion).
//!
//! ## Limits
//!
//! - Each `Require` call allocates a fresh `Arc` from a clone of the
//!   environment; no handle is cached.
//! - The expansion names `Requires::Trait`, `MountainEnvironment` and `Arc`
//!   unqualified, so the call site must have them in scope.

/// Implements `Requires::Trait<dyn $trait_name>` for `MountainEnvironment`.
///
/// `$trait_name` is the canonical leaf path of the trait, without `dyn`.
/// The generated `Require` clones the environment into a new `Arc`.
///
/// # Examples
///
/// ```text
/// impl_provider!(Command::Executor::Trait);
/// ```
///
/// expands to:
///
/// ```text
/// impl Requires::Trait<dyn Command::Executor::Trait> for MountainEnvironment {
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

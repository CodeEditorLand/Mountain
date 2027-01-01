//! # LibraryMountain::Environment::Core::ProviderTraitImplMacro: `impl_provider!` macro
//!
//! ## Contract
//!
//! - `impl_provider!(<TraitPath>)`: implements
//!   `Requires::EnvironmentRequires<dyn <TraitPath>> for MountainEnvironment`,
//!   with `Require(&self) -> Arc<dyn <TraitPath>>` returning
//!   `Arc::new(self.clone())` and the `Require_FromArc(&Arc<Self>)` hook
//!   returning `Arc::clone(this)` coerced to `Arc<dyn <TraitPath>>`.
//! - Refuses a trait `MountainEnvironment` does not implement: the generated
//!   impl block fails to compile (mechanism: compiler error at the expansion).
//!
//! ## Limits
//!
//! - `Require` on a bare `&MountainEnvironment` still allocates a fresh `Arc`
//!   from a clone of the environment; only the `Arc<MountainEnvironment>` path
//!   (the runtime's `Environment` handle) is allocation-free.
//! - The expansion names `Requires::EnvironmentRequires`, `MountainEnvironment`
//!   and `Arc` unqualified, so the call site must have them in scope.

/// Implements `Requires::EnvironmentRequires<dyn $trait_name>` for
/// `MountainEnvironment`.
///
/// `$trait_name` is the canonical leaf path of the trait, without `dyn`.
/// The generated `Require` clones the environment into a new `Arc`; the
/// `Require_FromArc` override reuses an existing `Arc<MountainEnvironment>`
/// by cloning the handle and coercing it, so `RunTime.Environment.Require()`
/// does not allocate.
///
/// # Examples
///
/// ```text
/// impl_provider!(Command::Executor::CommandExecutor);
/// ```
///
/// expands to:
///
/// ```text
/// impl Requires::EnvironmentRequires<dyn Command::Executor::CommandExecutor> for MountainEnvironment {
///     fn Require(&self) -> Arc<dyn Command::Executor::CommandExecutor> {
///         Arc::new(self.clone())
///     }
///
///     fn Require_FromArc(this:&Arc<Self>) -> Arc<dyn Command::Executor::CommandExecutor> {
///         Arc::clone(this)
///     }
/// }
/// ```
#[macro_export]
macro_rules! impl_provider {
	($trait_name:path) => {
		impl Requires::EnvironmentRequires<dyn $trait_name>
			for MountainEnvironment
		{
			fn Require(&self) -> Arc<dyn $trait_name> { Arc::new(self.clone()) }

			// The runtime always holds the environment as
			// `Arc<MountainEnvironment>`; reuse that handle instead of cloning
			// the environment into a new Arc.
			fn Require_FromArc(this: &Arc<Self>) -> Arc<dyn $trait_name> {
				Arc::clone(this) as Arc<dyn $trait_name>
			}
		}
	};
}

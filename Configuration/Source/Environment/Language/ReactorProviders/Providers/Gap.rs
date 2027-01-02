//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Gap: structural provider catalog gaps

/// One structural gap found while deriving the provider catalog.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
	/// A Rest `register*Provider` row matched no provider kind and no derived
	/// protocol descriptor.
	APIWithoutProviderKind {
		/// Dotted API key.
		api: String,
	},

	/// No ExtHost invocation surface was derived for the provider kind.
	ProviderKindWithoutInvocation {
		/// Provider kind label.
		kind: String,
	},

	/// The generated `ILanguageFeaturesService` map has no VS Code surface
	/// for the provider kind.
	ProviderKindWithoutFeatureSurface {
		/// Provider kind label.
		kind: String,
	},

	/// The generated feature surface has no canonical schema descriptor
	/// (the `vscode-api.json` / `vscode-dts.json` facts do not list it).
	FeatureSurfaceNotInSchema {
		/// Provider kind label.
		kind: String,

		/// Tile surface from `ILanguageFeaturesService`.
		surface: String,
	},

	/// A derived invocation method is not listed by the generated RPC table's
	/// `ExtHostLanguageFeaturesShape` method table.
	InvocationNotListedInRPC {
		/// Provider kind label.
		kind: String,

		/// ExtHost method name.
		method: String,
	},

	/// A camelCase registration wire is not listed by the generated RPC table's
	/// `MainThreadLanguageFeaturesShape` method table.
	RegistrationWireNotListedInRPC {
		/// Provider kind label.
		kind: String,

		/// Registration wire name.
		wire: String,
	},
}

impl fmt::Display for Gap {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::APIWithoutProviderKind { api } => {
				write!(
					formatter,
					"registration API '{api}' has no provider kind"
				)
			},

			Self::ProviderKindWithoutInvocation { kind } => {
				write!(
					formatter,
					"provider kind '{kind}' has no invocation surface"
				)
			},

			Self::ProviderKindWithoutFeatureSurface { kind } => {
				write!(
					formatter,
					"provider kind '{kind}' has no feature surface"
				)
			},

			Self::FeatureSurfaceNotInSchema { kind, surface } => {
				write!(
					formatter,
					"provider kind '{kind}' feature surface '{surface}' is not in \
					 the canonical schema"
				)
			},

			Self::InvocationNotListedInRPC { kind, method } => {
				write!(
					formatter,
					"provider kind '{kind}' invocation '{method}' is not listed \
					 in Generated RPC methods"
				)
			},

			Self::RegistrationWireNotListedInRPC { kind, wire } => {
				write!(
					formatter,
					"provider kind '{kind}' registration wire '{wire}' is not \
					 listed in Generated RPC methods"
				)
			},
		}
	}
}

use std::fmt;

//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Scope: configuration scopes

/// One configuration scope in precedence order (lowest to highest).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scope {

	/// Generated model defaults.
	Default,

	/// User `settings.json`.
	User,

	/// Workspace settings.
	Workspace,

	/// Workspace-folder `.vscode/settings.json`.
	WorkspaceFolder,

	/// Process-local in-memory overrides.
	Memory,
}

/// Scopes from lowest to highest precedence.
pub(crate) const Precedence:&[Scope] = &[
	Scope::Default,

	Scope::User,

	Scope::Workspace,

	Scope::WorkspaceFolder,

	Scope::Memory,
];

impl Scope {

	/// Stable wire/log label for the scope.
	pub(crate) fn Label(self) -> &'static str {
		match self {
			Scope::Default => "default",

			Scope::User => "user",

			Scope::Workspace => "workspace",

			Scope::WorkspaceFolder => "workspaceFolder",

			Scope::Memory => "memory",
		}
	}

	/// Maps a vanilla `ConfigurationTarget` to the runtime scope, or `None` for
	/// read-only targets (`Policy`).
	pub(crate) fn OfTarget(Target:Target::Enum) -> Option<Scope> {
		match Target {
			Target::Enum::Default => Some(Scope::Default),

			Target::Enum::User | Target::Enum::UserLocal => Some(Scope::User),

			Target::Enum::Workspace => Some(Scope::Workspace),

			Target::Enum::WorkspaceFolder => Some(Scope::WorkspaceFolder),

			Target::Enum::Memory => Some(Scope::Memory),

			Target::Enum::Policy => None,
		}
	}
}

use Common::Configuration::DTO::Target;

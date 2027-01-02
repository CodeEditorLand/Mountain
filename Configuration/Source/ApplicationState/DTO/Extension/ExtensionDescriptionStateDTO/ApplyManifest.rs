//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ApplyManifest: consume the shared normalized manifest rows

impl ExtensionExtensionDescriptionStateDTO {
	/// Overwrites every manifest-derived field of this description with the
	/// shared `Hosted::ExtensionManifest` typed projection: identity, entries,
	/// engines, enabled API proposals, normalized activation events, raw
	/// `contributes` (what the vanilla extension host reads), the normalized
	/// contribution rows (`contributionRows`) for Cocoon InitData, and the
	/// passthrough metadata fields (module type, categories, keywords,
	/// repository, bugs, homepage, license, icon, aiKey, extensionKind,
	/// capabilities, dependencies, pack, preview, API, development flag).
	/// Live scanning and cache hydration both call this one mapper, so a
	/// cached normalized row produces the same DTO as a fresh disk scan.
	/// `ProjectManifest` is the constructor that pairs it with neutral
	/// discovery defaults.
	pub fn ApplyManifest(
		&mut self,

		Parsed: &Hosted::ExtensionManifest::Manifest::Struct,
	) {
		self.Identifier = serde_json::json!({ "value": Parsed.ID });

		self.Publisher = Parsed.Publisher.clone();

		self.Name = Parsed.Name.clone();

		self.Version = Parsed.Version.clone();

		self.DisplayName = Parsed.DisplayName.clone();

		self.Description = Parsed.Description.clone();

		self.Main = Parsed.Main.clone();

		self.Browser = Parsed.Browser.clone();

		self.Engines = Parsed.Engines.clone();

		self.EnabledAPIProposals = Parsed.EnabledAPIProposals.clone();

		self.Contributes = Some(Parsed.Contributes.clone());

		self.ActivationEvents = Some(Parsed.NormalizedActivationEvents.clone());

		self.ContributionRows = Some(
			Hosted::ExtensionManifest::Projection::ContributionRows::Fn(Parsed),
		);

		self.ModuleType = Parsed.ModuleType.clone();

		self.IsUnderDevelopment = Parsed.IsUnderDevelopment.unwrap_or(false);

		self.Categories = Parsed.Categories.clone();

		self.Keywords = Parsed.Keywords.clone();

		self.Repository = Parsed.Repository.clone();

		self.Bugs = Parsed.Bugs.clone();

		self.Homepage = Parsed.Homepage.clone();

		self.License = Parsed.License.clone();

		self.Icon = Parsed.Icon.clone();

		self.AIKey = Parsed.AIKey.clone();

		self.ExtensionKind = Parsed.ExtensionKind.clone();

		self.Capabilities = Parsed.Capabilities.clone();

		self.ExtensionDependencies = match Parsed.ExtensionDependenciesDeclared
		{
			true => Some(Parsed.ExtensionDependencies.clone()),

			false => None,
		};

		self.ExtensionPack = match Parsed.ExtensionPackDeclared {
			true => Some(Parsed.ExtensionPack.clone()),

			false => None,
		};

		self.Preview = Parsed.Preview;

		self.API = Parsed.API.clone();
	}
}

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO;

//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ApplyManifest: consume the shared normalized manifest rows

impl Struct {
	/// Overwrites the manifest-derived fields of this description with the
	/// shared `Hosted::ExtensionManifest` typed projection: identity, entries,
	/// enabled API proposals, normalized activation events, raw `contributes`
	/// (what the vanilla extension host reads) and the normalized contribution
	/// rows (`contributionRows`) for Cocoon InitData.
	pub fn ApplyManifest(
		&mut self,

		Parsed:&Hosted::ExtensionManifest::Manifest,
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

		self.ContributionRows =
			Some(Hosted::ExtensionManifest::ContributionRows(Parsed));
	}
}

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct;

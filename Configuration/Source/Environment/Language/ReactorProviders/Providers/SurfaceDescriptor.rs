//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::SurfaceDescriptor: the provider catalog as canonical SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `Rows(&Catalog) -> Vec<Common::Surface::Descriptor::Struct>`: projects
//!   the facts-derived provider catalog into the single universal
//!   `SurfaceDescriptor` primitive. One `Provider`/`ProviderRegistration` row
//!   per `ProviderType` provider kind (`Shape = "LanguageFeatures"`,
//!   `Member = kind label`) and one `Provider`/`ProviderRegistration` row per
//!   derived non-`ProviderType` ExtHost reverse protocol
//!   (`Shape = "LanguageFeaturesProtocol"`, `Member = protocol key`). Every
//!   field is a projection of the existing `Descriptor`/`ProtocolDescriptor`
//!   rows (registration wires, invocation methods, feature surface, gaps); no
//!   provider list, method list or API key is authored here.
//! - Owner `Mountain` (the Rust host-boundary owner of the `LanguageFeatures`
//!   capability), capability `LanguageFeatures`, tier from the generated
//!   `FeatureCore` `ServicePlan::Find("LanguageFeatures").TierDefault`,
//!   codec `Hosted::Boundary`, guard `OwnerGate`, reply `Reply`, session
//!   `Session`.
//! - Implementation/state reflect the derived catalog: a kind with an
//!   invocation and feature surface is `Native`/`Described`; a kind with an
//!   invocation only is `Bridge`/`Described`; a kind with no invocation is
//!   `Missing`/`Declared`. A protocol with provider callbacks is `Bridge`,
//!   otherwise `Native`. Verification stays `Static` (declared fact coverage,
//!   never runtime proof).
//! - `Graph_Of(&[Descriptor::Struct])` builds the canonical universal contract
//!   graph (`Common::Surface::Graph::Graph<SurfaceNode, Owns>`) over the same
//!   rows; `Validate(&Catalog)` runs `Common::Surface::Validate::Rows` and the
//!   graph `Validate` over the projected rows.
//!
//! ## Limits
//!
//! - Projection only; no runtime behaviour changes and the proactor stays
//!   opt-in behind `ReactorProviders`. The canonical generated projection and
//!   redb rows are emitted by `Maintain Codegen Transport` (`SurfaceDescriptor`)
//!   from `DeriveTransport::Transport::Project::SurfaceDescriptor`; folding
//!   these rows into that single generated projection is tracked on task-52.
//! - `Graph_Of` carries the descriptor nodes; cross-surface owner/route edges
//!   are built by the canonical graph owner from the row fields, not
//!   duplicated here.

/// Project the facts-derived provider catalog into canonical `SurfaceDescriptor` rows.
pub fn Rows(Catalog:&Catalog::Catalog) -> Vec<SurfaceDescriptor::Struct> {
	let Capability = "LanguageFeatures";

	let Tier = Tier_Default();

	let mut Out:Vec<SurfaceDescriptor::Struct> = Vec::new();

	for KindRow in Catalog.descriptors() {
		let Member = KindRow.label.clone();

		let mut Row = Base(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"LanguageFeatures",
			&Member,
			Capability,
			&Tier,
		);

		let Wires:Vec<&str> = KindRow
			.registration_wires
			.iter()
			.map(|Each| Each.wire)
			.collect();

		let Methods:Vec<&str> = KindRow
			.invocation_methods
			.iter()
			.copied()
			.collect();

		Row.TypeSignature = format!(
			"Provider<{Member}>(register: [{}]; invoke: [{}])",
			Wires.join(", "),
			Methods.join(", ")
		);

		Row.Direction = "Bidirectional".to_string();

		Row.Request = KindRow.primary_invocation.unwrap_or("").to_string();

		Row.Response = "ProviderResult".to_string();

		Row.Handle = "ProviderHandle".to_string();

		Row.Key = KindRow.api_key.clone().unwrap_or_default();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Family = "LanguageFeatureProvider".to_string();

		Row.Source =
			"Mountain::Environment::Language::ReactorProviders::Providers::Catalog"
				.to_string();

		Row.Tests =
			"Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Test.rs"
				.to_string();

		let (StateValue, Implementation) = Kind_State(KindRow);

		Row.State = StateValue;

		Row.Implementation = Implementation;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1
			+ KindRow.invocation_methods.len() as u32
			+ KindRow.registration_wires.len() as u32;

		Out.push(Row);
	}

	for Protocol in Catalog.protocols() {
		let Member = Protocol.key.clone();

		let mut Row = Base(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"LanguageFeaturesProtocol",
			&Member,
			Capability,
			&Tier,
		);

		let Methods:Vec<&str> = Protocol
			.methods
			.iter()
			.map(|Each| Each.name.as_str())
			.collect();

		Row.TypeSignature = format!(
			"Protocol<{}>(methods: [{}]; callbacks: [{}])",
			Protocol.shape,
			Methods.join(", "),
			Protocol.provider_callbacks.join(", ")
		);

		Row.Direction = "Bidirectional".to_string();

		Row.Request = Protocol.shape.clone();

		Row.Response = "ExtHostReply".to_string();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Family = "LanguageFeatureProtocol".to_string();

		Row.Source =
			"Mountain::Environment::Language::ReactorProviders::Providers::Protocols"
				.to_string();

		Row.Tests =
			"Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Test.rs"
				.to_string();

		Row.State = State::Lifecycle::Enum::Described;

		Row.Implementation = match Protocol.has_provider_callback() {
			true => State::Implementation::Enum::Bridge,

			false => State::Implementation::Enum::Native,
		};

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1 + Protocol.methods.len() as u32;

		Out.push(Row);
	}

	Out
}

/// Build the canonical universal contract graph over the projected rows.
pub fn Graph_Of(
	Rows:&[SurfaceDescriptor::Struct],
) -> Graph::Graph<Graph::SurfaceNode, Graph::Owns> {
	Graph::Graph { Nodes:Graph::Surface_Nodes(Rows), Edges:Vec::new() }
}

/// Validate the projected rows and their universal contract graph.
pub fn Validate(Catalog:&Catalog::Catalog) -> Result<usize, String> {
	let Projected = Rows(Catalog);

	Validate::Rows(&Projected)?;

	Graph_Of(&Projected).Validate()?;

	Ok(Projected.len())
}

fn Base(
	KindValue:Kind::Enum,

	PatternValue:Pattern::Enum,

	Shape:&str,

	Member:&str,

	Capability:&str,

	Tier:&str,
) -> SurfaceDescriptor::Struct {
	SurfaceDescriptor::Struct {
		ID:Validate::Key(KindValue, Shape, Member),

		Kind:KindValue,

		Pattern:PatternValue,

		Shape:Shape.to_string(),

		Member:Member.to_string(),

		TypeSignature:String::new(),

		Direction:String::new(),

		Request:String::new(),

		Response:String::new(),

		Event:String::new(),

		Stream:String::new(),

		Handle:String::new(),

		Key:String::new(),

		Codec:String::new(),

		Owner:"Mountain".to_string(),

		ReplyPolicy:String::new(),

		EffectPolicy:String::new(),

		Guard:String::new(),

		SessionScope:String::new(),

		Capability:Capability.to_string(),

		Tier:Tier.to_string(),

		Provenance:
			"Mountain.Environment.Language.ReactorProviders.Providers.Catalog@LanguageFeatures/1"
				.to_string(),

		Certificate:"Land.SurfaceDescriptor/1".to_string(),

		Tests:
			"Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Test.rs"
				.to_string(),

		Family:String::new(),

		Source:String::new(),

		State:State::Lifecycle::Enum::Described,

		Implementation:State::Implementation::Enum::Native,

		Verification:State::Verification::Enum::Static,

		Weight:1,
		Tile:String::new(),
		Match:String::new(),
		Provider:"DefaultProvider".to_string(),
		RowState:"Descriptor".to_string(),
	}
}

fn Kind_State(
	Row:&super::Descriptor::Descriptor,
) -> (State::Lifecycle::Enum, State::Implementation::Enum) {
	match (Row.has_invocation(), Row.feature_surface.is_some()) {
		(true, true) => (
			State::Lifecycle::Enum::Described,
			State::Implementation::Enum::Native,
		),

		(true, false) => (
			State::Lifecycle::Enum::Described,
			State::Implementation::Enum::Bridge,
		),

		(false, _) => (
			State::Lifecycle::Enum::Declared,
			State::Implementation::Enum::Missing,
		),
	}
}

fn Tier_Default() -> String {
	crate::Generated_FeatureCore_ServicePlan::Find("LanguageFeatures")
		.map(|Row| Row.TierDefault.to_string())
		.filter(|Value| !Value.is_empty())
		.unwrap_or_else(|| String::from("Mountain"))
}

use Common::Surface::{
	Descriptor as SurfaceDescriptor,
	Graph,
	Kind,
	Pattern,
	State,
	Validate,
};

use super::Catalog::Catalog;

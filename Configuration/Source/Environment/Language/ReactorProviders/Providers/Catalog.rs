//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Catalog: facts-derived provider catalog
//!
//! ## Contract
//!
//! - `Build()` reads the Track registration table, the generated Rest ownership
//!   rows (`MainThreadOwnership::Rows` for the camelCase
//!   `MainThreadLanguageFeaturesShape` wires), the generated generated provider
//!   tables (under `Surface_Generated`), the generated transport manifest and
//!   the embedded Rest registration facts (under `ReactorSchema`) and returns
//!   one sorted descriptor per provider kind, one descriptor per derived
//!   non-`ProviderType` ExtHost protocol and one descriptor per
//!   `register*Provider` API row.
//! - Registration API rows map to a provider kind through normalized wire
//!   tokens first (strip `register` and a trailing `provider`/`support`
//!   case-insensitively after normalization); unmatched rows map to a protocol
//!   descriptor through `Providers::Protocols::Match_Protocol`.
//! - `Current()` builds once per process behind `OnceLock`; `summary()` caches
//!   `Summary::Build(self)` behind `OnceLock`.
//! - The routing plan contains one surface per provider kind, named by its
//!   primary invocation method (or feature surface / first registration wire
//!   when no invocation exists). Kinds with an invocation declare a `Native`
//!   candidate (`reactor-providers:proactor`, `Unverified`) requiring the kind
//!   capability and a `Legacy` fallback (`legacy:language-feature- provider`,
//!   `Unverified`); kinds without an invocation declare no candidate and
//!   resolve as structured gaps.
//! - No provider kind, API key or protocol method is listed by hand: every row
//!   comes from a fact table or generated function. The hand-declared wire
//!   tables are `Providers::Protocols::Provider_Reverse_Request_Wires` and
//!   `Relay_Providers`, and each can only retain a wire the generated facts
//!   already declare (a manifest request, and a reverse request handler not
//!   listed by the generated RPC method table).
//! - The camelCase `MainThreadLanguageFeaturesShape` `$register*` wires come
//!   from the generated Rest ownership rows (`MainThreadOwnership::Rows`). Each
//!   wire is paired with a provider kind by normalized-token and word matching
//!   against the Track registration table, the generated
//!   `Provide_Method`/`ILanguageFeaturesService` facts and the kind label; the
//!   single upstream-named wire with no lexical match is paired with the one
//!   remaining kind that has a generated `provide*`/`prepare*` effect claim. No
//!   camelCase registration wire is listed by hand.
//! - Relay-only provider kinds (for example `FileDecoration`, whose reverse
//!   invocation `$provideFileDecoration` lives on `ExtHostDecorations` and is
//!   not listed by the generated `RPC::METHODS` table) come from
//!   `Relay_Providers`: the invocation is retained only when the generated
//!   transport manifest declares `Reverse/<invocation>/Request` with that
//!   handler wire, the provider kind is parsed from the invocation token
//!   through the `ProviderType` serde name, and the camelCase registration wire
//!   is retained only when a generated `VSCodeAPI` surface lists it. A declared
//!   relay invocation listed by the generated `RPC::METHODS` table is not
//!   treated as relay-only, and a manifest-declared relay invocation is not
//!   reported as `Gap::InvocationNotListedInRPC`.
//! - A kind without an `ILanguageFeaturesService` surface falls back to an
//!   exact normalized-token match against the generated tables
//!   `VSCodeAPI/<namespace>/register*Provider` surface rows (so
//!   `FileDecoration` resolves
//!   `VSCodeAPI/window/registerFileDecorationProvider`); InlineEdit and
//!   MappedEdits have no such surface and stay gaps.
//! - Protocol descriptors are retained when they expose a provider-style
//!   callback, are referenced by a mapped registration API row, or carry a
//!   manifest-declared request wire listed in
//!   `Providers::Protocols::Provider_Reverse_Request_Wires` (the provider
//!   reverse-request senders such as the AI settings-search fan-out, whose
//!   protocol exposes no provider-style callback and no registration API).
//!
//! ## Limits
//!
//! - API rows need `ReactorSchema`; invocation/feature surfaces need
//!   `Surface_Generated`. Missing features contribute zero rows.
//! - Kind enumeration comes from the Track registration table plus the
//!   manifest-validated `Relay_Providers` entries; generated tables alone
//!   cannot enumerate `ProviderType` variants.
//! - Without `Surface_Generated` the relay invocation is still admitted from
//!   the manifest, but the relay kind has no derived feature surface or
//!   generated tables method surface.

use std::sync::OnceLock;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Capability::Capability::Capability;
use Reactor::Capability::CapabilitySet::CapabilitySet;
use Reactor::Capability::Fallback::Fallback;
use Reactor::Capability::Plan::Plan as CapabilityPlan;
use Reactor::Capability::Requirement::Requirement;
use Reactor::Routing::Candidate::Candidate;
use Reactor::Routing::Contract::Contract;
use Reactor::Routing::Endpoint::Endpoint;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Plan::Plan;
use Reactor::Routing::Policy::Policy;
use Reactor::Routing::Route::Route;

use super::{
	APIDescriptor::APIDescriptor,
	Descriptor::Descriptor,
	Gap::Gap,
	ProtocolDescriptor::ProtocolDescriptor,
	Protocols,
	RegistrationWire::RegistrationWire,
	Summary::Summary,
};

/// Relay-level provider invocations and their camelCase registration wires,
/// declared once by the provider handlers themselves. An entry is retained
/// only when the generated transport manifest declares the invocation as a
/// reverse request and the generated RPC table does not list it; under
/// `Surface_Generated` the registration wire must also be listed by a generated
/// `VSCodeAPI` surface.
const Relay_Providers:&[(&str, &str)] = &[(
	crate::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideFileDecoration::INVOCATION_METHOD,

	crate::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideFileDecoration::REGISTRATION_WIRE,
)];

/// Facts-derived provider descriptor catalog.
pub struct Catalog {
	/// Provider kind descriptors sorted by discriminant.
	descriptors: Vec<Descriptor>,

	/// Registration API descriptors sorted by dotted key.
	apis: Vec<APIDescriptor>,

	/// Derived non-`ProviderType` ExtHost protocol descriptors sorted by key.
	protocols: Vec<ProtocolDescriptor>,

	/// generated `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*`
	/// methods.
	generated_invocations: Vec<&'static str>,

	/// generated `MainThreadLanguageFeaturesShape` `$register*` methods.
	generated_registrations: Vec<&'static str>,

	/// Routing plan over provider kind surfaces.
	plan: Plan,

	/// Capability plan assembled from the kind requirements.
	capability_plan: CapabilityPlan,

	/// Capabilities compiled as available (kinds with an invocation surface).
	available: CapabilitySet,

	/// Lazily computed summary.
	summary: OnceLock<Summary>,
}

/// Mutable accumulator for one provider kind while deriving its descriptor.
struct KindBuilder {
	/// Provider kind being accumulated.
	kind: ProviderType::DTOProviderType,

	/// Registration wires grouped under the kind.
	wires: Vec<RegistrationWire>,
}

impl Catalog {
	/// The process-wide catalog, built once on first access.
	pub fn Current() -> &'static Self {
		static CURRENT: OnceLock<Catalog> = OnceLock::new();

		CURRENT.get_or_init(Self::Build)
	}

	/// Build a fresh catalog from the compiled fact tables.
	pub fn Build() -> Self {
		let mut kinds: BBTreeMap<u8, KindBuilder> = BBTreeMap::new();

		for (wire, kind) in Derive_MainThread_Registration() {
			kinds
				.entry(kind as u8)
				.or_insert_with(|| KindBuilder { kind, wires: Vec::new() })
				.wires
				.push(RegistrationWire {
					wire,

					table: "MainThreadLanguageFeaturesShape",

					generated_surface: Registration_Surface(wire),
				});
		}

		for &(wire, kind) in
			crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration::Const
		{

			kinds.entry(kind as u8).or_insert_with(|| KindBuilder {
				kind,

				wires:Vec::new(),
			}).wires.push(RegistrationWire {
				wire,

				table:"LegacyNotification",

				generated_surface:None,
			});
		}

		// Relay-only provider kinds whose invocation lives on a non-
		// `ExtHostLanguageFeaturesShape` proxy (for example `FileDecoration`
		// on `ExtHostDecorations`) and whose registration wire is not in the
		// Track tables. Every row is gated by the generated manifest and
		// the generated RPC table.
		for (kind, wire) in Relay_Kinds() {
			kinds
				.entry(kind as u8)
				.or_insert_with(|| KindBuilder { kind, wires: Vec::new() })
				.wires
				.push(RegistrationWire {
					wire,
					table: "GeneratedProviderSurface",
					generated_surface: None,
				});
		}

		let mut descriptors = Vec::with_capacity(kinds.len());

		for builder in kinds.into_values() {
			descriptors.push(Describe_Kind(builder));
		}

		let all_protocols = Protocols::Build();

		let apis = Collect_APIs(&descriptors, &all_protocols);

		let referenced_protocols: BBTreeSet<String> =
			apis.iter().filter_map(|api| api.protocol.clone()).collect();

		let (generated_invocations, generated_registrations) =
			Generated_Method_Counts();

		let mut requirements = Vec::with_capacity(descriptors.len());

		let mut available = CapabilitySet::new();

		let mut surfaces = Vec::with_capacity(descriptors.len());

		for descriptor in &descriptors {
			let capability = Capability::new(descriptor.capability_id());

			requirements.push(Requirement::new(capability, Fallback::Legacy));

			let surface_name = descriptor
				.primary_invocation
				.or(descriptor.feature_surface)
				.or_else(|| {
					descriptor.registration_wires.first().map(|wire| wire.wire)
				})
				.unwrap_or("reactor-providers:unknown");

			let mut candidates = Vec::new();

			if descriptor.has_invocation() {
				available.insert(capability);

				candidates.push(
					Candidate::new(
						Route::Native,
						"reactor-providers:proactor",
						Fidelity::Unverified,
					)
					.requiring(capability),
				);

				candidates.push(Candidate::new(
					Route::Legacy,
					"legacy:language-feature-provider",
					Fidelity::Unverified,
				));
			}

			surfaces.push(
				Endpoint::new(
					surface_name,
					"LanguageFeatureProvider",
					Contract::Request(),
					candidates,
				)
				.requiring(Fidelity::Unverified),
			);
		}

		let plan = Plan::new(surfaces);

		let capability_plan =
			CapabilityPlan::assemble(&requirements, &available);

		Self {
			descriptors,

			apis,

			protocols: {
				let Eliminated: Vec<ProtocolDescriptor> = all_protocols
					.into_iter()
					.filter(|protocol| {
						// `ExtHostLanguageFeatures` is catalogued as the
						// provider kind descriptors above, not as a second
						// protocol descriptor.
						protocol.key != "ExtHostLanguageFeatures"
							&& (protocol.has_provider_callback()
								|| referenced_protocols.contains(&protocol.key)
								|| Protocols::Serves_Provider_Request(protocol))
					})
					.collect();

				Eliminated
			},

			generated_invocations,

			generated_registrations,

			plan,

			capability_plan,

			available,

			summary: OnceLock::new(),
		}
	}

	/// Provider kind descriptors sorted by discriminant.
	pub fn descriptors(&self) -> &[Descriptor] { &self.descriptors }

	/// Look up one provider kind descriptor.
	pub fn descriptor(
		&self,

		kind: ProviderType::DTOProviderType,
	) -> Option<&Descriptor> {
		self.descriptors.iter().find(|descriptor| descriptor.kind == kind)
	}

	/// Registration API descriptors sorted by dotted key.
	pub fn apis(&self) -> &[APIDescriptor] { &self.apis }

	/// Derived non-`ProviderType` ExtHost protocol descriptors sorted by key.
	pub fn protocols(&self) -> &[ProtocolDescriptor] { &self.protocols }

	/// Look up one protocol descriptor by its proxy target key.
	pub fn protocol(&self, key: &str) -> Option<&ProtocolDescriptor> {
		self.protocols.iter().find(|protocol| protocol.key == key)
	}

	/// Look up one registration API descriptor by exact dotted key.
	pub fn api(&self, key: &str) -> Option<&APIDescriptor> {
		self.apis.iter().find(|api| api.key == key)
	}

	/// generated `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*`
	/// methods.
	pub fn generated_invocations(&self) -> &[&'static str] {
		&self.generated_invocations
	}

	/// generated `MainThreadLanguageFeaturesShape` `$register*` methods.
	pub fn generated_registrations(&self) -> &[&'static str] {
		&self.generated_registrations
	}

	/// Routing plan over provider kind surfaces.
	pub fn plan(&self) -> &Plan { &self.plan }

	/// Capability plan assembled from provider kind requirements.
	pub fn capability_plan(&self) -> &CapabilityPlan { &self.capability_plan }

	/// Capabilities compiled as available for the provider plan.
	pub fn available(&self) -> &CapabilitySet { &self.available }

	/// Cached summary over this catalog.
	pub fn summary(&self) -> &Summary {
		self.summary.get_or_init(|| Summary::Build(self))
	}

	/// Resolve one provider surface under `policy` against compiled
	/// availability.
	pub fn resolve(
		&self,

		surface: &str,

		policy: &Policy,
	) -> Reactor::Routing::Decision::Decision {
		self.plan.resolve(surface, &self.available, policy)
	}
}

/// Enrich one provider kind builder into a descriptor.
fn Describe_Kind(builder: KindBuilder) -> Descriptor {
	let kind = builder.kind;

	let label = format!("{kind:?}");

	let mut gaps = Vec::new();

	let mut invocation_methods: Vec<&'static str> = Vec::new();

	#[cfg(feature = "Surface_Generated")]
	{
		if let Some(method) = crate::Generated::Provide_Method(kind) {
			invocation_methods.push(method);
		} else {
			// Hierarchy kinds have direction-specific `$provide*`/`$prepare*`
			// methods and no single `Provide_Method` row; derive them from the
			// generated ExtHostLanguageFeaturesShape method table.
			let token = Normalize(&label);

			for row in crate::Generated::RPC::METHODS {
				if row.Shape != "ExtHostLanguageFeaturesShape" {
					continue;
				}

				if !row.Method.starts_with("$provide")
					&& !row.Method.starts_with("$prepare")
				{
					continue;
				}

				if Normalize(row.Method).contains(token.as_str()) {
					invocation_methods.push(row.Method);
				}
			}

			invocation_methods.sort_by_key(|method| {
				(!method.starts_with("$provide"), *method)
			});

			invocation_methods.dedup();
		}
	}

	if invocation_methods.is_empty() {
		// Relay-only kinds have no `Provide_Method` or
		// `ExtHostLanguageFeaturesShape` row; derive their invocation from the
		// manifest-declared `Relay_Providers` wire whose token names the kind.
		let token = Normalize(&label);

		for &(wire, _) in Relay_Providers {
			if !Relay_Invocation_Is_Declared(wire) {
				continue;
			}

			if Normalize(wire).contains(token.as_str()) {
				invocation_methods.push(wire);
			}
		}

		invocation_methods
			.sort_by_key(|method| (!method.starts_with("$provide"), *method));

		invocation_methods.dedup();
	}

	let primary_invocation = invocation_methods.first().copied();

	if primary_invocation.is_none() {
		gaps.push(Gap::ProviderKindWithoutInvocation { kind: label.clone() });
	}

	let mut generated_invocations = Vec::new();

	for method in &invocation_methods {
		match Invocation_Surface(method) {
			Some(surface) => generated_invocations.push(surface),

			None => {
				// A manifest-declared relay invocation is listed by the
				// generated transport manifest rather than the generated
				// `ExtHostLanguageFeaturesShape` table, so it is not a gap.
				if Relay_Providers
					.iter()
					.any(|(declared, _)| *declared == *method)
					&& Relay_Invocation_Is_Declared(method)
				{
					continue;
				}

				gaps.push(Gap::InvocationNotListedInRPC {
					kind: label.clone(),

					method: (*method).to_string(),
				});
			},
		}
	}

	for wire in &builder.wires {
		if wire.table == "MainThreadLanguageFeaturesShape"
			&& wire.generated_surface.is_none()
		{
			gaps.push(Gap::RegistrationWireNotListedInRPC {
				kind: label.clone(),

				wire: wire.wire.to_string(),
			});
		}
	}

	let feature_surface = Feature_Surface(kind);

	let api_key = feature_surface
		.and_then(|surface| surface.strip_prefix("VSCodeAPI/"))
		.map(|surface| surface.replacen('/', ".", 1));

	let schema_present = api_key.as_deref().is_some_and(Schema_Has);

	if feature_surface.is_none() {
		gaps.push(Gap::ProviderKindWithoutFeatureSurface {
			kind: label.clone(),
		});
	} else if let Some(surface) = feature_surface {
		if !schema_present {
			gaps.push(Gap::FeatureSurfaceNotInSchema {
				kind: label.clone(),

				surface: surface.to_string(),
			});
		}
	}

	Descriptor {
		kind,

		label,

		registration_wires: builder.wires,

		invocation_methods,

		primary_invocation,

		generated_invocations,

		feature_surface,

		api_key,

		schema_present,

		gaps,
	}
}

/// Derive registration API descriptors from the typed Rest projections.
#[cfg(feature = "ReactorSchema")]
fn Collect_APIs(
	descriptors: &[Descriptor],

	protocols: &[ProtocolDescriptor],
) -> Vec<APIDescriptor> {
	use crate::{Generated_Fact_VSCodeAPI, Generated_Fact_VSCodeDts};

	let mut rows: BBTreeMap<String, (String, String, String)> =
		BBTreeMap::new();

	for row in Generated_Fact_VSCodeAPI::Rows {
		let key = row.Key;

		let Some((namespace, name)) = Registration_API(key) else {
			continue;
		};

		let entry =
			(namespace.to_string(), name.to_string(), "vscode-api".to_string());

		rows.entry(key.to_string()).or_insert(entry);
	}

	for entry in Generated_Fact_VSCodeDts::Surface {
		let namespace = entry.Namespace;

		let name = entry.Name;

		if !Is_Registration_Name(name) {
			continue;
		}

		rows.entry(format!("{namespace}.{name}")).or_insert((
			namespace.to_string(),
			name.to_string(),
			"vscode-dts".to_string(),
		));
	}

	rows.into_iter()
		.map(|(key, (namespace, name, source))| {
			let provider_kind = Match_Kind(&name, descriptors);

			let protocol = if provider_kind.is_none() {
				Protocols::Match_Protocol(&name, protocols)
			} else {
				None
			};

			let kind_descriptor = provider_kind.and_then(|kind| {
				descriptors.iter().find(|descriptor| descriptor.kind == kind)
			});

			let feature_surface = kind_descriptor
				.and_then(|descriptor| descriptor.feature_surface);

			let schema_present = Schema_Has(&key);

			let generated_surface = Generated_Surface(&namespace, &name);

			let mut gaps = Vec::new();

			if provider_kind.is_none() && protocol.is_none() {
				gaps.push(Gap::APIWithoutProviderKind { api: key.clone() });
			}

			APIDescriptor {
				key,

				namespace,

				name,

				source,

				provider_kind,

				protocol,

				feature_surface,

				invocation_method: kind_descriptor
					.and_then(|descriptor| descriptor.primary_invocation),

				generated_surface,

				schema_present,

				gaps,
			}
		})
		.collect()
}

/// Without the `ReactorSchema` feature the embedded Rest facts are not
/// compiled, so no registration API rows are derived.
#[cfg(not(feature = "ReactorSchema"))]
fn Collect_APIs(
	_descriptors: &[Descriptor],

	_protocols: &[ProtocolDescriptor],
) -> Vec<APIDescriptor> {
	Vec::new()
}

/// Split a dotted API key into namespace and member when the member is a
/// `register*Provider` name.
#[cfg(feature = "ReactorSchema")]
fn Registration_API(key: &str) -> Option<(&str, &str)> {
	let (namespace, name) = key.split_once('.')?;

	if !Is_Registration_Name(name) {
		return None;
	}

	Some((namespace, name))
}

/// Whether `name` is a `register*Provider` member.
#[cfg(feature = "ReactorSchema")]
fn Is_Registration_Name(name: &str) -> bool {
	name.starts_with("register")
		&& name.ends_with("Provider")
		&& name.len() > "registerProvider".len()
}

/// Match an API member name to a provider kind through normalized
/// registration wire tokens.
#[cfg(feature = "ReactorSchema")]
fn Match_Kind(
	name: &str,

	descriptors: &[Descriptor],
) -> Option<ProviderType::DTOProviderType> {
	let stripped = name.strip_prefix("register").unwrap_or(name);

	let candidate =
		Normalize(stripped.strip_suffix("Provider").unwrap_or(stripped));

	if candidate.len() < 4 {
		return None;
	}

	let mut best: Option<(usize, ProviderType::DTOProviderType)> = None;

	for descriptor in descriptors {
		for wire in &descriptor.registration_wires {
			let token = Wire_Token(wire.wire);

			if token.len() < 4 {
				continue;
			}

			if !(candidate == token
				|| candidate.starts_with(&token)
				|| token.starts_with(&candidate))
			{
				continue;
			}

			let better =
				best.map(|(score, _)| token.len() > score).unwrap_or(true);

			if better {
				best = Some((token.len(), descriptor.kind));
			}
		}
	}

	best.map(|(_, kind)| kind)
}

/// Normalize a registration wire to its provider token: lowercase
/// alphanumerics only, then strip a leading `register` and a trailing
/// `provider`/`support` (both spellings occur in camelCase and snake_case
/// wires).
fn Wire_Token(wire: &str) -> String {
	let normalized = Normalize(wire);

	let stripped = normalized.strip_prefix("register").unwrap_or(&normalized);

	stripped
		.strip_suffix("provider")
		.or_else(|| stripped.strip_suffix("support"))
		.unwrap_or(stripped)
		.to_string()
}

/// CamelCase `MainThreadLanguageFeaturesShape` registration wires and their
/// provider kinds. The wire set is read from the generated Rest ownership rows
/// (`MainThreadOwnership::Rows`), the candidate kinds from the Track
/// registration table, and each wire's kind is matched through the generated
/// generated facts (`Provide_Method`, `ILanguageFeaturesService` surfaces) plus
/// the kind label and legacy wire tokens. No camelCase wire is listed by hand.
fn Derive_MainThread_Registration()
-> Vec<(&'static str, ProviderType::DTOProviderType)> {
	let mut kinds: Vec<ProviderType::DTOProviderType> = Vec::new();

	for &(_, kind) in
		crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration::Const
	{
		if !kinds.contains(&kind) {
			kinds.push(kind);
		}
	}

	let mut wires: Vec<&'static str> = Vec::new();

	for Row in crate::MainThreadOwnership::Rows() {
		if Row.Body.Shape != "MainThreadLanguageFeaturesShape" {
			continue;
		}

		let Some(wire) = Row.Body.Member.strip_prefix('$') else {
			continue;
		};

		if wire.starts_with("register") {
			wires.push(wire);
		}
	}

	let mut assigned: Vec<Option<ProviderType::DTOProviderType>> =
		wires.iter().map(|wire| Match_MainThread_Wire(wire, &kinds)).collect();

	let matched: Vec<ProviderType::DTOProviderType> =
		assigned.iter().flatten().copied().collect();

	let unmatched: Vec<usize> = assigned
		.iter()
		.enumerate()
		.filter_map(|(index, kind)| kind.is_none().then_some(index))
		.collect();

	let remaining: Vec<ProviderType::DTOProviderType> = kinds
		.iter()
		.copied()
		.filter(|kind| {
			!matched.contains(kind) && Kind_Has_Provide_Method(*kind)
		})
		.collect();

	if unmatched.len() == 1 && remaining.len() == 1 {
		assigned[unmatched[0]] = Some(remaining[0]);
	}

	wires
		.into_iter()
		.zip(assigned)
		.filter_map(|(wire, kind)| kind.map(|kind| (wire, kind)))
		.collect()
}

/// Match one camelCase registration wire to a provider kind through normalized
/// tokens and word sets; returns `None` when no kind or more than one kind
/// wins the best score.
fn Match_MainThread_Wire(
	wire: &str,

	kinds: &[ProviderType::DTOProviderType],
) -> Option<ProviderType::DTOProviderType> {
	let token = Wire_Token(wire);

	if token.is_empty() {
		return None;
	}

	let wire_words = Wire_Words(wire);

	let mut best: Option<(u32, ProviderType::DTOProviderType)> = None;

	let mut ambiguous = false;

	for &kind in kinds {
		for candidate in Kind_Tokens(kind) {
			let Some(score) = Match_Score(&token, &candidate) else {
				continue;
			};

			Record_Best(&mut best, &mut ambiguous, score, kind);
		}

		if let Some(score) =
			Word_Score(&wire_words, &Words(&format!("{kind:?}")))
		{
			Record_Best(&mut best, &mut ambiguous, score, kind);
		}
	}

	if ambiguous {
		return None;
	}

	best.map(|(_, kind)| kind)
}

/// Keep the highest-scoring kind; a tie between two different kinds marks the
/// match ambiguous.
fn Record_Best(
	best: &mut Option<(u32, ProviderType::DTOProviderType)>,

	ambiguous: &mut bool,

	score: u32,

	kind: ProviderType::DTOProviderType,
) {
	match best {
		None => *best = Some((score, kind)),

		Some((current, current_kind)) => {
			if score > *current {
				*best = Some((score, kind));

				*ambiguous = false;
			} else if score == *current && *current_kind != kind {
				*ambiguous = true;
			}
		},
	}
}

/// Normalized tokens that identify one provider kind: its label, its legacy
/// registration wire token, and under `Surface_Generated` its generated
/// `Provide_Method` and feature-surface member.
fn Kind_Tokens(kind: ProviderType::DTOProviderType) -> Vec<String> {
	let mut tokens: Vec<String> = Vec::new();

	tokens.push(Normalize(&format!("{kind:?}")));

	if let Some(wire) = Legacy_Wire(kind) {
		tokens.push(Wire_Token(wire));
	}

	#[cfg(feature = "Surface_Generated")]
	{
		if let Some(method) = crate::Generated::Provide_Method(kind) {
			let method = method.trim_start_matches('$');

			if let Some(rest) = method
				.strip_prefix("provide")
				.or_else(|| method.strip_prefix("prepare"))
			{
				tokens.push(Normalize(rest));
			}
		}

		if let Some(surface) = Feature_Surface(kind) {
			if let Some(member) = surface.rsplit('/').next() {
				let member = member.strip_prefix("register").unwrap_or(member);

				let member = member.strip_suffix("Provider").unwrap_or(member);

				tokens.push(Normalize(member));
			}
		}
	}

	tokens.retain(|token| token.len() >= 3);

	tokens.sort();

	tokens.dedup();

	tokens
}

/// Legacy snake-case registration wire for one provider kind.
fn Legacy_Wire(kind: ProviderType::DTOProviderType) -> Option<&'static str> {
	crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration::Const
		.iter()
		.find_map(|&(wire, candidate)| (candidate == kind).then_some(wire))
}

/// Whether the generated Rest effect claims declare a `provide*`/`prepare*`
/// MainThread method for the provider kind. Used only to pair the one
/// upstream-named registration wire whose token shares no substring with its
/// kind label or generated provide method.
fn Kind_Has_Provide_Method(kind: ProviderType::DTOProviderType) -> bool {
	let token = Normalize(&format!("{kind:?}"));

	crate::EffectClaims::All().iter().any(|&Row| {
		let (method, _) = crate::EffectClaims::Method_Of(Row);

		crate::EffectClaims::Domain_Of(Row) == "MainThread"
			&& (method.starts_with("provide") || method.starts_with("prepare"))
			&& Normalize(method).contains(token.as_str())
	})
}

/// Token match score: exact beats prefix, prefix beats containment.
fn Match_Score(token: &str, candidate: &str) -> Option<u32> {
	if token == candidate {
		return Some(1000 + candidate.len() as u32);
	}

	if token.starts_with(candidate) {
		return Some(500 + candidate.len() as u32);
	}

	if candidate.starts_with(token) {
		return Some(500 + token.len() as u32);
	}

	if candidate.len() >= 4 && token.contains(candidate) {
		return Some(100 + candidate.len() as u32);
	}

	if token.len() >= 4 && candidate.contains(token) {
		return Some(100 + token.len() as u32);
	}

	None
}

/// Word-set match score: a kind whose words are all in the wire scores above a
/// wire whose words are all in the kind.
fn Word_Score(wire_words: &[String], kind_words: &[String]) -> Option<u32> {
	if wire_words.is_empty() || kind_words.is_empty() {
		return None;
	}

	let kind_subset = kind_words.iter().all(|word| wire_words.contains(word));

	if !kind_subset && !wire_words.iter().all(|word| kind_words.contains(word))
	{
		return None;
	}

	let overlap =
		kind_words.iter().filter(|word| wire_words.contains(word)).count()
			as u32;

	if kind_subset {
		Some(300 + overlap * 10 + kind_words.len() as u32)
	} else {
		Some(200 + overlap * 10 + wire_words.len() as u32)
	}
}

/// Lowercase words of a camelCase, PascalCase or snake_case identifier.
fn Words(text: &str) -> Vec<String> {
	let mut words = Vec::new();

	let mut current = String::new();

	for character in text.chars() {
		if matches!(character, '_' | '-' | '$' | ' ') {
			if !current.is_empty() {
				words.push(current.to_ascii_lowercase());

				current.clear();
			}
		} else if character.is_ascii_uppercase() && !current.is_empty() {
			words.push(current.to_ascii_lowercase());

			current.clear();

			current.push(character);
		} else {
			current.push(character);
		}
	}

	if !current.is_empty() {
		words.push(current.to_ascii_lowercase());
	}

	words
}

/// Words of a registration wire without its leading `register` and trailing
/// `provider`/`support`.
fn Wire_Words(wire: &str) -> Vec<String> {
	let mut words = Words(wire);

	if words.first().is_some_and(|word| word == "register") {
		words.remove(0);
	}

	if words.last().is_some_and(|word| word == "provider" || word == "support")
	{
		words.pop();
	}

	words
}

/// Lowercase ASCII alphanumerics of `text`, dropping every other character.
pub(crate) fn Normalize(text: &str) -> String {
	text.chars()
		.filter(|character| character.is_ascii_alphanumeric())
		.map(|character| character.to_ascii_lowercase())
		.collect()
}

/// Provider kinds and camelCase registration wires derived from the
/// manifest-declared relay invocations in `Relay_Providers`.
fn Relay_Kinds() -> Vec<(ProviderType::DTOProviderType, &'static str)> {
	let mut kinds = Vec::new();

	for &(wire, registration_wire) in Relay_Providers {
		if !Relay_Invocation_Is_Declared(wire) {
			continue;
		}

		let Some(token) = wire
			.strip_prefix("$provide")
			.or_else(|| wire.strip_prefix("$prepare"))
		else {
			continue;
		};

		let Ok(kind) = serde_json::from_str::<ProviderType::DTOProviderType>(
			&format!("\"{token}\""),
		) else {
			continue;
		};

		if Relay_Registration_Wire_Is_Declared(registration_wire) {
			kinds.push((kind, registration_wire));
		}
	}

	kinds
}

/// Whether the generated transport manifest declares `wire` as a reverse
/// request handler and, under `Surface_Generated`, no Generated RPC method row
/// lists it (so the wire is a relay-level invocation rather than a generated
/// RPC `ExtHostLanguageFeaturesShape` method).
fn Relay_Invocation_Is_Declared(wire: &str) -> bool {
	let expected = format!("Reverse/{wire}/Request");

	if !crate::Generated_Transport::Entries()
		.iter()
		.any(|entry| entry.ID == expected && entry.Handler.Wire == wire)
	{
		return false;
	}

	#[cfg(feature = "Surface_Generated")]
	{
		!crate::Generated::RPC::METHODS.iter().any(|row| row.Method == wire)
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		true
	}
}

/// Whether a generated `VSCodeAPI/<namespace>/<registration_wire>` surface
/// lists the relay kind's camelCase registration wire.
fn Relay_Registration_Wire_Is_Declared(wire: &str) -> bool {
	#[cfg(feature = "Surface_Generated")]
	{
		crate::Surface::Projection::Surfaces::Rows().iter().any(|row| {
			row.Body
				.Member
				.strip_prefix("VSCodeAPI/")
				.and_then(|rest| rest.split_once('/'))
				.is_some_and(|(_, member)| member == wire)
		})
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = wire;

		true
	}
}

/// Generated feature tile surface for a provider kind, when compiled: the
/// `ILanguageFeaturesService` map first, then an exact normalized-token match
/// against the generated `VSCodeAPI/<namespace>/register*Provider` surface rows
/// for kinds the map omits (CallHierarchy, TypeHierarchy, WorkspaceSymbol,
/// FileDecoration).
fn Feature_Surface(
	kind: ProviderType::DTOProviderType,
) -> Option<&'static str> {
	#[cfg(feature = "Surface_Generated")]
	{
		if let Some(surface) = crate::Generated::ILanguageFeaturesService(kind)
		{
			return Some(surface);
		}

		let token = Normalize(&format!("{kind:?}"));

		for &row in crate::Surface::Projection::Surfaces::Rows() {
			let surface = row.Body.Member.as_str();

			let Some(rest) = surface.strip_prefix("VSCodeAPI/") else {
				continue;
			};

			let Some((_, member)) = rest.split_once("/register") else {
				continue;
			};

			let Some(member) = member.strip_suffix("Provider") else {
				continue;
			};

			if Normalize(member) == token {
				return Some(surface);
			}
		}

		None
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = kind;

		None
	}
}

/// Exact generated `VSCodeAPI/<namespace>/<member>` surface row for one API,
/// when the generated `Surfaces` table lists it.
fn Generated_Surface(namespace: &str, name: &str) -> Option<&'static str> {
	#[cfg(feature = "Surface_Generated")]
	{
		let surface = format!("VSCodeAPI/{namespace}/{name}");

		crate::Surface::Projection::Surfaces::Rows()
			.iter()
			.copied()
			.find(|row| row.Body.Member == surface.as_str())
			.map(|row| row.Body.Member.as_str())
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = (namespace, name);

		None
	}
}

/// Exact generated `ExtHostLanguageFeaturesShape` method surface for an
/// invocation method, when listed. Relay-only invocations are admitted from
/// the generated transport manifest instead (see
/// `Relay_Invocation_Is_Declared`).
fn Invocation_Surface(method: &str) -> Option<String> {
	#[cfg(feature = "Surface_Generated")]
	{
		let surface =
			format!("ExtHostRPC/ExtHostLanguageFeaturesShape/{method}");

		crate::Generated::RPC::Method_Known(&surface).then_some(surface)
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = method;

		None
	}
}

/// Exact generated method surface for a camelCase registration wire, when
/// listed.
fn Registration_Surface(wire: &str) -> Option<String> {
	#[cfg(feature = "Surface_Generated")]
	{
		let surface =
			format!("ExtHostRPC/MainThreadLanguageFeaturesShape/${wire}");

		crate::Generated::RPC::Method_Known(&surface).then_some(surface)
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = wire;

		None
	}
}

/// Generated invocation and registration method counts from the RPC
/// method table.
fn Generated_Method_Counts() -> (Vec<&'static str>, Vec<&'static str>) {
	#[cfg(feature = "Surface_Generated")]
	{
		let mut invocations = Vec::new();

		let mut registrations = Vec::new();

		for row in crate::Generated::RPC::METHODS {
			if row.Shape == "ExtHostLanguageFeaturesShape"
				&& (row.Method.starts_with("$provide")
					|| row.Method.starts_with("$prepare"))
			{
				invocations.push(row.Method);
			}

			if row.Shape == "MainThreadLanguageFeaturesShape"
				&& row.Method.starts_with("$register")
			{
				registrations.push(row.Method);
			}
		}

		invocations.sort_unstable();

		invocations.dedup();

		registrations.sort_unstable();

		registrations.dedup();

		(invocations, registrations)
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		(Vec::new(), Vec::new())
	}
}

/// Whether the canonical schema plane holds a descriptor for `key`.
fn Schema_Has(key: &str) -> bool {
	#[cfg(feature = "ReactorSchema")]
	{
		crate::IPC::ReactorSchema::Canonical::Canonical::find(key).is_some()
	}

	#[cfg(not(feature = "ReactorSchema"))]
	{
		let _ = key;

		false
	}
}
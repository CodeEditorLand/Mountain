//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Catalog: facts-derived provider catalog
//!
//! ## Contract
//!
//! - `Build()` reads the Track registration tables, the generated Water
//!   provider tables (under `Water_Generated`) and the embedded Rest
//!   registration facts (under `ReactorSchema`) and returns one sorted
//!   descriptor per provider kind, one descriptor per derived non-
//!   `ProviderType` ExtHost protocol and one descriptor per `register*Provider`
//!   API row.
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
//!   comes from a fact table or generated function. The only hand-declared wire
//!   table is `Providers::Protocols::Provider_Reverse_Request_Wires`, which can
//!   only retain a wire already derived as a manifest request.
//! - A kind without an `ILanguageFeaturesService` surface falls back to an
//!   exact normalized-token match against Water `VSCodeAPI/languages/
//!   register*Provider` surface rows; InlineEdit and MappedEdits have no such
//!   Water surface and stay gaps.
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
//!   `Water_Generated`. Missing features contribute zero rows.
//! - Kind enumeration comes from the Track registration tables; generated
//!   tables alone cannot enumerate `ProviderType` variants.

use std::{collections::BTreeMap, sync::OnceLock};

use Common::LanguageFeature::DTO::ProviderType;

use Reactor::{
	Capability::{
		Capability,
		CapabilitySet,
		Fallback,
		Plan as CapabilityPlan,
		Requirement,
	},
	Routing::{Candidate, Contract, Fidelity, Plan, Policy, Route, Surface},
};

use super::{
	ApiDescriptor::ApiDescriptor,
	Descriptor::Descriptor,
	Gap::Gap,
	ProtocolDescriptor::ProtocolDescriptor,
	Protocols,
	RegistrationWire::RegistrationWire,
	Summary::Summary,
};

/// Facts-derived provider descriptor catalog.
pub struct Catalog {

	/// Provider kind descriptors sorted by discriminant.
	descriptors:Vec<Descriptor>,

	/// Registration API descriptors sorted by dotted key.
	apis:Vec<ApiDescriptor>,

	/// Derived non-`ProviderType` ExtHost protocol descriptors sorted by key.
	protocols:Vec<ProtocolDescriptor>,

	/// Water `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*` methods.
	water_invocations:Vec<&'static str>,

	/// Water `MainThreadLanguageFeaturesShape` `$register*` methods.
	water_registrations:Vec<&'static str>,

	/// Routing plan over provider kind surfaces.
	plan:Plan,

	/// Capability plan assembled from the kind requirements.
	capability_plan:CapabilityPlan,

	/// Capabilities compiled as available (kinds with an invocation surface).
	available:CapabilitySet,

	/// Lazily computed summary.
	summary:OnceLock<Summary>,
}

/// Mutable accumulator for one provider kind while deriving its descriptor.
struct KindBuilder {

	/// Provider kind being accumulated.
	kind:ProviderType::Enum,

	/// Registration wires grouped under the kind.
	wires:Vec<RegistrationWire>,
}

impl Catalog {

	/// The process-wide catalog, built once on first access.
	pub fn Current() -> &'static Self {
		static CURRENT:OnceLock<Catalog> = OnceLock::new();

		CURRENT.get_or_init(Self::Build)
	}

	/// Build a fresh catalog from the compiled fact tables.
	pub fn Build() -> Self {
		let mut kinds:BTreeMap<u8, KindBuilder> = BTreeMap::new();

		for &(wire, kind) in
			crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::MainRegistration::Const
		{
			let builder = kinds.entry(kind as u8).or_insert_with(|| KindBuilder {
				kind,

				wires:Vec::new(),
			});

			builder.wires.push(RegistrationWire {
				wire,

				table:"MainThreadLanguageFeaturesShape",

				water_surface:Water_Registration_Surface(wire),
			});
		}

		for &(wire, kind) in
			crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration::Const
		{
			let builder = kinds.entry(kind as u8).or_insert_with(|| KindBuilder {
				kind,

				wires:Vec::new(),
			});

			builder.wires.push(RegistrationWire {
				wire,

				table:"LegacyNotification",

				water_surface:None,
			});
		}

		let mut descriptors = Vec::with_capacity(kinds.len());

		for builder in kinds.into_values() {
			descriptors.push(Describe_Kind(builder));
		}

		let all_protocols = Protocols::Build();

		let apis = Collect_Apis(&descriptors, &all_protocols);

		let referenced_protocols:std::collections::BTreeSet<String> =
			apis.iter().filter_map(|api| api.protocol.clone()).collect();

		let protocols:Vec<ProtocolDescriptor> = all_protocols
			.into_iter()
			.filter(|protocol| {
				// `ExtHostLanguageFeatures` is catalogued as the 37
				// `ProviderType` kind descriptors above, not as a second
				// protocol descriptor.
				protocol.key != "ExtHostLanguageFeatures"
					&& (protocol.has_provider_callback()
						|| referenced_protocols.contains(&protocol.key)
						|| Protocols::Serves_Provider_Request(protocol))
			})
			.collect();

		let (water_invocations, water_registrations) = Water_Counts();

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
				Surface::new(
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

			protocols,

			water_invocations,

			water_registrations,

			plan,

			capability_plan,

			available,

			summary:OnceLock::new(),
		}
	}

	/// Provider kind descriptors sorted by discriminant.
	pub fn descriptors(&self) -> &[Descriptor] { &self.descriptors }

	/// Look up one provider kind descriptor.
	pub fn descriptor(&self, kind:ProviderType::Enum) -> Option<&Descriptor> {
		self.descriptors.iter().find(|descriptor| descriptor.kind == kind)
	}

	/// Registration API descriptors sorted by dotted key.
	pub fn apis(&self) -> &[ApiDescriptor] { &self.apis }

	/// Derived non-`ProviderType` ExtHost protocol descriptors sorted by key.
	pub fn protocols(&self) -> &[ProtocolDescriptor] { &self.protocols }

	/// Look up one protocol descriptor by its proxy target key.
	pub fn protocol(&self, key:&str) -> Option<&ProtocolDescriptor> {
		self.protocols.iter().find(|protocol| protocol.key == key)
	}

	/// Look up one registration API descriptor by exact dotted key.
	pub fn api(&self, key:&str) -> Option<&ApiDescriptor> {
		self.apis.iter().find(|api| api.key == key)
	}

	/// Water `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*` methods.
	pub fn water_invocations(&self) -> &[&'static str] {
		&self.water_invocations
	}

	/// Water `MainThreadLanguageFeaturesShape` `$register*` methods.
	pub fn water_registrations(&self) -> &[&'static str] {
		&self.water_registrations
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

		surface:&str,

		policy:&Policy,
	) -> Reactor::Routing::Decision {
		self.plan.resolve(surface, &self.available, policy)
	}
}

/// Enrich one provider kind builder into a descriptor.
fn Describe_Kind(builder:KindBuilder) -> Descriptor {

	let kind = builder.kind;

	let label = format!("{kind:?}");

	let mut gaps = Vec::new();

	let mut invocation_methods:Vec<&'static str> = Vec::new();

	#[cfg(feature = "Water_Generated")]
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

	let primary_invocation = invocation_methods.first().copied();

	if primary_invocation.is_none() {
		gaps.push(Gap::ProviderKindWithoutInvocation { kind:label.clone() });
	}

	let mut water_invocations = Vec::new();

	for method in &invocation_methods {
		let listed = Water_Invocation_Surface(method);

		match listed {
			Some(surface) => water_invocations.push(surface),

			None => {
				gaps.push(Gap::InvocationNotListedInWater {
					kind:label.clone(),

					method:(*method).to_string(),
				});
			},
		}
	}

	for wire in &builder.wires {
		if wire.table == "MainThreadLanguageFeaturesShape"
			&& wire.water_surface.is_none()

		{
			gaps.push(Gap::RegistrationWireNotListedInWater {
				kind:label.clone(),

				wire:wire.wire.to_string(),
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
			kind:label.clone(),
		});
	} else if let Some(surface) = feature_surface {
		if !schema_present {
			gaps.push(Gap::FeatureSurfaceNotInSchema {
				kind:label.clone(),

				surface:surface.to_string(),
			});
		}
	}

	Descriptor {
		kind,

		label,

		registration_wires:builder.wires,

		invocation_methods,

		primary_invocation,

		water_invocations,

		feature_surface,

		api_key,

		schema_present,

		gaps,
	}
}

/// Derive registration API descriptors from the embedded Rest facts.
#[cfg(feature = "ReactorSchema")]
fn Collect_Apis(
	descriptors:&[Descriptor],

	protocols:&[ProtocolDescriptor],
) -> Vec<ApiDescriptor> {

	use crate::IPC::ReactorSchema::Facts;

	let mut rows:BTreeMap<String, (String, String, String)> = BTreeMap::new();

	for row in Facts::Rows(Facts::VSCODE_API) {
		let key = Facts::Text(&row, "Key");

		let Some((namespace, name)) = Registration_Api(&key) else {
			continue;
		};

		let entry = (
			namespace.to_string(),

			name.to_string(),

			"vscode-api.json".to_string(),
		);

		rows.entry(key).or_insert(entry);
	}

	if let Ok(document) =
		serde_json::from_str::<serde_json::Value>(Facts::VSCODE_DTS)

	{
		if let Some(surface) =
			document.get("surface").and_then(serde_json::Value::as_array)

		{
			for pair in surface {
				let Some(pair) = pair.as_array() else {
					continue;
				};

				let Some(namespace) =
					pair.first().and_then(serde_json::Value::as_str)

				else {
					continue;
				};

				let Some(name) =
					pair.get(1).and_then(serde_json::Value::as_str)

				else {
					continue;
				};

				if !Is_Registration_Name(name) {
					continue;
				}

				let key = format!("{namespace}.{name}");

				rows.entry(key).or_insert((
					namespace.to_string(),

					name.to_string(),

					"vscode-dts.json".to_string(),
				));
			}
		}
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

			let invocation_method = kind_descriptor
				.and_then(|descriptor| descriptor.primary_invocation);

			let schema_present = Schema_Has(&key);

			let water_surface = Water_Surface(&namespace, &name);

			let mut gaps = Vec::new();

			if provider_kind.is_none() && protocol.is_none() {
				gaps.push(Gap::ApiWithoutProviderKind { api:key.clone() });
			}

			ApiDescriptor {
				key,

				namespace,

				name,

				source,

				provider_kind,

				protocol,

				feature_surface,

				invocation_method,

				water_surface,

				schema_present,

				gaps,
			}
		})
		.collect()
}

/// Without the `ReactorSchema` feature the embedded Rest facts are not
/// compiled, so no registration API rows are derived.
#[cfg(not(feature = "ReactorSchema"))]
fn Collect_Apis(
	_descriptors:&[Descriptor],

	_protocols:&[ProtocolDescriptor],
) -> Vec<ApiDescriptor> {

	Vec::new()
}

/// Split a dotted API key into namespace and member when the member is a
/// `register*Provider` name.
#[cfg(feature = "ReactorSchema")]
fn Registration_Api(key:&str) -> Option<(&str, &str)> {

	let (namespace, name) = key.split_once('.')?;

	if !Is_Registration_Name(name) {
		return None;
	}

	Some((namespace, name))
}

/// Whether `name` is a `register*Provider` member.
#[cfg(feature = "ReactorSchema")]
fn Is_Registration_Name(name:&str) -> bool {

	name.starts_with("register")

		&& name.ends_with("Provider")

		&& name.len() > "registerProvider".len()
}

/// Match an API member name to a provider kind through normalized
/// registration wire tokens.
#[cfg(feature = "ReactorSchema")]
fn Match_Kind(
	name:&str,

	descriptors:&[Descriptor],
) -> Option<ProviderType::Enum> {

	let stripped = name.strip_prefix("register").unwrap_or(name);

	let member = stripped.strip_suffix("Provider").unwrap_or(stripped);

	let candidate = Normalize(member);

	if candidate.len() < 4 {
		return None;
	}

	let mut best:Option<(usize, ProviderType::Enum)> = None;

	for descriptor in descriptors {
		for wire in &descriptor.registration_wires {
			let token = Wire_Token(wire.wire);

			if token.len() < 4 {
				continue;
			}

			let matches = candidate == token
				|| candidate.starts_with(&token)

				|| token.starts_with(&candidate);

			if !matches {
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
#[cfg(feature = "ReactorSchema")]
fn Wire_Token(wire:&str) -> String {

	let normalized = Normalize(wire);

	let stripped = normalized.strip_prefix("register").unwrap_or(&normalized);

	let stripped = stripped
		.strip_suffix("provider")
		.or_else(|| stripped.strip_suffix("support"))
		.unwrap_or(stripped);

	stripped.to_string()
}

/// Lowercase ASCII alphanumerics of `text`, dropping every other character.
pub(crate) fn Normalize(text:&str) -> String {

	text.chars()
		.filter(|character| character.is_ascii_alphanumeric())
		.map(|character| character.to_ascii_lowercase())
		.collect()
}

/// Generated feature tile surface for a provider kind, when compiled: the
/// `ILanguageFeaturesService` map first, then an exact normalized-token match
/// against Water `VSCodeAPI/languages/register*Provider` surface rows for
/// kinds the map omits (CallHierarchy, TypeHierarchy, WorkspaceSymbol).
fn Feature_Surface(kind:ProviderType::Enum) -> Option<&'static str> {

	#[cfg(feature = "Water_Generated")]
	{
		if let Some(surface) = crate::Generated::ILanguageFeaturesService(kind)

		{
			return Some(surface);
		}

		let token = Normalize(&format!("{kind:?}"));

		for row in crate::Generated::Index::Surfaces::SURFACES {
			let Some(member) =
				row.Surface.strip_prefix("VSCodeAPI/languages/register")

			else {
				continue;
			};

			let Some(member) = member.strip_suffix("Provider") else {
				continue;
			};

			if Normalize(member) == token {
				return Some(row.Surface);
			}
		}

		None
	}

	#[cfg(not(feature = "Water_Generated"))]
	{
		let _ = kind;

		None
	}
}

/// Exact Water `VSCodeAPI/<namespace>/<member>` surface row for one API,
/// when the generated `Surfaces` table lists it.
fn Water_Surface(namespace:&str, name:&str) -> Option<&'static str> {

	#[cfg(feature = "Water_Generated")]
	{
		let surface = format!("VSCodeAPI/{namespace}/{name}");

		crate::Generated::Index::Surfaces::SURFACES
			.iter()
			.find(|row| row.Surface == surface.as_str())
			.map(|row| row.Surface)
	}

	#[cfg(not(feature = "Water_Generated"))]
	{
		let _ = (namespace, name);

		None
	}
}

/// Exact Water method surface for an invocation method, when listed.
fn Water_Invocation_Surface(method:&str) -> Option<String> {

	#[cfg(feature = "Water_Generated")]
	{
		let surface =
			format!("ExtHostRPC/ExtHostLanguageFeaturesShape/{method}");

		crate::Generated::RPC::Method_Known(&surface).then_some(surface)
	}

	#[cfg(not(feature = "Water_Generated"))]
	{
		let _ = method;

		None
	}
}

/// Exact Water method surface for a camelCase registration wire, when listed.
fn Water_Registration_Surface(wire:&str) -> Option<String> {

	#[cfg(feature = "Water_Generated")]
	{
		let surface =
			format!("ExtHostRPC/MainThreadLanguageFeaturesShape/${wire}");

		crate::Generated::RPC::Method_Known(&surface).then_some(surface)
	}

	#[cfg(not(feature = "Water_Generated"))]
	{
		let _ = wire;

		None
	}
}

/// Water invocation and registration method counts from the generated RPC
/// method table.
fn Water_Counts() -> (Vec<&'static str>, Vec<&'static str>) {

	#[cfg(feature = "Water_Generated")]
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

	#[cfg(not(feature = "Water_Generated"))]
	{
		(Vec::new(), Vec::new())
	}
}

/// Whether the canonical schema plane holds a descriptor for `key`.
fn Schema_Has(key:&str) -> bool {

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

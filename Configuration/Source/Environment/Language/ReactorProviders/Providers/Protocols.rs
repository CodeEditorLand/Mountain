//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Protocols: facts-derived non-ProviderType protocol catalog
//!
//! ## Contract
//!
//! - `Build()` derives one `ProtocolDescriptor` per `ExtHost*` reverse proxy
//!   from three fact tables: the generated Rest `Proxies` table (proxy target
//!   to protocol shape), the generated transport manifest `Reverse/*` entries
//!   (actual reverse wires, request/notification kind) and the generated
//!   `RPC::METHODS` rows for the protocol shape.
//! - When several proxy targets share one protocol shape the manifest target is
//!   chosen (it owns the actual reverse routes); otherwise the first sorted
//!   `Proxies` target is chosen.
//! - `Match_Protocol(name, protocols)` maps a `register*Provider` API member to
//!   the highest-scoring protocol descriptor:
//!   - a protocol that exposes no provider-style callback is eligible only when
//!     the API member names it directly: either the whole member is the
//!     protocol key token (`registerTimelineProvider`), or the member's head
//!     (last) word equals the protocol key's head word
//!     (`registerWorkspaceTimelineProvider` -> `ExtHostTimeline`);
//!   - a protocol method token that contains the whole normalized API member
//!     scores 1000 (for example `$provideDebugConfigurations` contains
//!     `debugconfiguration`);
//!   - an exact normalized key token match scores 500 (`authentication`,
//!     `task`, `filesystem`, `timeline`);
//!   - a key word matching the head (last) API word scores 100;
//!   - each matched API word adds ten times its length from protocol method
//!     words and ten times its length from protocol key words.
//! - Only protocols with a provider-style callback, protocols referenced by a
//!   mapped registration API, and protocols carrying a manifest-declared
//!   request wire listed in `Provider_Reverse_Request_Wires` are retained by
//!   `Catalog::Build()`.
//! - `Is_Provider_Callback(method)` is the callback vocabulary: `$provide*`,
//!   `$invoke*`, `$compute*`, `$register*` or `$resolve*` (case-insensitive
//!   prefix).
//!
//! ## Limits
//!
//! - Protocol descriptors are metadata, not `ProviderType` kinds and not
//!   behavioural proof.
//! - Word matching is a declared heuristic over generated names; tests pin
//!   every registration API mapping so drift is visible.
//! - Without `Surface_Generated` only manifest reverse methods are available.

/// Generated Rest `Proxies` table rows: `(proxy target, protocol shape, source,
/// side)`.
mod Proxies {
	/// Minimal local expansion of the generated table's `Table!` invocation:
	/// this module only needs the `ALL` row slice.
	macro_rules! Table {
		(
			Table = $Table:ident,

			Tuple = $Tuple:ty,

			Digest = $Digest:literal,

			Lookup = $Lookup:ident,

			Rows = [ $( ( $($Cell:expr),+ ) ),* $(,)? ] $(,)?
		) => {
			/// Every generated proxy row.
			pub const ALL:&[$Tuple] = &[ $( ( $($Cell),+ ) ),* ];
		};

		(
			Table = $Table:ident,

			Tuple = $Tuple:ty,

			Digest = $Digest:literal,

			Lookup = $Lookup:ident,

			Rows = $Rows:expr $(,)?
		) => {
			/// Every generated proxy row.
			pub const ALL:&[$Tuple] = &$Rows;
		};
	}

	include!("../../../../../Generated/Rest/Proxies.rs");
}

/// Whether `method` is a provider-style callback name.
pub(crate) fn Is_Provider_Callback(method: &str) -> bool {
	let lower = method.to_ascii_lowercase();

	["$provide", "$invoke", "$compute", "$register", "$resolve"]
		.iter()
		.any(|prefix| lower.starts_with(prefix))
}

/// Reverse-request wires issued by provider-family senders that are not
/// `ProviderType` kinds and expose no provider-style callback (`$provide*`,
/// `$invoke*`, `$compute*`, `$register*`, `$resolve*`).
///
/// `ExtHostChatProvider`, `ExtHostLanguageModelTools`, `ExtHostEmbeddings`
/// and `ExtHostAiEmbeddingVector` are also admitted through their callbacks;
/// `ExtHostAiSettingsSearch$startSearch` is the manifest-declared request sent
/// by the AI settings-search fan-out and is the only protocol admitted solely
/// through this table. A wire listed here is retained only when the derived
/// descriptor actually carries it as a manifest request, so the table can
/// never invent a method or promote a notification to a request.
pub(crate) const Provider_Reverse_Request_Wires: &[&str] = &[
	"ExtHostChatProvider$provideLanguageModelChatInfo",
	"ExtHostChatProvider$isFileIgnored",
	"ExtHostLanguageModelTools$invokeTool",
	"ExtHostEmbeddings$provideEmbeddings",
	"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
	"ExtHostAiSettingsSearch$startSearch",
];

/// Whether `protocol` carries a manifest-declared request method that a
/// provider-family sender issues (see `Provider_Reverse_Request_Wires`).
pub(crate) fn Serves_Provider_Request(protocol: &ProtocolDescriptor) -> bool {
	protocol.methods.iter().any(|method| {
		method.request
			&& Provider_Reverse_Request_Wires.contains(&method.wire.as_str())
	})
}

/// Normalize a protocol shape interface name: keep it when it already ends with
/// `Shape`, otherwise append `Shape` (manifest interfaces sometimes omit it).
fn Shape_Name(target: &str, interface: &str) -> String {
	let base = if interface.is_empty() { target } else { interface };

	if base.ends_with("Shape") {
		base.to_string()
	} else {
		format!("{base}Shape")
	}
}

/// Split a camelCase/snake_case name into lowercase ASCII alphanumeric words.
pub(crate) fn Words(text: &str) -> Vec<String> {
	let characters: Vec<char> = text.chars().collect();

	let mut words = Vec::new();

	let mut current = String::new();

	for (index, &character) in characters.iter().enumerate() {
		if !character.is_ascii_alphanumeric() {
			if !current.is_empty() {
				words.push(std::mem::take(&mut current));
			}

			continue;
		}

		if character.is_ascii_uppercase() && !current.is_empty() {
			let previous = characters[index - 1];

			let next_is_lower = characters
				.get(index + 1)
				.is_some_and(|next| next.is_ascii_lowercase());

			if previous.is_ascii_lowercase()
				|| previous.is_ascii_digit()
				|| (previous.is_ascii_uppercase() && next_is_lower)
			{
				words.push(std::mem::take(&mut current));
			}
		}

		current.push(character.to_ascii_lowercase());
	}

	if !current.is_empty() {
		words.push(current);
	}

	words
}

/// Whether two lowercase words are equal up to a trailing plural `s`.
fn Word_Matches(left: &str, right: &str) -> bool {
	left == right
		|| (left.len() >= 4 && right.strip_suffix('s') == Some(left))
		|| (right.len() >= 4 && left.strip_suffix('s') == Some(right))
}

/// Build every `ExtHost*` protocol descriptor from the Rest `Proxies` table,
/// the transport manifest reverse routes and the Generated RPC method table.
pub(crate) fn Build() -> Vec<ProtocolDescriptor> {
	let mut manifest_targets_by_shape: BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

	let mut manifest_methods: BBTreeMap<
		String,
		BBTreeMap<String, ProtocolMethod>,
	> = BBTreeMap::new();

	for entry in crate::Generated_Transport::Entries() {
		if !entry.ID.starts_with("Reverse/") {
			continue;
		}

		let Some(proxy) = entry.Proxy.as_ref() else {
			continue;
		};

		let target = proxy.ID.as_str();

		if !target.starts_with("ExtHost") || target.contains('|') {
			continue;
		}

		manifest_targets_by_shape
			.entry(Shape_Name(target, proxy.Interface.as_str()))
			.or_default()
			.insert(target.to_string());

		let Some(index) = entry.Handler.Wire.find('$') else {
			continue;
		};

		let suffix = &entry.Handler.Wire[index + 1..];

		if suffix.is_empty() {
			continue;
		}

		let name = format!("${suffix}");

		let request = entry.ID.ends_with("/Request");

		let wire = format!("{target}${suffix}");

		manifest_methods
			.entry(target.to_string())
			.or_default()
			.entry(name.clone())
			.or_insert(ProtocolMethod { name, wire, request });
	}

	let mut proxy_targets_by_shape: BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

	for &(target, shape, ..) in Proxies::ALL {
		if !target.starts_with("ExtHost") || target.contains('|') {
			continue;
		}

		proxy_targets_by_shape
			.entry(shape.to_string())
			.or_default()
			.insert(target.to_string());
	}

	let shapes: BBTreeSet<String> = proxy_targets_by_shape
		.keys()
		.chain(manifest_targets_by_shape.keys())
		.cloned()
		.collect();

	let mut descriptors = Vec::new();

	for shape in shapes {
		let Some(target) = manifest_targets_by_shape
			.get(&shape)
			.and_then(|targets| targets.iter().next())
			.cloned()
			.or_else(|| {
				proxy_targets_by_shape
					.get(&shape)
					.and_then(|targets| targets.iter().next())
					.cloned()
			})
		else {
			continue;
		};

		let mut methods: BBTreeMap<String, ProtocolMethod> =
			manifest_methods.get(&target).cloned().unwrap_or_default();

		#[cfg(feature = "Surface_Generated")]
		{
			for row in crate::Generated::RPC::METHODS {
				if row.Shape != shape.as_str() {
					continue;
				}

				let name = row.Method.to_string();

				if methods.contains_key(&name) {
					continue;
				}

				let suffix = name.strip_prefix('$').unwrap_or(&name);

				methods.insert(
					name.clone(),
					ProtocolMethod {
						name: name.clone(),

						wire: format!("{target}${suffix}"),

						request: false,
					},
				);
			}
		}

		let methods: Vec<ProtocolMethod> = methods.into_values().collect();

		let provider_callbacks: Vec<String> = methods
			.iter()
			.filter(|method| Is_Provider_Callback(&method.name))
			.map(|method| method.name.clone())
			.collect();

		descriptors.push(ProtocolDescriptor {
			key: target,

			shape,

			methods,

			provider_callbacks,
		});
	}

	descriptors.sort_by(|left, right| left.key.cmp(&right.key));

	descriptors
}

/// Match a `register*Provider` API member name to the best protocol
/// descriptor key, if any.
pub(crate) fn Match_Protocol(
	name: &str,

	protocols: &[ProtocolDescriptor],
) -> Option<String> {
	let stripped = name.strip_prefix("register").unwrap_or(name);

	let member = stripped.strip_suffix("Provider").unwrap_or(stripped);

	let candidate = Normalize(member);

	if candidate.len() < 4 {
		return None;
	}

	let candidate_words: Vec<String> = Words(member)
		.into_iter()
		.filter(|word| word != "register" && word != "provider")
		.filter(|word| word.len() >= 4)
		.collect();

	let last_word = candidate_words.last().cloned();

	let mut best: Option<(usize, String)> = None;

	for protocol in protocols {
		if protocol.key == "ExtHostLanguageFeatures" {
			continue;
		}

		let key_without_prefix =
			protocol.key.strip_prefix("ExtHost").unwrap_or(&protocol.key);

		let key_token = Normalize(key_without_prefix);

		let key_words: Vec<String> = Words(key_without_prefix)
			.into_iter()
			.filter(|word| word.len() >= 4)
			.collect();

		// A protocol with no provider-style callback is eligible only when the
		// API member names it directly: exactly its key token
		// (`registerTimelineProvider`), or with the API's head noun equal to
		// the protocol key's head word (`registerWorkspaceTimelineProvider` ->
		// `ExtHostTimeline`). Only the key's head word may admit it; matching
		// any non-head key word would pull in unrelated protocols such as
		// `ExtHostDataChannels` for `registerTreeDataProvider`.
		let head_matches_key = last_word.as_ref().is_some_and(|last| {
			key_words.iter().any(|evidence| Word_Matches(last, evidence))
		});

		let key_head_matches = last_word.as_ref().is_some_and(|last| {
			key_words.last().is_some_and(|head| Word_Matches(last, head))
		});

		if !protocol.has_provider_callback()
			&& candidate != key_token
			&& !key_head_matches
		{
			continue;
		}

		let mut method_words: Vec<String> = Vec::new();

		let mut contains_candidate = false;

		for method in &protocol.methods {
			if Normalize(&method.name).contains(candidate.as_str()) {
				contains_candidate = true;
			}

			method_words.extend(
				Words(method.name.strip_prefix('$').unwrap_or(&method.name))
					.into_iter()
					.filter(|word| word.len() >= 4),
			);
		}

		method_words.sort();

		method_words.dedup();

		let mut method_score = 0usize;

		let mut key_score = 0usize;

		for word in &candidate_words {
			if method_words.iter().any(|evidence| Word_Matches(word, evidence))
			{
				method_score += word.len();
			}

			if key_words.iter().any(|evidence| Word_Matches(word, evidence)) {
				key_score += word.len();
			}
		}

		let head_bonus = if head_matches_key { 100 } else { 0 };

		let score = if contains_candidate { 1000 } else { 0 }
			+ if candidate == key_token { 500 } else { 0 }
			+ head_bonus
			+ method_score * 10
			+ key_score * 10;

		if score == 0 {
			continue;
		}

		if best.as_ref().map_or(true, |(best_score, _)| score > *best_score) {
			best = Some((score, protocol.key.clone()));
		}
	}

	best.map(|(_, key)| key)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	Catalog::Normalize,
	ProtocolDescriptor::{ProtocolDescriptor, ProtocolMethod},
};

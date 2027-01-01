//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Filter: parsed `GetAllDiagnostics` query filter
//!
//! ## Contract
//!
//! - `Spec::Parse(Option<&Value>) -> Result<Spec, Error_Common::Enum>`: parses
//!   the `GetAllDiagnostics` filter. A non-object value is the historic
//!   resource-URI filter; an object may carry any of:
//!   - `uri` (resource URI, canonicalized through `URI::from`), `severity` /
//!     `minSeverity` (cap: keep markers with `severity <= cap`), `owner` (owner
//!     string or array of owners),
//!   - `source` (exact `marker.source`, string or array), `code` (normalized
//!     code, string/number/object or array), `tag` / `tags` (marker must carry
//!     at least one of the tags),
//!   - `scheme`, `authority` / `remoteAuthority` (URI scope; scheme compared
//!     case-insensitively) and `workspaceFolder` / `under` (keep resources
//!     equal to or under the given folder URI),
//!   - `suppress` / `applySuppression` (resolved through
//!     `Suppression::RulesOf`; opt-in query-time suppression),
//!   - `history` (`true` or `{ limit?, sinceSequence? }`; switches the query to
//!     the bounded history read surface),
//!   - `export` (resolved through `Export::FormatOf`; switches the query to an
//!     export envelope).
//! - `Spec::URIMatches(Owner, URI)` applies owner, exact URI, scheme, authority
//!   and workspace-folder scoping.
//! - `Spec::MarkerMatches(Owner, URI, Marker)` applies the severity cap,
//!   source/code/tag predicates and suppression (all configured criteria must
//!   pass).
//! - `Spec::IsSuppressed(Owner, URI, Marker)` reports whether a suppression
//!   rule rejects the marker, independent of the other predicates.
//! - `Spec::DropsEmptyResources()` is true when a marker predicate or at least
//!   one suppression rule is active, in which case empty resource groups are
//!   omitted even for an explicit `uri` filter.
//!
//! ## Limits
//!
//! - Unknown object keys are ignored for forward compatibility.
//! - Lists only filter when at least one valid entry is present; an empty or
//!   all-invalid list behaves as if the key were absent.
//! - `authority` is matched against the URI authority as serialized (for a
//!   remote URI such as `vscode-remote://ssh-remote+host/path` it is
//!   `ssh-remote+host`); there is no remote-host resolution here.

/// Parsed query filter for `GetAllDiagnostics`.
#[derive(Debug, Clone, Default)]
pub(crate) struct Spec {
	/// Canonical resource URI key, when `uri` (or the legacy string form) is
	/// given.
	pub URIKey: Option<String>,

	/// Maximum marker severity kept (8 Error, 4 Warning, 2 Information,
	/// 1 Hint).
	pub SeverityCap: Option<u32>,

	/// Owners to include.
	pub Owners: Option<Vec<String>>,

	/// Exact marker sources to include.
	pub Sources: Option<Vec<String>>,

	/// Normalized marker codes to include.
	pub Codes: Option<Vec<String>>,

	/// Marker tags to include (any-of).
	pub Tags: Option<Vec<u32>>,

	/// URI schemes to include (case-insensitive).
	pub Schemes: Option<Vec<String>>,

	/// URI authorities to include (exact).
	pub Authorities: Option<Vec<String>>,

	/// Workspace folder URI prefixes to include.
	pub WorkspaceFolders: Option<Vec<String>>,

	/// Resolved suppression rules.
	pub Suppression: Vec<super::Suppression::Rule::SuppressionRuleRow>,

	/// True when the filter asked for suppression (`suppress: false` is still
	/// active, with zero rules).
	pub SuppressionActive: bool,

	/// History read options when the filter requests history.
	pub History: Option<HistoryQuery>,

	/// Export format when the filter requests an export.
	pub Export: Option<super::Export::Format>,
}

/// History read options carried by the `history` filter key.
#[derive(Debug, Clone, Default)]
pub(crate) struct HistoryQuery {
	/// Maximum entries returned (provider default 50, capped at 500).
	pub Limit: Option<usize>,

	/// Only entries with `sequence >= sinceSequence`.
	pub SinceSequence: Option<u64>,
}

impl Spec {
	/// Parses `Filter` into a `Spec`.
	pub(crate) fn Parse(
		Filter: Option<&Value>,
	) -> Result<Spec, Error_Common::ErrorCommon> {
		let mut Spec = Spec::default();

		let Some(FilterValue) = Filter else {
			return Ok(Spec);
		};

		let Some(Map) = FilterValue.as_object() else {
			// Legacy form: the filter value itself is the resource URI.
			Spec.URIKey = Some(URIKeyOf(FilterValue)?);

			return Ok(Spec);
		};

		Spec.URIKey = match Map.get("uri") {
			Some(URIValue) => Some(URIKeyOf(URIValue)?),

			None => None,
		};

		Spec.SeverityCap = Map
			.get("severity")
			.or_else(|| Map.get("minSeverity"))
			.and_then(Value::as_u64)
			.map(|Level| Level.min(8) as u32);

		Spec.Owners = StringList(Map.get("owner"));

		Spec.Sources = StringList(Map.get("source"));

		Spec.Codes = CodeList(Map.get("code"));

		Spec.Tags = TagList(Map.get("tag").or_else(|| Map.get("tags")));

		Spec.Schemes = StringList(Map.get("scheme"));

		Spec.Authorities = StringList(
			Map.get("authority").or_else(|| Map.get("remoteAuthority")),
		);

		Spec.WorkspaceFolders =
			StringList(Map.get("workspaceFolder").or_else(|| Map.get("under")));

		if let Some(SuppressValue) =
			Map.get("suppress").or_else(|| Map.get("applySuppression"))
		{
			Spec.Suppression = super::Suppression::RulesOf(SuppressValue)?;

			Spec.SuppressionActive = true;
		}

		if let Some(HistoryValue) = Map.get("history") {
			Spec.History = HistoryQueryOf(HistoryValue)?;
		}

		if let Some(ExportValue) = Map.get("export") {
			Spec.Export = super::Export::FormatOf(ExportValue)?;
		}

		Ok(Spec)
	}

	/// True when the marker passes the severity cap, source/code/tag
	/// predicates and suppression.
	pub(crate) fn MarkerMatches(
		&self,

		Owner: &str,

		URI: &str,

		Marker: &MarkerDataDTO,
	) -> bool {
		if let Some(Cap) = self.SeverityCap {
			if Marker.Severity > Cap {
				return false;
			}
		}

		if let Some(Sources) = &self.Sources {
			match Marker.Source.as_deref() {
				Some(Source)
					if Sources.iter().any(|Each| Each.as_str() == Source) => {},

				_ => return false,
			}
		}

		if let Some(Codes) = &self.Codes {
			let Some(Actual) =
				Marker.Code.as_ref().and_then(super::Suppression::CodeOf)
			else {
				return false;
			};

			if !Codes.iter().any(|Each| Each.as_str() == Actual.as_str()) {
				return false;
			}
		}

		if let Some(Tags) = &self.Tags {
			if !Marker
				.Tags
				.as_ref()
				.map(|MarkerTags| {
					MarkerTags.iter().any(|Tag| Tags.contains(Tag))
				})
				.unwrap_or(false)
			{
				return false;
			}
		}

		if self.IsSuppressed(Owner, URI, Marker) {
			return false;
		}

		true
	}

	/// True when a suppression rule rejects the marker.
	pub(crate) fn IsSuppressed(
		&self,

		Owner: &str,

		URI: &str,

		Marker: &MarkerDataDTO,
	) -> bool {
		if !self.SuppressionActive {
			return false;
		}

		self.Suppression.iter().any(|Rule| Rule.Matches(Owner, URI, Marker))
	}

	/// True when the owner/resource passes the owner, URI, scheme, authority
	/// and workspace-folder scoping.
	pub(crate) fn URIMatches(&self, Owner: &str, URI: &str) -> bool {
		if let Some(Owners) = &self.Owners {
			if !Owners.iter().any(|Each| Each.as_str() == Owner) {
				return false;
			}
		}

		if let Some(URIKey) = &self.URIKey {
			if URIKey.as_str() != URI {
				return false;
			}
		}

		let (Scheme, Authority) = SplitURI(URI);

		if let Some(Schemes) = &self.Schemes {
			if !Schemes
				.iter()
				.any(|Each| Scheme.eq_ignore_ascii_case(Each.as_str()))
			{
				return false;
			}
		}

		if let Some(Authorities) = &self.Authorities {
			if !Authorities.iter().any(|Each| Each.as_str() == Authority) {
				return false;
			}
		}

		if let Some(Folders) = &self.WorkspaceFolders {
			if !Folders.iter().any(|Folder| URIUnder(URI, Folder)) {
				return false;
			}
		}

		true
	}

	/// True when a marker predicate or at least one suppression rule is
	/// active, so resources whose markers are all filtered out are omitted.
	pub(crate) fn DropsEmptyResources(&self) -> bool {
		self.Sources.is_some()
			|| self.Codes.is_some()
			|| self.Tags.is_some()
			|| !self.Suppression.is_empty()
	}
}

fn URIKeyOf(URIValue: &Value) -> Result<String, Error_Common::ErrorCommon> {
	crate::VSCode::base::common::uri::URI::from::Fn(URIValue)
		.map(|URL| URL.to_string())
}

fn StringList(Raw: Option<&Value>) -> Option<Vec<String>> {
	let mut List: Vec<String> = Vec::new();

	match Raw? {
		Value::String(Text) => List.push(Text.clone()),

		Value::Array(Items) => {
			for Item in Items {
				if let Some(Text) = Item.as_str() {
					List.push(Text.to_string());
				}
			}
		},

		_ => {},
	}

	match List.is_empty() {
		true => None,

		false => Some(List),
	}
}

fn CodeList(Raw: Option<&Value>) -> Option<Vec<String>> {
	let Raw = Raw?;

	let mut List: Vec<String> = Vec::new();

	match Raw {
		Value::Array(Items) => {
			for Item in Items {
				if let Some(Code) = super::Suppression::CodeOf(Item) {
					List.push(Code);
				}
			}
		},

		Other => {
			if let Some(Code) = super::Suppression::CodeOf(Other) {
				List.push(Code);
			}
		},
	}

	match List.is_empty() {
		true => None,

		false => Some(List),
	}
}

fn TagList(Raw: Option<&Value>) -> Option<Vec<u32>> {
	let Raw = Raw?;

	let mut List: Vec<u32> = Vec::new();

	match Raw {
		Value::Array(Items) => {
			for Item in Items {
				if let Some(Tag) = Item.as_u64() {
					List.push(Tag.min(u32::MAX as u64) as u32);
				}
			}
		},

		Other => {
			if let Some(Tag) = Other.as_u64() {
				List.push(Tag.min(u32::MAX as u64) as u32);
			}
		},
	}

	match List.is_empty() {
		true => None,

		false => Some(List),
	}
}

fn HistoryQueryOf(
	Raw: &Value,
) -> Result<Option<HistoryQuery>, Error_Common::ErrorCommon> {
	match Raw {
		Value::Null => Ok(None),

		Value::Bool(false) => Ok(None),

		Value::Bool(true) => Ok(Some(HistoryQuery::default())),

		Value::Object(Map) => {
			let SinceSequence =
				Map.get("sinceSequence").and_then(Value::as_u64);

			Ok(Some(HistoryQuery {
				Limit: Map
					.get("limit")
					.and_then(Value::as_u64)
					.map(|Each| Each as usize),
				SinceSequence,
			}))
		},

		Other => {
			Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "history".to_string(),

				Reason: format!(
					"Expected a boolean or {{ limit?, sinceSequence? }} object, \
				 got: {}",
					Other
				),
			})
		},
	}
}

fn SplitURI(URI: &str) -> (&str, &str) {
	let (Scheme, Rest) = match URI.split_once(':') {
		Some((Scheme, Rest)) => (Scheme, Rest),

		None => ("", URI),
	};

	let Rest = match Rest.strip_prefix("//") {
		Some(After) => After,

		None => "",
	};

	(
		Scheme,
		match Rest.find(|Character| {
			Character == '/' || Character == '?' || Character == '#'
		}) {
			Some(Index) => &Rest[..Index],

			None => Rest,
		},
	)
}

fn URIUnder(URI: &str, Base: &str) -> bool {
	if Base.is_empty() {
		return true;
	}

	if URI == Base {
		return true;
	}

	let Some(Rest) = URI.strip_prefix(Base) else {
		return false;
	};

	Base.ends_with('/')
		|| Rest.starts_with('/')
		|| Rest.starts_with('?')
		|| Rest.starts_with('#')
}

use serde_json::Value;
use Common::{
	Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO,
	Error::Common as Error_Common,
};

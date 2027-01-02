//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders: resolves the configured workspace folders against `WorkspaceConfigFile`
//!
//! ## Contract
//!
//! - `Fn(<ConfiguredFolders>, <WorkspaceConfigFile>) ->
//!   Vec<Folder::ToWorkspaceFoldersFolder>`: adapts VS Code
//!   `toWorkspaceFolders`
//!   (`vs/platform/workspaces/common/workspaces.ts:198-234`).
//! - Entries shaped `{ "path": <string>, "name"?: <string> }` resolve `path`
//!   against the directory of `WorkspaceConfigFile`; entries shaped `{ "uri":
//!   <string>, "name"?: <string> }` are parsed as absolute URIs. A raw file
//!   folder is classified before a raw URI folder, so `path` wins when both
//!   keys are strings.
//! - Empty paths, malformed entries, unparseable URI strings and duplicate
//!   resolved URIs are dropped. Duplicate detection uses the comparison key of
//!   `extUriBiasedIgnorePathCase`: the path is case-folded for non-`file`
//!   schemes and, on non-Linux hosts, for `file` URIs as well.
//! - Surviving folders receive `Name` (the configured `name` when non-empty,
//!   otherwise the URI basename, or its authority when the basename is empty)
//!   and sequential `Index` values `0..len`. `RawPath`/`RawURI` preserve the
//!   configured raw string, mirroring VS Code `WorkspaceFolder.raw`.
//!
//! ## Limits
//!
//! - Relative resolution is POSIX over URI paths. A `file` URI whose path
//!   carries a Windows drive prefix (`/c:/src`) keeps that drive for relative
//!   and drive-rooted (`/src/test`) configured paths; UNC share and
//!   cross-authority `file` URI reattachment are not emulated.
//! - URI entries are parsed with `url::Url`; strings it rejects are dropped
//!   instead of producing VS Code's permissive empty-scheme URI.
//! - Basenames are percent-decoded; comparison keys compare the encoded URL.

pub mod Folder;

/// Resolves the configured workspace folders against `WorkspaceConfigFile`.
pub fn Fn(
	ConfiguredFolders: &[Value],

	WorkspaceConfigFile: &Url,
) -> Vec<Folder::ToWorkspaceFoldersFolder> {
	let RelativeTo = Dirname(WorkspaceConfigFile);

	let mut Result: Vec<Folder::ToWorkspaceFoldersFolder> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for ConfiguredFolder in ConfiguredFolders {
		let Some(Object) = ConfiguredFolder.as_object() else {
			continue;
		};

		let Name = match Object.get("name") {
			None => None,

			Some(Value::String(Name)) => Some(Name.clone()),

			Some(_) => continue,
		};

		let mut RawPath: Option<String> = None;

		let mut RawURI: Option<String> = None;

		let mut URI: Option<Url> = None;

		if let Some(Value::String(Path)) = Object.get("path") {
			RawPath = Some(Path.clone());

			if !Path.is_empty() {
				URI = Some(ResolvePath(&RelativeTo, Path));
			}
		} else if let Some(Value::String(Text)) = Object.get("uri") {
			RawURI = Some(Text.clone());

			URI = ParseAbsoluteURI(Text);
		}

		let Some(URI) = URI else {
			continue;
		};

		if !Seen.insert(ComparisonKey(&URI)) {
			continue;
		}

		let Name = match Name {
			Some(Name) if !Name.is_empty() => Name,

			_ => BasenameOrAuthority(&URI),
		};

		Result.push(Folder::ToWorkspaceFoldersFolder {
			Index: Result.len(),

			Name,

			RawPath,

			RawURI,

			URI,
		});
	}

	Result
}

/// Returns the index just past a `/X:` Windows drive prefix on a `file` URI
/// path, when the prefix is the whole path or is followed by `/`.
fn WindowsDriveEnd(Path: &str) -> Option<usize> {
	let End = Spatial::Path::Drive_End::Fn(Path)?;

	let Bytes = Path.as_bytes();

	if Bytes.len() == End || Bytes[End] == b'/' { Some(End) } else { None }
}

/// Mirrors `extUri.dirname`: the parent URI of `URI`, preserving scheme,
/// authority, query and fragment.
fn Dirname(URI: &Url) -> Url {
	let Path = URI.path();

	if Path.is_empty() {
		return URI.clone();
	}

	let mut Result = URI.clone();

	Result.set_path(
		&(if URI.scheme() == "file" {
			if let Some(DriveEnd) = WindowsDriveEnd(Path) {
				let Trimmed = Path.trim_end_matches('/');

				if Trimmed.len() <= DriveEnd {
					format!("{}/", &Path[..DriveEnd])
				} else if let Some(Index) = Trimmed.rfind('/') {
					if Index <= DriveEnd {
						format!("{}/", &Trimmed[..DriveEnd])
					} else {
						Trimmed[..Index].to_string()
					}
				} else {
					format!("{}/", &Path[..DriveEnd])
				}
			} else {
				PosixDirname(Path)
			}
		} else {
			let Directory = PosixDirname(Path);

			if !URI.authority().is_empty()
				&& !Directory.is_empty()
				&& !Directory.starts_with('/')
			{
				"/".to_string()
			} else {
				Directory
			}
		}),
	);

	Result
}

/// POSIX `dirname` over a URL path.
fn PosixDirname(Path: &str) -> String {
	let Trimmed = Path.trim_end_matches('/');

	if Trimmed.is_empty() {
		return "/".to_string();
	}

	match Trimmed.rfind('/') {
		Some(0) => "/".to_string(),

		Some(Index) => Trimmed[..Index].to_string(),

		None => ".".to_string(),
	}
}

/// Mirrors `extUri.resolvePath`: resolves `Path` against `Base`, preserving
/// the base scheme, authority, query and fragment.
fn ResolvePath(Base: &Url, Path: &str) -> Url {
	let mut Result = Base.clone();

	if Base.scheme() == "file" {
		Result.set_path(&ResolveFilePath(Base.path(), Path));
	} else {
		let Path = ToPosixPath(Path);

		Result.set_path(&PosixResolve(Base.path(), &Path));
	}

	Result
}

/// Resolves a configured `path` for a `file` base URL path.
fn ResolveFilePath(BasePath: &str, Configured: &str) -> String {
	let Configured = Spatial::Path::Slash::Fn(Configured);

	if let Some(DriveEnd) = WindowsDriveEnd(BasePath) {
		let Drive = &BasePath[1..DriveEnd];

		if Configured.starts_with('/') {
			if Configured.starts_with("//") {
				return PosixResolve("/", &Configured);
			}

			return PosixResolve("/", &format!("/{Drive}{Configured}"));
		}

		let Bytes = Configured.as_bytes();

		if Bytes.len() >= 2
			&& Bytes[0].is_ascii_alphabetic()
			&& Bytes[1] == b':'
		{
			if Bytes.len() == 2 || Bytes[2] == b'/' {
				let Tail = &Configured[2..];

				return PosixResolve(
					"/",
					&format!(
						"/{}:{}",
						(Bytes[0] as char).to_ascii_lowercase(),
						if Tail.is_empty() { "/" } else { Tail }
					),
				);
			}

			if Bytes[0].eq_ignore_ascii_case(&Drive.as_bytes()[0]) {
				return PosixResolve(BasePath, &Configured[2..]);
			}
		}

		PosixResolve(BasePath, &Configured)
	} else {
		PosixResolve(BasePath, &Configured)
	}
}

/// Mirrors `extpath.toPosixPath`: converts a Windows path into a POSIX path
/// and roots drive-letter paths.
fn ToPosixPath(Path: &str) -> String {
	let mut Path = Spatial::Path::Slash::Fn(Path);

	let Bytes = Path.as_bytes();

	if Bytes.len() >= 2
		&& Bytes[0].is_ascii_alphabetic()
		&& Bytes[1] == b':'
		&& (Bytes.len() == 2 || Bytes[2] == b'/')
	{
		Path.insert(0, '/');
	}

	Path
}

/// POSIX `resolve` over URL paths, returning an absolute normalized path.
fn PosixResolve(Base: &str, Path: &str) -> String {
	let Combined = if Path.starts_with('/') {
		Path.to_string()
	} else {
		format!("{}/{}", Base.trim_end_matches('/'), Path)
	};

	let mut Segments: Vec<&str> = Vec::new();

	for Segment in Combined.split('/') {
		match Segment {
			"" | "." => {},

			".." => {
				let _ = Segments.pop();
			},

			Segment => Segments.push(Segment),
		}
	}

	let Normalized = format!("/{}", Segments.join("/"));

	let Bytes = Normalized.as_bytes();

	if Bytes.len() == 3
		&& Bytes[0] == b'/'
		&& Bytes[1].is_ascii_alphabetic()
		&& Bytes[2] == b':'
	{
		format!("{Normalized}/")
	} else {
		Normalized
	}
}

/// Parses a raw URI folder string and ensures its path starts with `/`, as
/// `toWorkspaceFolders` does before deduplicating.
fn ParseAbsoluteURI(Text: &str) -> Option<Url> {
	let mut URI = Url::parse(Text).ok()?;

	if !URI.path().starts_with('/') {
		let NewPath = format!("/{}", URI.path());

		URI.set_path(&NewPath);

		if URI.path() != NewPath {
			let Rebuilt = Hosted::URL::Build_Reference::Fn(
				URI.scheme(),
				"",
				&NewPath,
				URI.query().unwrap_or(""),
				URI.fragment().unwrap_or(""),
			);

			URI = Url::parse(&Rebuilt).ok()?;
		}
	}

	Some(URI)
}

/// Mirrors `extUriBiasedIgnorePathCase.ignorePathCasing`.
fn IgnorePathCasing(URI: &Url) -> bool {
	if URI.scheme() == "file" { Spatial::Path::Ignore_Case::Const } else { true }
}

/// Mirrors `extUri.getComparisonKey(uri)` for the biased-ignore-path-case
/// policy used by the VS Code tests.
fn ComparisonKey(URI: &Url) -> String {
	let mut Key = URI.clone();

	if IgnorePathCasing(URI) {
		Key.set_path(&URI.path().to_lowercase());
	}

	Key.to_string()
}

/// Mirrors `extUri.basenameOrAuthority`: the decoded last path segment, or the
/// authority when that segment is empty.
fn BasenameOrAuthority(URI: &Url) -> String {
	let Decoded =
		crate::VSCode::base::common::uri::URI::percentDecode::Fn(URI.path());

	let Trimmed = Decoded.trim_end_matches('/');

	let Base = match Trimmed.rfind('/') {
		Some(Index) => &Trimmed[Index + 1..],

		None => Trimmed,
	};

	if Base.is_empty() { URI.authority().to_string() } else { Base.to_string() }
}

#[cfg(test)]
mod Test;

use serde_json::Value;
use url::Url;
use bbtree::unsync::BBTreeSet;

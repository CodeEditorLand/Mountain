//! # LibraryMountain::VSCode::base::common::uri::URI::parse::Decode: decode URI-path escapes

/// Decodes percent escapes in a URI path. VS Code's URI `path` is
/// the decoded path; leaving `%20` in it makes a later `URI.revive`/`fsPath`
/// address a file whose name literally contains `%20`.
pub(super) fn Fn(Path:&str) -> String {

	crate::VSCode::base::common::uri::URI::percentDecode::Fn(Path)
}

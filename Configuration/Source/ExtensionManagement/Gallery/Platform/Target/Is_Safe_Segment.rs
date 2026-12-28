//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment: Is_Safe_Segment

/// Whether one registry path segment is safe to place in a URL path and a
/// cache filename: non-empty, not a dot segment, ASCII alphanumerics plus
/// `-_.+`, no separators, whitespace or control characters.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Text:&str) -> bool {
	Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(Text)
}

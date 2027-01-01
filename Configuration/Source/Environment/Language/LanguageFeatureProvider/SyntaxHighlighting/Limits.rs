//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Limits: fixed lexer bounds

/// Maximum source size in UTF-8 bytes that is tokenized. Larger sources are
/// returned as one default-foreground token so highlighting work stays
/// bounded and linear in the input size.
pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;

/// Maximum number of dense tokens emitted before the remainder of the source
/// is folded into one default-foreground tail token. Because adjacent tokens
/// with the same style are merged, ordinary code stays far below this cap.
pub const MAX_TOKENS: usize = 65_536;

/// Maximum nesting depth of JavaScript/TypeScript template-literal
/// interpolations that are recursively lexed. Deeper interpolations are kept
/// as one string token so hostile input cannot exhaust the stack.
pub const MAX_TEMPLATE_NESTING: u32 = 32;

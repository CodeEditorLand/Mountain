//! # Mountain::ProcessManagement::NodeResolver::NodeSource
//!
//! ## What this is
//!
//! Where the resolved Node binary came from, ordered by preference (`Override`,
//! `Shipped`, `Fnm`, `Volta`, `Asdf`, `Nvm`, `Homebrew`, `Path`); `AsLabel`
//! returns the lowercase ident used in log lines.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Enumeration for the enclosing variant set.
pub enum Enum {
	/// `Pick` environment variable.
	Override,

	/// Shipped with Mountain - `Resources/Node/bin/node` or dev-tree
	/// equivalent.
	Shipped,

	/// fnm's `current/bin/node`.
	Fnm,

	/// Volta's `tools/image/node/<version>/bin/node`.
	Volta,

	/// asdf's `shims/node` - resolves via `.tool-versions`.
	Asdf,

	/// nvm's `versions/node/<default>/bin/node`.
	Nvm,

	/// Homebrew - `/opt/homebrew/bin/node` (Apple Silicon) or
	/// `/usr/local/bin/node` (Intel macOS / Linuxbrew).
	Homebrew,

	/// PATH-resolved `node` - last-resort fallback.
	Path,
}

// Returns the human-readable label for this source.
Connective::Names! {
	Enum: Enum,

	Get: AsLabel,

	Rows: {
		Override => "override",

		Shipped => "shipped",

		Fnm => "fnm",

		Volta => "volta",

		Asdf => "asdf",

		Nvm => "nvm",

		Homebrew => "homebrew",

		Path => "path",
	},
}

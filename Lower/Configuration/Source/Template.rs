//! # Mountain::Lower::Template: Lower's local lexeme
//!
//! ## What this is
//!
//! Lower has no crate-specific shapes; its local `T!` inherits the shared
//! Factory lexicon through `L! { local M }`.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes: none are declared here; unknown lexemes fall back
//!   to the shared Factory lexicon.

use Lexeme::L;

L! {
	local M
}

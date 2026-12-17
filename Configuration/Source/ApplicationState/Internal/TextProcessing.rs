//! # Mountain::ApplicationState::Internal::TextProcessing: text analysis
//!
//! ## What this is
//!
//! Line-ending detection (CRLF vs LF) and line splitting for document content;
//! it declares `AnalyzeTextLinesAndEOL` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns analysis.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Text line and EOL analysis.
pub mod AnalyzeTextLinesAndEOL;

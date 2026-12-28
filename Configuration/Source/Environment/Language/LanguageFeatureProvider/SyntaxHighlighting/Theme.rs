//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Theme: TextMate-style scopes and dark-plus palette
//!
//! ## Contract
//!
//! - `Scope` names a TextMate-style scope (`comment`, `keyword.control`,
//!   `string.quoted`, `constant.numeric`, `entity.name.function`, ...) emitted
//!   by the built-in lexers.
//! - `ColorMap` is the fixed dark-plus CSS colour palette returned in the
//!   `SyntaxHighlighting::Struct`; `Foreground` indices refer to it.
//! - `StyleOf(Scope)` maps a scope to `(Foreground, FontStyle)`;
//!   `Resolve(ScopeName)` resolves a full TextMate scope string by its longest
//!   matching scope prefix (`keyword.control.rust` -> `keyword.control`).
//! - `MUST NOT` renumber `FOREGROUND_*` constants without updating every
//!   `StyleOf` arm and `ColorMap`.

/// CSS colour palette; `Token::Struct.Foreground` indexes this array.
pub const ColorMap:[&str; 13] = [
	"#d4d4d4", // 0: default text, operators, punctuation

	"#6a9955", // 1: comments, block quotes

	"#569cd6", // 2: keywords, tags, headings

	"#ce9178", // 3: strings, inline code

	"#b5cea8", // 4: numbers, inserted text

	"#4ec9b0", // 5: types, classes

	"#dcdcaa", // 6: function declarations and calls

	"#9cdcfe", // 7: variables, parameters, properties, attributes

	"#4fc1ff", // 8: language constants and UPPER_CASE names

	"#d16969", // 9: regex literals

	"#d7ba7d", // 10: escape sequences

	"#f44747", // 11: invalid tokens, deleted text

	"#3794ff", // 12: links
];

/// Index of the default foreground in `ColorMap`.
pub const FOREGROUND_DEFAULT:u32 = 0;

/// Index of the comment foreground in `ColorMap`.
pub const FOREGROUND_COMMENT:u32 = 1;

/// Index of the keyword foreground in `ColorMap`.
pub const FOREGROUND_KEYWORD:u32 = 2;

/// Index of the string foreground in `ColorMap`.
pub const FOREGROUND_STRING:u32 = 3;

/// Index of the number foreground in `ColorMap`.
pub const FOREGROUND_NUMBER:u32 = 4;

/// Index of the type foreground in `ColorMap`.
pub const FOREGROUND_TYPE:u32 = 5;

/// Index of the function foreground in `ColorMap`.
pub const FOREGROUND_FUNCTION:u32 = 6;

/// Index of the variable foreground in `ColorMap`.
pub const FOREGROUND_VARIABLE:u32 = 7;

/// Index of the constant foreground in `ColorMap`.
pub const FOREGROUND_CONSTANT:u32 = 8;

/// Index of the regex foreground in `ColorMap`.
pub const FOREGROUND_REGEX:u32 = 9;

/// Index of the escape foreground in `ColorMap`.
pub const FOREGROUND_ESCAPE:u32 = 10;

/// Index of the invalid foreground in `ColorMap`.
pub const FOREGROUND_INVALID:u32 = 11;

/// Index of the link foreground in `ColorMap`.
pub const FOREGROUND_LINK:u32 = 12;

/// Font style bit for italic text (`SyntaxHighlightingTokenFontStyle::Italic`).
pub const FONT_STYLE_ITALIC:u8 = 1;

/// Font style bit for bold text (`SyntaxHighlightingTokenFontStyle::Bold`).
pub const FONT_STYLE_BOLD:u8 = 2;

/// Font style bit for underlined text
/// (`SyntaxHighlightingTokenFontStyle::Underline`).
pub const FONT_STYLE_UNDERLINE:u8 = 4;

/// Font style bit for struck-through text
/// (`SyntaxHighlightingTokenFontStyle::Strikethrough`).
pub const FONT_STYLE_STRIKETHROUGH:u8 = 8;

/// A resolved foreground index and font-style bitmask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {

	/// Index into `ColorMap`.
	pub Foreground:u32,

	/// Bitmask of `FONT_STYLE_*` bits.
	pub FontStyle:u8,
}

/// A TextMate-style scope emitted by the built-in lexers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {

	/// Plain text, whitespace, operators and punctuation.
	Default,

	/// A line or block comment.
	Comment,

	/// A documentation comment.
	CommentDocumentation,

	/// A language keyword.
	Keyword,

	/// A control-flow keyword.
	KeywordControl,

	/// A storage or declaration keyword (`fn`, `class`, `struct`).
	StorageType,

	/// A type name or built-in type.
	Type,

	/// A class-like declaration name.
	Class,

	/// A function declaration name.
	Function,

	/// A function or method call name.
	FunctionCall,

	/// A variable name.
	Variable,

	/// A parameter name.
	Parameter,

	/// An object/struct key or property name.
	Property,

	/// A language constant (`true`, `null`, `None`).
	Constant,

	/// A numeric literal.
	Number,

	/// A string literal.
	String,

	/// An escape sequence inside a string.
	Escape,

	/// A regular-expression literal.
	Regex,

	/// An operator.
	Operator,

	/// Punctuation.
	Punctuation,

	/// A markup tag name.
	Tag,

	/// A markup attribute name.
	Attribute,

	/// A Markdown heading.
	Heading,

	/// Bold Markdown text.
	Bold,

	/// Italic Markdown text.
	Italic,

	/// Struck-through Markdown text.
	Strikethrough,

	/// A link label or URL.
	Link,

	/// Inline code or a fenced code block without a supported language.
	CodeSpan,

	/// A block quote.
	Quote,

	/// Inserted text.
	Inserted,

	/// Deleted text.
	Deleted,

	/// An invalid token.
	Invalid,
}

impl Scope {

	/// Every scope, used by `Resolve` for longest-prefix matching.
	pub const ALL:[Scope; 32] = [
		Scope::Default,

		Scope::Comment,

		Scope::CommentDocumentation,

		Scope::Keyword,

		Scope::KeywordControl,

		Scope::StorageType,

		Scope::Type,

		Scope::Class,

		Scope::Function,

		Scope::FunctionCall,

		Scope::Variable,

		Scope::Parameter,

		Scope::Property,

		Scope::Constant,

		Scope::Number,

		Scope::String,

		Scope::Escape,

		Scope::Regex,

		Scope::Operator,

		Scope::Punctuation,

		Scope::Tag,

		Scope::Attribute,

		Scope::Heading,

		Scope::Bold,

		Scope::Italic,

		Scope::Strikethrough,

		Scope::Link,

		Scope::CodeSpan,

		Scope::Quote,

		Scope::Inserted,

		Scope::Deleted,

		Scope::Invalid,
	];

	/// The TextMate-style scope name for this scope.
	pub fn Name(self) -> &'static str {
		match self {
			Scope::Default => "source",

			Scope::Comment => "comment",

			Scope::CommentDocumentation => "comment.block.documentation",

			Scope::Keyword => "keyword",

			Scope::KeywordControl => "keyword.control",

			Scope::StorageType => "storage.type",

			Scope::Type => "entity.name.type",

			Scope::Class => "entity.name.class",

			Scope::Function => "entity.name.function",

			Scope::FunctionCall => "entity.name.function.call",

			Scope::Variable => "variable.other",

			Scope::Parameter => "variable.parameter",

			Scope::Property => "support.type.property-name",

			Scope::Constant => "constant.language",

			Scope::Number => "constant.numeric",

			Scope::String => "string.quoted",

			Scope::Escape => "constant.character.escape",

			Scope::Regex => "string.regexp",

			Scope::Operator => "keyword.operator",

			Scope::Punctuation => "punctuation",

			Scope::Tag => "entity.name.tag",

			Scope::Attribute => "entity.other.attribute-name",

			Scope::Heading => "markup.heading",

			Scope::Bold => "markup.bold",

			Scope::Italic => "markup.italic",

			Scope::Strikethrough => "markup.strikethrough",

			Scope::Link => "markup.underline.link",

			Scope::CodeSpan => "markup.inline.raw",

			Scope::Quote => "markup.quote",

			Scope::Inserted => "markup.inserted",

			Scope::Deleted => "markup.deleted",

			Scope::Invalid => "invalid.illegal",
		}
	}
}

/// Maps a scope to its dark-plus foreground index and font-style bitmask.
pub fn StyleOf(Scope:Scope) -> Style {

	match Scope {
		Scope::Default | Scope::Operator | Scope::Punctuation => {
			Style { Foreground:FOREGROUND_DEFAULT, FontStyle:0 }
		},

		Scope::Comment | Scope::CommentDocumentation => {
			Style { Foreground:FOREGROUND_COMMENT, FontStyle:0 }
		},

		Scope::Keyword
		| Scope::KeywordControl
		| Scope::StorageType
		| Scope::Tag => Style { Foreground:FOREGROUND_KEYWORD, FontStyle:0 },

		Scope::Type | Scope::Class => {
			Style { Foreground:FOREGROUND_TYPE, FontStyle:0 }
		},

		Scope::Function | Scope::FunctionCall => {
			Style { Foreground:FOREGROUND_FUNCTION, FontStyle:0 }
		},

		Scope::Variable
		| Scope::Parameter
		| Scope::Property
		| Scope::Attribute => Style { Foreground:FOREGROUND_VARIABLE, FontStyle:0 },

		Scope::Constant => {
			Style { Foreground:FOREGROUND_CONSTANT, FontStyle:0 }
		},

		Scope::Number | Scope::Inserted => {
			Style { Foreground:FOREGROUND_NUMBER, FontStyle:0 }
		},

		Scope::String | Scope::CodeSpan => {
			Style { Foreground:FOREGROUND_STRING, FontStyle:0 }
		},

		Scope::Escape => Style { Foreground:FOREGROUND_ESCAPE, FontStyle:0 },

		Scope::Regex => Style { Foreground:FOREGROUND_REGEX, FontStyle:0 },

		Scope::Heading => {
			Style { Foreground:FOREGROUND_KEYWORD, FontStyle:FONT_STYLE_BOLD }
		},

		Scope::Bold => {
			Style { Foreground:FOREGROUND_DEFAULT, FontStyle:FONT_STYLE_BOLD }
		},

		Scope::Italic => {
			Style { Foreground:FOREGROUND_DEFAULT, FontStyle:FONT_STYLE_ITALIC }
		},

		Scope::Strikethrough => {
			Style {
				Foreground:FOREGROUND_DEFAULT,

				FontStyle:FONT_STYLE_STRIKETHROUGH,
			}
		},

		Scope::Link => {
			Style { Foreground:FOREGROUND_LINK, FontStyle:FONT_STYLE_UNDERLINE }
		},

		Scope::Quote => {
			Style { Foreground:FOREGROUND_COMMENT, FontStyle:FONT_STYLE_ITALIC }
		},

		Scope::Deleted | Scope::Invalid => {
			Style { Foreground:FOREGROUND_INVALID, FontStyle:0 }
		},
	}
}

/// Resolves a full TextMate-style scope name to its style by the longest
/// matching scope prefix.
///
/// `keyword.control.rust` matches `keyword.control` (the longest registered
/// prefix) before `keyword`; an unknown scope resolves to the default style.
pub fn Resolve(ScopeName:&str) -> Style {

	let mut Best:Option<(usize, Style)> = None;

	for Each in Scope::ALL {
		let Candidate = Each.Name();

		if ScopeName == Candidate
			|| (ScopeName.len() > Candidate.len()
				&& ScopeName.starts_with(Candidate)
				&& ScopeName.as_bytes().get(Candidate.len()) == Some(&b'.'))

		{
			let Better = match Best {
				Some((Length, _)) => Candidate.len() > Length,

				None => true,
			};

			if Better {
				Best = Some((Candidate.len(), StyleOf(Each)));
			}
		}
	}

	Best.map(|(_, Style)| Style)
		.unwrap_or(Style { Foreground:FOREGROUND_DEFAULT, FontStyle:0 })
}

/// Builds the `ColorMap` vector carried by `SyntaxHighlighting::Struct`.
pub fn ColorMapOf() -> Vec<String> {

	ColorMap.iter().map(|Color| (*Color).to_string()).collect()
}

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::CodeSpec: per-language tables for the code lexer
//!
//! ## Contract
//!
//! - `SpecOf(Language)` returns the keyword/type/constant tables and lexical
//!   flags for Rust, JavaScript, TypeScript, C, C++, C#, Java, Go and SQL, and
//!   `None` for languages handled by a dedicated lexer.
//! - `FunctionKeywords` and `TypeKeywords` are also members of `Keywords`, so a
//!   declaration keyword is always keyword-coloured and additionally marks the
//!   following identifier as a function/type name.
//! - `CaseInsensitive` makes keyword/type/constant lookup ignore ASCII case
//!   (SQL); all other languages match case-sensitively.
//! - Tables are static data: adding a keyword never changes the DTO shape.

use super::Languages::Language;

/// Lexical configuration for one code language.
pub struct Spec {

	/// Reserved words coloured as keywords.
	pub Keywords:&'static [&'static str],

	/// Built-in type names coloured as types.
	pub Types:&'static [&'static str],

	/// Language constants (`true`, `null`, `None`, ...).
	pub Constants:&'static [&'static str],

	/// Keywords whose next identifier is a function declaration name.
	pub FunctionKeywords:&'static [&'static str],

	/// Keywords whose next identifier is a type/class declaration name.
	pub TypeKeywords:&'static [&'static str],

	/// Line-comment prefixes.
	pub LineComments:&'static [&'static str],

	/// Block-comment `(open, close)` delimiter pairs.
	pub BlockComments:&'static [(&'static str, &'static str)],

	/// Whether block comments nest.
	pub NestedBlocks:bool,

	/// Whether keyword/type/constant lookup ignores ASCII case.
	pub CaseInsensitive:bool,

	/// Whether `'...'` strings escape a quote by doubling it and allow
	/// backslash-free multiline content (SQL).
	pub DoubledQuoteEscape:bool,

	/// Whether single-quoted strings may span lines.
	pub SingleQuoteMultiline:bool,

	/// Whether backticks delimit raw multi-line strings (Go).
	pub BacktickRaw:bool,

	/// Whether backticks delimit quoted identifiers (SQL).
	pub BacktickIdentifier:bool,

	/// Whether double quotes delimit quoted identifiers (SQL).
	pub DoubleQuoteIdentifier:bool,

	/// Whether `/.../` regex literals exist (JavaScript/TypeScript).
	pub RegexLiterals:bool,

	/// Whether backticks delimit template literals (JavaScript/TypeScript).
	pub TemplateLiterals:bool,

	/// Whether `"""..."""` triple-quoted strings exist (Java/C#).
	pub TripleDoubleQuotes:bool,
}

const RUST_KEYWORDS:&[&str] = &[
	"as",

	"async",

	"await",

	"break",

	"const",

	"continue",

	"crate",

	"dyn",

	"else",

	"enum",

	"extern",

	"fn",

	"for",

	"if",

	"impl",

	"in",

	"let",

	"loop",

	"match",

	"mod",

	"move",

	"mut",

	"pub",

	"ref",

	"return",

	"static",

	"struct",

	"super",

	"trait",

	"type",

	"unsafe",

	"use",

	"where",

	"while",

	"yield",

	"union",

	"macro_rules",
];

const RUST_TYPES:&[&str] = &[
	"bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8",

	"u16", "u32", "u64", "u128", "usize", "f32", "f64",
];

const RUST_CONSTANTS:&[&str] = &["true", "false", "self", "Self"];

const JAVASCRIPT_KEYWORDS:&[&str] = &[
	"async",

	"await",

	"break",

	"case",

	"catch",

	"class",

	"const",

	"continue",

	"debugger",

	"default",

	"delete",

	"do",

	"else",

	"export",

	"extends",

	"finally",

	"for",

	"from",

	"function",

	"get",

	"if",

	"import",

	"in",

	"instanceof",

	"let",

	"new",

	"of",

	"return",

	"set",

	"static",

	"switch",

	"throw",

	"try",

	"typeof",

	"var",

	"void",

	"while",

	"with",

	"yield",
];

const JAVASCRIPT_TYPES:&[&str] = &[
	"Array",

	"ArrayBuffer",

	"BigInt",

	"BigInt64Array",

	"BigUint64Array",

	"Boolean",

	"DataView",

	"Date",

	"Error",

	"EvalError",

	"Float32Array",

	"Float64Array",

	"Function",

	"Int8Array",

	"Int16Array",

	"Int32Array",

	"Intl",

	"JSON",

	"Map",

	"Math",

	"Number",

	"Object",

	"Promise",

	"Proxy",

	"RangeError",

	"ReferenceError",

	"Reflect",

	"RegExp",

	"Set",

	"SharedArrayBuffer",

	"String",

	"Symbol",

	"SyntaxError",

	"TypeError",

	"URIError",

	"Uint8Array",

	"Uint16Array",

	"Uint32Array",

	"WeakMap",

	"WeakSet",
];

const JAVASCRIPT_CONSTANTS:&[&str] = &[
	"true",

	"false",

	"null",

	"undefined",

	"NaN",

	"Infinity",

	"this",

	"super",

	"arguments",

	"globalThis",
];

const TYPESCRIPT_KEYWORDS:&[&str] = &[
	"abstract",

	"as",

	"async",

	"await",

	"break",

	"case",

	"catch",

	"class",

	"const",

	"continue",

	"debugger",

	"declare",

	"default",

	"delete",

	"do",

	"else",

	"enum",

	"export",

	"extends",

	"finally",

	"for",

	"from",

	"function",

	"get",

	"if",

	"implements",

	"import",

	"in",

	"infer",

	"instanceof",

	"interface",

	"is",

	"keyof",

	"let",

	"namespace",

	"new",

	"of",

	"override",

	"private",

	"protected",

	"public",

	"readonly",

	"return",

	"satisfies",

	"set",

	"static",

	"switch",

	"throw",

	"try",

	"type",

	"typeof",

	"var",

	"void",

	"while",

	"with",

	"yield",
];

const TYPESCRIPT_TYPES:&[&str] = &[
	"any", "bigint", "boolean", "never", "number", "object", "string",

	"symbol", "unknown", "void",
];

const C_KEYWORDS:&[&str] = &[
	"auto",

	"break",

	"case",

	"const",

	"continue",

	"default",

	"do",

	"else",

	"enum",

	"extern",

	"for",

	"goto",

	"if",

	"inline",

	"register",

	"restrict",

	"return",

	"sizeof",

	"static",

	"struct",

	"switch",

	"typedef",

	"union",

	"volatile",

	"while",

	"_Alignas",

	"_Alignof",

	"_Atomic",

	"_Bool",

	"_Complex",

	"_Generic",

	"_Imaginary",

	"_Noreturn",

	"_Static_assert",

	"_Thread_local",
];

const C_TYPES:&[&str] = &[
	"void",

	"char",

	"short",

	"int",

	"long",

	"float",

	"double",

	"signed",

	"unsigned",

	"size_t",

	"ssize_t",

	"ptrdiff_t",

	"int8_t",

	"int16_t",

	"int32_t",

	"int64_t",

	"uint8_t",

	"uint16_t",

	"uint32_t",

	"uint64_t",

	"bool",

	"FILE",
];

const C_CONSTANTS:&[&str] = &["NULL", "true", "false"];

const CPP_KEYWORDS:&[&str] = &[
	"alignas",

	"alignof",

	"and",

	"and_eq",

	"asm",

	"auto",

	"bitand",

	"bitor",

	"break",

	"case",

	"catch",

	"class",

	"co_await",

	"co_return",

	"co_yield",

	"compl",

	"concept",

	"const",

	"consteval",

	"constexpr",

	"constinit",

	"const_cast",

	"continue",

	"decltype",

	"default",

	"delete",

	"do",

	"dynamic_cast",

	"else",

	"enum",

	"explicit",

	"export",

	"extern",

	"final",

	"for",

	"friend",

	"goto",

	"if",

	"import",

	"inline",

	"module",

	"mutable",

	"namespace",

	"new",

	"noexcept",

	"not",

	"not_eq",

	"nullptr",

	"operator",

	"or",

	"or_eq",

	"override",

	"private",

	"protected",

	"public",

	"register",

	"reinterpret_cast",

	"requires",

	"restrict",

	"return",

	"sizeof",

	"static",

	"static_assert",

	"static_cast",

	"struct",

	"switch",

	"template",

	"this",

	"thread_local",

	"throw",

	"try",

	"typedef",

	"typeid",

	"typename",

	"union",

	"using",

	"virtual",

	"volatile",

	"wchar_t",

	"while",

	"xor",

	"xor_eq",
];

const CPP_TYPES:&[&str] = &[
	"bool",

	"char",

	"char8_t",

	"char16_t",

	"char32_t",

	"double",

	"float",

	"int",

	"long",

	"short",

	"signed",

	"unsigned",

	"void",

	"size_t",

	"string",

	"string_view",

	"wstring",

	"vector",

	"map",

	"unordered_map",

	"set",

	"unordered_set",

	"optional",

	"variant",

	"unique_ptr",

	"shared_ptr",

	"weak_ptr",

	"pair",

	"tuple",

	"array",

	"deque",

	"list",

	"stack",

	"queue",

	"priority_queue",

	"span",

	"std",

	"int8_t",

	"int16_t",

	"int32_t",

	"int64_t",

	"uint8_t",

	"uint16_t",

	"uint32_t",

	"uint64_t",
];

const CPP_CONSTANTS:&[&str] = &["true", "false", "nullptr", "NULL", "this"];

const CSHARP_KEYWORDS:&[&str] = &[
	"abstract",

	"as",

	"async",

	"await",

	"base",

	"bool",

	"break",

	"byte",

	"case",

	"catch",

	"char",

	"checked",

	"class",

	"const",

	"continue",

	"decimal",

	"default",

	"delegate",

	"do",

	"double",

	"dynamic",

	"else",

	"enum",

	"event",

	"explicit",

	"extern",

	"false",

	"finally",

	"fixed",

	"float",

	"for",

	"foreach",

	"get",

	"goto",

	"if",

	"implicit",

	"in",

	"init",

	"int",

	"interface",

	"internal",

	"is",

	"lock",

	"long",

	"namespace",

	"nameof",

	"new",

	"not",

	"null",

	"object",

	"operator",

	"or",

	"out",

	"override",

	"params",

	"partial",

	"private",

	"protected",

	"public",

	"readonly",

	"record",

	"ref",

	"return",

	"sbyte",

	"sealed",

	"set",

	"short",

	"sizeof",

	"stackalloc",

	"static",

	"string",

	"struct",

	"switch",

	"this",

	"throw",

	"true",

	"try",

	"typeof",

	"uint",

	"ulong",

	"unchecked",

	"unsafe",

	"ushort",

	"using",

	"value",

	"var",

	"virtual",

	"void",

	"volatile",

	"when",

	"where",

	"while",

	"with",

	"yield",
];

const CSHARP_TYPES:&[&str] = &[
	"Boolean",

	"Byte",

	"Char",

	"DateTime",

	"Decimal",

	"Dictionary",

	"Double",

	"Exception",

	"Guid",

	"IEnumerable",

	"IList",

	"ICollection",

	"Int32",

	"Int64",

	"List",

	"Object",

	"String",

	"Task",

	"TimeSpan",

	"nint",

	"nuint",
];

const CSHARP_CONSTANTS:&[&str] = &["true", "false", "null", "this", "base"];

const JAVA_KEYWORDS:&[&str] = &[
	"abstract",

	"assert",

	"boolean",

	"break",

	"byte",

	"case",

	"catch",

	"char",

	"class",

	"const",

	"continue",

	"default",

	"do",

	"double",

	"else",

	"enum",

	"extends",

	"final",

	"finally",

	"float",

	"for",

	"goto",

	"if",

	"implements",

	"import",

	"instanceof",

	"int",

	"interface",

	"long",

	"native",

	"new",

	"package",

	"permits",

	"private",

	"protected",

	"public",

	"record",

	"return",

	"sealed",

	"short",

	"static",

	"strictfp",

	"super",

	"switch",

	"synchronized",

	"this",

	"throw",

	"throws",

	"transient",

	"try",

	"var",

	"void",

	"volatile",

	"while",

	"yield",
];

const JAVA_TYPES:&[&str] = &[
	"ArrayList",

	"Boolean",

	"Byte",

	"Character",

	"Class",

	"Double",

	"Exception",

	"Float",

	"HashMap",

	"HashSet",

	"Integer",

	"List",

	"Long",

	"Map",

	"Object",

	"Optional",

	"Runnable",

	"RuntimeException",

	"Set",

	"Short",

	"Stream",

	"String",

	"Thread",

	"Throwable",
];

const JAVA_CONSTANTS:&[&str] = &["true", "false", "null", "this", "super"];

const GO_KEYWORDS:&[&str] = &[
	"break",

	"default",

	"func",

	"interface",

	"select",

	"case",

	"defer",

	"go",

	"map",

	"struct",

	"chan",

	"else",

	"goto",

	"package",

	"switch",

	"const",

	"fallthrough",

	"if",

	"range",

	"type",

	"continue",

	"for",

	"import",

	"return",

	"var",
];

const GO_TYPES:&[&str] = &[
	"any",

	"bool",

	"byte",

	"complex64",

	"complex128",

	"error",

	"float32",

	"float64",

	"int",

	"int8",

	"int16",

	"int32",

	"int64",

	"rune",

	"string",

	"uint",

	"uint8",

	"uint16",

	"uint32",

	"uint64",

	"uintptr",
];

const GO_CONSTANTS:&[&str] = &["true", "false", "nil", "iota"];

const SQL_KEYWORDS:&[&str] = &[
	"ADD",

	"ALL",

	"ALTER",

	"ANALYZE",

	"AND",

	"AS",

	"ASC",

	"AVG",

	"BEGIN",

	"BETWEEN",

	"BY",

	"CASCADE",

	"CASE",

	"CAST",

	"CHECK",

	"COALESCE",

	"COLUMN",

	"COMMIT",

	"CONSTRAINT",

	"COUNT",

	"CREATE",

	"CROSS",

	"DATABASE",

	"DECLARE",

	"DEFAULT",

	"DELETE",

	"DESC",

	"DISTINCT",

	"DROP",

	"ELSE",

	"END",

	"EXEC",

	"EXECUTE",

	"EXISTS",

	"EXPLAIN",

	"FETCH",

	"FIRST",

	"FOREIGN",

	"FROM",

	"FULL",

	"FUNCTION",

	"GRANT",

	"GROUP",

	"HAVING",

	"IF",

	"IN",

	"INDEX",

	"INNER",

	"INSERT",

	"INTO",

	"IS",

	"JOIN",

	"KEY",

	"LAST",

	"LEFT",

	"LIKE",

	"LIMIT",

	"MAX",

	"MIN",

	"NATURAL",

	"NEXT",

	"NOT",

	"NULLS",

	"OFFSET",

	"ON",

	"ONLY",

	"OR",

	"ORDER",

	"OUTER",

	"OVER",

	"PARTITION",

	"PRAGMA",

	"PRIMARY",

	"PROCEDURE",

	"REFERENCES",

	"RENAME",

	"REPLACE",

	"RESTRICT",

	"RETURNING",

	"REVOKE",

	"RIGHT",

	"ROLLBACK",

	"ROWS",

	"SCHEMA",

	"SELECT",

	"SET",

	"SUM",

	"TABLE",

	"TEMPORARY",

	"THEN",

	"TO",

	"TRANSACTION",

	"TRIGGER",

	"TRUNCATE",

	"UNION",

	"UNIQUE",

	"UPDATE",

	"USING",

	"VACUUM",

	"VALUES",

	"VIEW",

	"WHEN",

	"WHERE",

	"WINDOW",

	"WITH",
];

const SQL_TYPES:&[&str] = &[
	"BIGINT",

	"BIGSERIAL",

	"BLOB",

	"BOOL",

	"BOOLEAN",

	"BYTEA",

	"CHAR",

	"DATE",

	"DATETIME",

	"DECIMAL",

	"DOUBLE",

	"FLOAT",

	"INT",

	"INTEGER",

	"JSON",

	"JSONB",

	"NVARCHAR",

	"NUMERIC",

	"REAL",

	"SERIAL",

	"SMALLINT",

	"TEXT",

	"TIME",

	"TIMESTAMP",

	"TINYINT",

	"UUID",

	"VARCHAR",
];

const SQL_CONSTANTS:&[&str] = &["TRUE", "FALSE", "NULL"];

static RUST:Spec = Spec {

	Keywords:RUST_KEYWORDS,

	Types:RUST_TYPES,

	Constants:RUST_CONSTANTS,

	FunctionKeywords:&["fn"],

	TypeKeywords:&["struct", "enum", "trait", "type", "union", "impl"],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:true,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:false,
};

static JAVASCRIPT:Spec = Spec {

	Keywords:JAVASCRIPT_KEYWORDS,

	Types:JAVASCRIPT_TYPES,

	Constants:JAVASCRIPT_CONSTANTS,

	FunctionKeywords:&["function"],

	TypeKeywords:&["class", "extends"],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:true,

	TemplateLiterals:true,

	TripleDoubleQuotes:false,
};

static TYPESCRIPT:Spec = Spec {

	Keywords:TYPESCRIPT_KEYWORDS,

	Types:TYPESCRIPT_TYPES,

	Constants:JAVASCRIPT_CONSTANTS,

	FunctionKeywords:&["function"],

	TypeKeywords:&[
		"class",

		"extends",

		"interface",

		"enum",

		"type",

		"implements",

		"namespace",
	],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:true,

	TemplateLiterals:true,

	TripleDoubleQuotes:false,
};

static C:Spec = Spec {

	Keywords:C_KEYWORDS,

	Types:C_TYPES,

	Constants:C_CONSTANTS,

	FunctionKeywords:&[],

	TypeKeywords:&["struct", "enum", "union", "typedef"],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:false,
};

static CPP:Spec = Spec {

	Keywords:CPP_KEYWORDS,

	Types:CPP_TYPES,

	Constants:CPP_CONSTANTS,

	FunctionKeywords:&[],

	TypeKeywords:&[
		"class",

		"struct",

		"enum",

		"union",

		"namespace",

		"typedef",

		"typename",

		"using",
	],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:false,
};

static CSHARP:Spec = Spec {

	Keywords:CSHARP_KEYWORDS,

	Types:CSHARP_TYPES,

	Constants:CSHARP_CONSTANTS,

	FunctionKeywords:&[],

	TypeKeywords:&[
		"class",

		"struct",

		"interface",

		"enum",

		"record",

		"namespace",

		"delegate",
	],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:true,
};

static JAVA:Spec = Spec {

	Keywords:JAVA_KEYWORDS,

	Types:JAVA_TYPES,

	Constants:JAVA_CONSTANTS,

	FunctionKeywords:&[],

	TypeKeywords:&[
		"class",

		"interface",

		"enum",

		"record",

		"extends",

		"implements",
	],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:false,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:true,
};

static GO:Spec = Spec {

	Keywords:GO_KEYWORDS,

	Types:GO_TYPES,

	Constants:GO_CONSTANTS,

	FunctionKeywords:&["func"],

	TypeKeywords:&["struct", "interface", "type"],

	LineComments:&["//"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:false,

	DoubledQuoteEscape:false,

	SingleQuoteMultiline:false,

	BacktickRaw:true,

	BacktickIdentifier:false,

	DoubleQuoteIdentifier:false,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:false,
};

static SQL:Spec = Spec {

	Keywords:SQL_KEYWORDS,

	Types:SQL_TYPES,

	Constants:SQL_CONSTANTS,

	FunctionKeywords:&[],

	TypeKeywords:&[],

	LineComments:&["--"],

	BlockComments:&[("/*", "*/")],

	NestedBlocks:false,

	CaseInsensitive:true,

	DoubledQuoteEscape:true,

	SingleQuoteMultiline:true,

	BacktickRaw:false,

	BacktickIdentifier:true,

	DoubleQuoteIdentifier:true,

	RegexLiterals:false,

	TemplateLiterals:false,

	TripleDoubleQuotes:false,
};

/// Returns the code-lexer tables for `Language`, or `None` when the language
/// has a dedicated lexer.
pub fn SpecOf(Language:Language) -> Option<&'static Spec> {

	match Language {
		Language::Rust => Some(&RUST),

		Language::JavaScript => Some(&JAVASCRIPT),

		Language::TypeScript => Some(&TYPESCRIPT),

		Language::C => Some(&C),

		Language::Cpp => Some(&CPP),

		Language::CSharp => Some(&CSHARP),

		Language::Java => Some(&JAVA),

		Language::Go => Some(&GO),

		Language::SQL => Some(&SQL),

		_ => None,
	}
}

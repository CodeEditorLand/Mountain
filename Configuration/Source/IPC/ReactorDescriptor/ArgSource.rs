//! # ReactorDescriptor::ArgSource: where an argument is read from

/// Where an argument is read from the positional IPC argument list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArgumentSource {
	/// Read `arguments[index]`.
	Positional(usize),

	/// Read `arguments[0][name]` from the first argument object.
	Named(&'static str),

	/// Read `arguments[index][key]` from the argument object at `index`.
	Field { index: usize, key: &'static str },
}

#[test]
fn Sanitize_Removes_Line_Breaks() {

	assert_eq!(Sanitize::Fn("a\r\nb".to_string()), "a  b");
}

use super::super::Headers::Sanitize;

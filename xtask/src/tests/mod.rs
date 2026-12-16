use super::*;

fn spacing_failures(text: &str) -> Vec<(usize, &'static str)> {
    spacing::failures(text)
}

#[test]
fn doc_comment_spacing_flags_a_new_top_level_item() {
    let text = "const FIRST: u32 = 1;\n/// Second.\nconst SECOND: u32 = 2;\n";

    assert_eq!(spacing_failures(text).len(), 1);
}

#[test]
fn doc_comment_spacing_flags_a_struct_field() {
    let text = "struct Sample {\n    first: u32,\n    /// Second.\n    second: u32,\n}\n";

    assert_eq!(spacing_failures(text).len(), 1);
}

#[test]
fn doc_comment_spacing_flags_an_enum_variant() {
    let text = "enum Sample {\n    First,\n    /// Second.\n    Second,\n}\n";

    assert_eq!(spacing_failures(text).len(), 1);
}

#[test]
fn doc_comment_spacing_flags_a_field_attribute() {
    let text = "struct Sample {\n    first: u32,\n    #[serde(default)]\n    second: u32,\n}\n";

    assert_eq!(spacing_failures(text).len(), 1);
}

#[test]
fn ordinary_comment_after_a_statement_needs_a_blank_line() {
    let text = "fn sample() {\n    one();\n    // Explain.\n    two();\n}\n";

    assert_eq!(spacing_failures(text).len(), 1);
}

#[test]
fn doc_comment_spacing_allows_groups_attributes_and_openers() {
    let text = "const FIRST: u32 = 1;\n\n/// Second.\nconst SECOND: u32 = 2;\n\n#[derive(Debug)]\n/// Third.\nstruct Third;\n\nstruct Sample {\n    /// First.\n    first: u32,\n\n    #[serde(default)]\n    /// Second.\n    second: u32,\n\n    #[serde(default)]\n    #[serde(rename = \"third\")]\n    third: u32,\n}\n";

    assert!(spacing_failures(text).is_empty());
}

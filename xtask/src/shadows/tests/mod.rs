use super::*;

fn scan(files: &[(&str, &str)]) -> Vec<Failure> {
    let mut scanner = Scanner::new();

    for (path, text) in files {
        let file = syn::parse_file(text).expect("parse");
        scanner.file(Path::new(path), &file);
    }

    scanner.finish()
}

#[test]
fn flags_a_duplicate_string_mapping_table() {
    let first = "fn one(value: &str) -> u32 {\n    match value {\n        \"alpha\" => 1,\n        \"beta\" => 2,\n        _ => 0,\n    }\n}\n";
    let second = "fn two(value: &str) -> u32 {\n    match value {\n        \"alpha\" => 10,\n        \"beta\" => 20,\n        _ => 0,\n    }\n}\n";
    let failures = scan(&[("a.rs", first), ("b.rs", second)]);
    assert_eq!(failures.len(), 1);
    assert!(failures[0].message.contains("duplicate mapping table"));
}

#[test]
fn flags_a_generated_enum_spelling_branch() {
    let text = "fn selected(value: &str) -> bool {\n    value == \"msaa4\"\n}\n";
    let failures = scan(&[("apps/openfnv/src/main.rs", text)]);
    assert_eq!(failures.len(), 1);
    assert!(failures[0].message.contains("msaa4"));
}

#[test]
fn ignores_numeric_tables_with_shared_keys() {
    let first = "fn one(value: u16) -> u16 { match value { 0 => 1, 1 => 2, _ => 0 } }\n";
    let second = "fn two(value: u16) -> u16 { match value { 0 => 3, 1 => 4, _ => 0 } }\n";
    assert!(scan(&[("a.rs", first), ("b.rs", second)]).is_empty());
}

#[test]
fn ignores_enum_matches_and_test_modules() {
    let text = "fn label(mode: Mode) -> &'static str {\n    match mode {\n        Mode::Off => \"Off\",\n    }\n}\n\n#[cfg(test)]\nmod tests {\n    fn shadow(value: &str) -> bool { value == \"msaa4\" }\n}\n";
    assert!(scan(&[("apps/openfnv/src/main.rs", text)]).is_empty());
}

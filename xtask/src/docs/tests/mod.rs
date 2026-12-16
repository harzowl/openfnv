use super::*;

#[test]
fn flags_an_undocumented_private_function() {
    let file = syn::parse_file("fn helper() {}").expect("parse");

    assert_eq!(failures(&file).len(), 1);
}

#[test]
fn accepts_a_documented_function() {
    let file = syn::parse_file("/// Helper.\nfn helper() {}").expect("parse");

    assert!(failures(&file).is_empty());
}

#[test]
fn skips_test_functions() {
    let file = syn::parse_file("#[test]\nfn helper() {}").expect("parse");

    assert!(failures(&file).is_empty());
}

#[test]
fn skips_cfg_test_modules() {
    let file = syn::parse_file("#[cfg(test)]\nmod tests { fn helper() {} }").expect("parse");

    assert!(failures(&file).is_empty());
}

#[test]
fn flags_an_undocumented_field_and_variant() {
    let file = syn::parse_file("struct Sample { value: u32 }\nenum Kind { One }").expect("parse");

    assert_eq!(failures(&file).len(), 4);
}

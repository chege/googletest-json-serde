#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use gt::matcher::Matcher;
use jserde::json as j;

#[test]
fn pattern_works_without_std_in_caller_scope() {
    let _: Vec<u8> = Vec::new();
    assert!(j::pat!({"x": 1}).matches(&sj::json!({"x": 1})).is_match());
    assert!(
        j::matches_pattern!({"x": 1})
            .matches(&sj::json!({"x": 1}))
            .is_match()
    );
}

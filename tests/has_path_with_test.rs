use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

#[test]
fn has_path_with_matches_literal() -> Result<()> {
    let value = json!({"user": {"id": 7}});
    verify_that!(value, j::has_path_with!("user.id", eq(7)))
}

#[test]
fn has_path_with_matches_value() -> Result<()> {
    let value = json!({"user": {"meta": json!({"active": true})}});
    verify_that!(
        value,
        j::has_path_with!("user.meta", json!({"active": true}))
    )
}

#[test]
fn has_path_with_matches_with_matcher() -> Result<()> {
    let value = json!({"user": {"name": "Ada"}});
    verify_that!(value, j::has_path_with!("user.name", starts_with("A")))
}

#[test]
fn has_path_with_matches_with_borrowed_value() -> Result<()> {
    let value = json!({"user": {"id": 7}});
    let expected = json!(7);
    verify_that!(value, j::has_path_with!("user.id", &expected))
}

#[test]
fn has_path_with_matches_with_inline_borrowed_literal() -> Result<()> {
    verify_that!(
        json!({"user": {"active": true}}),
        j::has_path_with!("user.active", &json!(true))
    )
}

#[test]
fn has_path_with_matches_with_borrowed_path_and_value() -> Result<()> {
    let path = String::from("user.name");
    let name = json!("Ada");
    verify_that!(
        json!({"user": {"name": "Ada"}}),
        j::has_path_with!(&path, &name)
    )
}

#[test]
fn has_path_with_fails_on_missing_path() -> Result<()> {
    let value = json!({"user": {"name": "Ada"}});
    verify_that!(value, not(j::has_path_with!("user.id", eq(1))))
}

#[test]
fn has_path_with_fails_on_mismatch() -> Result<()> {
    let value = json!({"user": {"id": 7}});
    verify_that!(value, not(j::has_path_with!("user.id", eq("seven"))))
}

#[test]
fn has_path_with_fails_on_mismatch_with_borrowed_value() -> Result<()> {
    let value = json!({"user": {"id": 7}});
    let wrong = json!(8);
    verify_that!(value, not(j::has_path_with!("user.id", &wrong)))
}

#[test]
fn has_path_with_supports_escaped_dot_paths() -> Result<()> {
    let value = json!({"user.name": {"id": 1}});
    verify_that!(value, j::has_path_with!(r"user\.name.id", eq(1)))
}

#[test]
fn has_path_with_supports_escaped_backslash_paths() -> Result<()> {
    let value = json!({"user\\name": {"id": 1}});
    verify_that!(value, j::has_path_with!(r"user\\name.id", eq(1)))
}

#[test]
fn has_path_with_supports_numeric_object_keys() -> Result<()> {
    let value = json!({"0": "zero"});
    verify_that!(value, j::has_path_with!("0", eq("zero")))
}

#[test]
fn has_path_with_supports_noncanonical_numeric_object_keys() -> Result<()> {
    let value = json!({"00": "zero", "+0": "also zero"});
    verify_that!(value, j::has_path_with!("00", "zero"))?;
    verify_that!(value, j::has_path_with!("+0", "also zero"))
}

#[test]
fn has_path_with_rejects_noncanonical_array_indices() -> Result<()> {
    let value = json!({"items": [10, 20]});
    for path in ["items.00", "items.+0", "items.01", "items.+1"] {
        verify_that!(value, not(j::has_path_with!(path, j::is_number())))?;
        verify_that!(value, not(j::has_paths(&[path])))?;
    }
    verify_that!(value, j::has_path_with!("items.0", 10))?;
    verify_that!(value, j::has_path_with!("items.1", 20))
}

#[test]
fn has_path_with_supports_root_arrays() -> Result<()> {
    verify_that!(json!([{"id": 7}]), j::has_path_with!("0.id", 7))
}

#[test]
fn has_path_with_reports_missing_root_array_path() -> Result<()> {
    let result = verify_that!(json!([42]), j::has_path_with!("1", 42));
    verify_that!(
        result,
        err(displays_as(contains_substring("missing path `1`")))
    )
}

#[test]
fn has_path_with_handles_nested_array_indices() -> Result<()> {
    let value = json!({"items": [ {"id": 1}, {"id": 2, "name": "two"} ]});
    verify_that!(value, j::has_path_with!("items.1.name", eq("two")))
}

#[test]
fn has_path_with_reports_invalid_path() -> Result<()> {
    let result = verify_that!(json!({"id": 1}), j::has_path_with!("foo..bar", eq(1)));
    verify_that!(
        result,
        err(displays_as(contains_substring("empty segment")))
    )
}

#[test]
fn has_path_with_reports_missing_path() -> Result<()> {
    let result = verify_that!(
        json!({"user": {"id": 1}}),
        j::has_path_with!("user.name", eq("Ada"))
    );
    verify_that!(
        result,
        err(displays_as(contains_substring("missing path `user.name`")))
    )
}

#[test]
fn has_path_with_reports_non_object() -> Result<()> {
    let result = verify_that!(json!(true), j::has_path_with!("user.id", eq(1)));
    verify_that!(
        result,
        err(displays_as(contains_substring("which is a JSON boolean")))
    )
}

#[test]
fn has_path_with_not_describe_no_match() -> Result<()> {
    let result = verify_that!(
        json!({"user": {"id": 1}}),
        not(j::has_path_with!("user.id", eq(1)))
    );
    verify_that!(
        result,
        err(displays_as(contains_substring(
            "has path `user.id` whose value does not match"
        )))
    )
}

#[test]
fn has_path_with_negation_explains_matching_value() -> Result<()> {
    let result = verify_that!(json!({"x": 1}), not(j::has_path_with!("x", 1)));
    verify_that!(
        result,
        err(displays_as(contains_substring(
            "which is equal to Number(1)"
        )))
    )
}

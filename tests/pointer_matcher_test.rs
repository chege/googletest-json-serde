use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

#[test]
fn pointer_lookup_handles_empty_keys_and_escapes() -> Result<()> {
    let value = json!({"": {"": {"a/b": {"~": 7, "~1": "literal"}}, "00": 4}});
    verify_that!(value, j::has_pointer_with!("///a~1b/~0", 7))?;
    verify_that!(value, j::has_pointer_with!("///a~1b/~01", "literal"))?;
    verify_that!(value, j::has_pointer_with!("//00", 4))?;
    verify_that!(value, j::has_pointer_with!("/", j::is_object()))
}

#[test]
fn pointer_lookup_handles_root_arrays_and_matchers() -> Result<()> {
    let value = json!([{"": "Ada"}, 42]);
    verify_that!(value, j::has_pointer_with!("", json!([{"": "Ada"}, 42])))?;
    verify_that!(value, j::has_pointer_with!("/0/", starts_with("A")))?;
    verify_that!(json!(null), j::has_pointer_with!("", j::is_null()))?;
    verify_that!(
        json!([{"id": 1}, {"id": 2}]),
        j::each!(j::has_pointer_with!("/id", j::is_number()))
    )
}

#[test]
fn pointer_lookup_rejects_missing_and_noncanonical_array_indices() -> Result<()> {
    let value = json!({"items": [10], "00": "object key"});
    for pointer in ["/items/1", "/items/00", "/items/+0", "/items/-", "/items/"] {
        verify_that!(value, not(j::has_pointer_with!(pointer, j::is_not_null())))?;
        verify_that!(value, not(j::has_pointers(&[pointer])))?;
    }
    verify_that!(value, j::has_pointer_with!("/00", "object key"))?;
    verify_that!(json!(1), not(j::has_pointer_with!("/x", 1)))?;
    let result = verify_that!(value, j::has_pointer_with!("/items/1", 10));
    verify_that!(
        result,
        err(displays_as(contains_substring(
            "missing pointer `/items/1`"
        )))
    )
}

#[test]
fn pointer_matchers_reject_invalid_syntax() -> Result<()> {
    let value = json!({"a": 1, "~2": 2});
    for pointer in ["a", "#/a", "/~", "/~2", "/~~0"] {
        verify_that!(value, not(j::has_pointer_with!(pointer, j::is_not_null())))?;
        verify_that!(value, not(j::has_pointers(&[pointer])))?;
        verify_that!(value, not(j::has_only_pointers(&[pointer])))?;
    }
    let result = verify_that!(value, j::has_pointer_with!("/~2", 2));
    verify_that!(
        result,
        err(displays_as(contains_substring("invalid pointer")))
    )?;
    let result = verify_that!(value, j::has_pointers(&["/~2"]));
    verify_that!(
        result,
        err(displays_as(contains_substring("invalid pointers")))
    )
}

#[test]
fn pointer_sets_include_root_intermediates_and_empty_keys() -> Result<()> {
    let value = json!({"": {"": [1, {}]}, "a/b": {"~": []}});
    let all = ["", "/", "//", "///0", "///1", "/a~1b", "/a~1b/~0"];
    verify_that!(value, j::has_pointers(&["///1", "/a~1b/~0"]))?;
    verify_that!(value, j::has_only_pointers(&all))?;
    verify_that!(value, not(j::has_only_pointers(&["", "/", "//"])))?;
    verify_that!(value, not(j::has_pointers(&["///missing"])))?;
    verify_that!(json!({}), j::has_only_pointers(&["", ""]))?;
    verify_that!(json!([]), j::has_only_pointers(&[""]))?;
    verify_that!(json!(42), j::has_only_pointers(&[""]))?;
    verify_that!(json!(42), j::has_pointers(&[]))?;
    verify_that!(json!(42), not(j::has_only_pointers(&[])))
}

#[test]
fn pointer_set_diagnostics_escape_and_distinguish_root() -> Result<()> {
    let result = verify_that!(
        json!({"": 1, "a/b": 2, "~": 3}),
        j::has_only_pointers(&["/missing"])
    );
    verify_that!(
        result,
        err(displays_as(all![
            contains_substring("missing pointers [\"/missing\"]"),
            contains_substring("extra pointers [\"\", \"/\", \"/a~1b\", \"/~0\"]")
        ]))
    )
}

#[test]
fn dot_path_empty_segments_remain_invalid() -> Result<()> {
    let value = json!({"": {"": 1}});
    for path in ["", ".", "a..b"] {
        verify_that!(value, not(j::has_path_with!(path, j::is_not_null())))?;
        verify_that!(value, not(j::has_paths(&[path])))?;
        verify_that!(value, not(j::has_only_paths(&[path])))?;
    }
    Ok(())
}

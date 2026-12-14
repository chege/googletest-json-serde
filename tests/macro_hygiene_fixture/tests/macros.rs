use gt::matcher::Matcher;
use jserde::json as j;
use sj::json;

#[allow(dead_code)]
struct Vec;

macro_rules! check {
    ($actual:expr, $matcher:expr) => {
        assert!($matcher.matches(&$actual).is_match())
    };
}

#[test]
#[allow(deprecated)]
fn renamed_dependencies_and_shadowed_types_work() {
    check!(json!([1, 2, 3]), j::len!(3));
    check!(json!([1, 2, 3]), j::len!(gt::matchers::ge(2)));
    assert!(!j::len!(3).matches(&json!([1, 2])).is_match());
    check!(json!({"x": 1}), j::pat!({"x": 1}));
    assert!(!j::pat!({"x": 1}).matches(&json!({"x": 2})).is_match());
    check!(
        json!({"a": {"b": [1, null]}}),
        j::matches_pattern!({"a": {"b": [1, null]}})
    );
    check!(json!([[1, "x"]]), j::each!([1, "x"]));
    check!(json!([1, "x"]), j::elements_are![1, "x"]);
    check!(json!([1, "x"]), j::unordered_elements_are!["x", 1]);
    check!(json!([1, "x"]), j::contains_each!["x"]);
    check!(json!([1]), j::is_contained_in![1, "x"]);
    check!(json!([1]), j::subset_of![1, "x"]);
    check!(json!([1, "x"]), j::superset_of![1]);
    check!(json!(1), j::primitive!(gt::matchers::eq(1)));
    check!(json!(1), j::value!(gt::matchers::eq(1)));
    check!(json!({"x": 1}), j::has_path_with!("x", 1));
    check!(json!({}), j::pat!({"x": j::optional!(1)}));
}

#[test]
fn caller_names_and_expressions_are_preserved() {
    let fields = 1;
    let strict = 2;
    let values = 3;
    let calls = std::cell::Cell::new(0);
    check!(
        json!({"x": 1, "y": 2, "z": [3]}),
        j::pat!({
            "x": ({ calls.set(calls.get() + 1); fields }),
            "y": strict,
            "z": [values],
        })
    );
    assert_eq!(calls.get(), 1);
}

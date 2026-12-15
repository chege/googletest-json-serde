use crate::matcher_support::path::{PathSegment, collect_paths};
use crate::matchers::__internal_unstable_do_not_depend_on_these::JsonPredicateMatcher;
use googletest::description::Description;
use serde_json::Value;
use std::collections::BTreeSet;

type Pointer = Vec<PathSegment>;

fn parse_pointer(pointer: &str) -> Result<Pointer, String> {
    if pointer.is_empty() {
        return Ok(Vec::new());
    }
    let Some(rest) = pointer.strip_prefix('/') else {
        return Err(format!("{pointer:?}: pointer must start with '/'"));
    };
    rest.split('/')
        .map(|token| {
            let mut decoded = String::new();
            let mut chars = token.chars();
            while let Some(ch) = chars.next() {
                if ch == '~' {
                    match chars.next() {
                        Some('0') => decoded.push('~'),
                        Some('1') => decoded.push('/'),
                        _ => return Err(format!("{pointer:?}: invalid '~' escape")),
                    }
                } else {
                    decoded.push(ch);
                }
            }
            Ok(PathSegment::KeyOrIndex(decoded))
        })
        .collect()
}

fn format_pointer(pointer: &[PathSegment]) -> String {
    let mut result = String::new();
    for PathSegment::KeyOrIndex(token) in pointer {
        result.push('/');
        result.push_str(&token.replace('~', "~0").replace('/', "~1"));
    }
    result
}

fn collect_pointers(value: &Value) -> BTreeSet<Pointer> {
    let mut pointers = collect_paths(value);
    pointers.insert(Vec::new());
    pointers
}

/// Matches the value at an RFC 6901 JSON Pointer against a literal or matcher.
///
/// The empty pointer selects the root; `/` selects an empty object key.
/// Escape `~` as `~0` and `/` as `~1`. Array indices must be canonical
/// decimal numbers without leading zeroes.
///
/// ```
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!({"": {"a/b": 7}}), j::has_pointer_with!("//a~1b", 7));
/// assert_that!(json!([1, 2]), j::has_pointer_with!("", j::is_array()));
/// ```
///
/// Invalid pointers, missing locations, and mismatched values do not match.
#[macro_export]
#[doc(hidden)]
macro_rules! __json_has_pointer_with {
    ($pointer:expr, $matcher:expr) => {{
        $crate::matchers::__internal_unstable_do_not_depend_on_these::JsonPointerWithMatcher::new(
            $pointer,
            $crate::matchers::__internal_unstable_do_not_depend_on_these::IntoJsonMatcher::into_json_matcher($matcher),
        )
    }};
}

/// Matches a JSON value containing all specified RFC 6901 pointers.
///
/// The set includes the root pointer `""` and every intermediate and leaf
/// location, including empty containers. Extra locations are allowed.
///
/// ```
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!({"": [7]}), j::has_pointers(&["", "/", "//0"]));
/// ```
///
/// Invalid pointers or missing locations do not match.
pub fn has_pointers(
    pointers: &[&str],
) -> JsonPredicateMatcher<impl Fn(&Value) -> bool, String, String> {
    pointer_set_matcher(pointers, false)
}

/// Matches a JSON value whose complete set of RFC 6901 pointers equals the
/// specified set. The root pointer `""` is always part of the set.
///
/// ```
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!({"": 7}), j::has_only_pointers(&["", "/"]));
/// ```
///
/// Invalid pointers, missing locations, or extra locations do not match.
pub fn has_only_pointers(
    pointers: &[&str],
) -> JsonPredicateMatcher<impl Fn(&Value) -> bool, String, String> {
    pointer_set_matcher(pointers, true)
}

fn pointer_set_matcher(
    pointers: &[&str],
    exact: bool,
) -> JsonPredicateMatcher<impl Fn(&Value) -> bool, String, String> {
    let mut expected = BTreeSet::new();
    let mut errors = Vec::new();
    for pointer in pointers {
        match parse_pointer(pointer) {
            Ok(pointer) => {
                expected.insert(pointer);
            }
            Err(error) => errors.push(error),
        }
    }
    let description = if exact { "exactly" } else { "at least" };
    let expected_desc = format!("a JSON value with {description} pointers {pointers:?}");
    let negative_desc = format!("does not have {description} pointers {pointers:?}");
    JsonPredicateMatcher::new(
        {
            let expected = expected.clone();
            let errors = errors.clone();
            move |value| {
                if !errors.is_empty() {
                    return false;
                }
                let actual = collect_pointers(value);
                if exact {
                    actual == expected
                } else {
                    expected.is_subset(&actual)
                }
            }
        },
        expected_desc,
        negative_desc,
    )
    .with_explain_fn(move |value| {
        if !errors.is_empty() {
            return Description::new().text(format!("invalid pointers {errors:?}"));
        }
        let actual = collect_pointers(value);
        let missing: Vec<_> = expected
            .difference(&actual)
            .map(|p| format_pointer(p))
            .collect();
        let extra: Vec<_> = if exact {
            actual
                .difference(&expected)
                .map(|p| format_pointer(p))
                .collect()
        } else {
            Vec::new()
        };
        match (missing.is_empty(), extra.is_empty()) {
            (false, false) => Description::new().text(format!(
                "missing pointers {missing:?}, extra pointers {extra:?}"
            )),
            (false, true) => Description::new().text(format!("missing pointers {missing:?}")),
            (true, false) => Description::new().text(format!("extra pointers {extra:?}")),
            (true, true) => Description::new(),
        }
    })
}

#[doc(hidden)]
pub mod internal {
    use super::{Pointer, parse_pointer};
    use crate::matcher_support::path::PathSegment;
    use crate::matchers::json_matcher::internal::JsonMatcher;
    use googletest::description::Description;
    use googletest::matcher::{Matcher, MatcherBase, MatcherResult};
    use serde_json::Value;

    #[derive(MatcherBase)]
    pub struct JsonPointerWithMatcher {
        raw: String,
        pointer: Result<Pointer, String>,
        matcher: Box<dyn JsonMatcher>,
    }

    impl JsonPointerWithMatcher {
        pub fn new(pointer: &str, matcher: Box<dyn JsonMatcher>) -> Self {
            Self {
                raw: pointer.to_string(),
                pointer: parse_pointer(pointer),
                matcher,
            }
        }

        fn find_leaf<'a>(&self, value: &'a Value) -> Option<&'a Value> {
            let mut current = value;
            for PathSegment::KeyOrIndex(token) in self.pointer.as_ref().ok()? {
                current = match current {
                    Value::Object(map) => map.get(token)?,
                    Value::Array(array) => {
                        if token.is_empty()
                            || !token.bytes().all(|b| b.is_ascii_digit())
                            || (token.starts_with('0') && token.len() > 1)
                        {
                            return None;
                        }
                        array.get(token.parse::<usize>().ok()?)?
                    }
                    _ => return None,
                };
            }
            Some(current)
        }
    }

    impl Matcher<&Value> for JsonPointerWithMatcher {
        fn matches(&self, value: &Value) -> MatcherResult {
            match self.find_leaf(value) {
                Some(leaf) => self.matcher.matches(leaf),
                None => MatcherResult::NoMatch,
            }
        }

        fn describe(&self, result: MatcherResult) -> Description {
            let relation = if result == MatcherResult::Match {
                "matches"
            } else {
                "does not match"
            };
            format!("has pointer `{}` whose value {relation}", self.raw).into()
        }

        fn explain_match(&self, value: &Value) -> Description {
            if let Err(error) = &self.pointer {
                return Description::new().text(format!("invalid pointer {error}"));
            }
            let Some(leaf) = self.find_leaf(value) else {
                return Description::new().text(format!("missing pointer `{}`", self.raw));
            };
            if self.matcher.matches(leaf) == MatcherResult::Match {
                return Description::new()
                    .text(format!("pointer `{}` has matching value {leaf}", self.raw));
            }
            self.matcher.explain_match(leaf)
        }
    }

    impl JsonMatcher for JsonPointerWithMatcher {}
}

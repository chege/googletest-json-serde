//! JSON predicate matchers for googletest assertions.
//!
//! # Examples
//! ```rust
//! # use googletest::prelude::*;
//! # use googletest_json_serde::json as j;
//! # use serde_json::json;
//! assert_that!(json!("hi"), j::is_string());
//! ```

use crate::matchers::__internal_unstable_do_not_depend_on_these;
use crate::matchers::__internal_unstable_do_not_depend_on_these::JsonPredicateMatcher;
use googletest::description::Description;
use serde_json::Value;

/// Builds a JSON matcher from an arbitrary predicate function.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// let positive = j::predicate(|v| v.as_i64().is_some_and(|n| n > 0));
/// verify_that!(json!(42), &positive);
/// assert_that!(json!(-1), not(&positive));
/// ```
pub fn predicate<P>(
    predicate: P,
) -> JsonPredicateMatcher<
    P,
    __internal_unstable_do_not_depend_on_these::NoDescription,
    __internal_unstable_do_not_depend_on_these::NoDescription,
>
where
    P: Fn(&Value) -> bool,
{
    JsonPredicateMatcher::new(
        predicate,
        __internal_unstable_do_not_depend_on_these::NoDescription,
        __internal_unstable_do_not_depend_on_these::NoDescription,
    )
}
/// Matches JSON null values.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(null), j::is_null());
/// assert_that!(json!("value"), not(j::is_null()));
/// ```
pub fn is_null() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(|v| v.is_null(), "JSON null", "which is not JSON null")
        .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}
/// Matches JSON values that are not null.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!("text"), j::is_not_null());
/// assert_that!(json!(null), not(j::is_not_null()));
/// ```
pub fn is_not_null() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(|v| !v.is_null(), "not JSON null", "which is JSON null")
        .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches JSON values that are not null.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!("ok"), j::any_value());
/// assert_that!(json!(null), not(j::any_value()));
/// ```
#[deprecated(since = "0.2.2", note = "Use `is_not_null` instead")]
pub fn any_value() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(|v| !v.is_null(), "any JSON value", "is not any JSON value")
        .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches JSON string values.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!("hi"), j::is_string());
/// assert_that!(json!(true), not(j::is_string()));
/// ```
pub fn is_string() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.is_string(),
        "a JSON string",
        "which is not a JSON string",
    )
    .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches an empty JSON string (`""`).
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(""), j::is_empty_string());
/// assert_that!(json!("hi"), not(j::is_empty_string()));
/// ```
pub fn is_empty_string() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str>
{
    JsonPredicateMatcher::new(
        |v| v.as_str().is_some_and(|s| s.is_empty()),
        "an empty JSON string",
        "which is not an empty JSON string",
    )
    .with_explain_fn(|v| {
        if v.is_string() {
            Description::new().text("which is a non-empty JSON string")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches a non-empty JSON string.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!("hi"), j::is_non_empty_string());
/// assert_that!(json!(""), not(j::is_non_empty_string()));
/// ```
pub fn is_non_empty_string()
-> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.as_str().is_some_and(|s| !s.is_empty()),
        "a non-empty JSON string",
        "which is not a non-empty JSON string",
    )
    .with_explain_fn(|v| {
        if v.is_string() {
            Description::new().text("which is an empty JSON string")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches JSON number values.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(3.14), j::is_number());
/// assert_that!(json!("three"), not(j::is_number()));
/// ```
pub fn is_number() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.is_number(),
        "a JSON number",
        "which is not a JSON number",
    )
    .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches JSON numbers that are integers.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(42), j::is_integer());
/// assert_that!(json!(3.14), not(j::is_integer()));
/// ```
pub fn is_integer() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| matches!(v, Value::Number(n) if n.is_i64() || n.is_u64()),
        "an integer JSON number",
        "which is not an integer JSON number",
    )
    .with_explain_fn(|v| match v {
        Value::Number(n) if n.is_i64() || n.is_u64() => {
            Description::new().text("which is an integer JSON number")
        }
        Value::Number(_) => Description::new().text("which is a non-integer JSON number"),
        _ => __internal_unstable_do_not_depend_on_these::describe_json_type(v),
    })
}

/// Matches JSON numbers whose fractional part is zero (e.g., `2` or `2.0`).
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(2.0), j::is_whole_number());
/// assert_that!(json!(2.5), not(j::is_whole_number()));
/// ```
pub fn is_whole_number() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str>
{
    JsonPredicateMatcher::new(
        |v| match v {
            Value::Number(n) => {
                if n.is_i64() || n.is_u64() {
                    true
                } else {
                    n.as_f64()
                        .is_some_and(|f| f.is_finite() && f.fract() == 0.0)
                }
            }
            _ => false,
        },
        "a JSON number with no fractional part",
        "which is not a JSON number with no fractional part",
    )
    .with_explain_fn(|v| {
        if matches!(v, Value::Number(_)) {
            Description::new().text("which is a JSON number with a fractional part")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches JSON numbers that have a non-zero fractional part.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(3.5), j::is_fractional_number());
/// assert_that!(json!(3), not(j::is_fractional_number()));
/// assert_that!(json!(3.0), not(j::is_fractional_number()));
/// ```
pub fn is_fractional_number()
-> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| match v {
            Value::Number(n) => {
                if n.is_i64() || n.is_u64() {
                    return false;
                }
                n.as_f64()
                    .is_some_and(|f| f.is_finite() && f.fract() != 0.0)
            }
            _ => false,
        },
        "a JSON number with a fractional part",
        "which is not a JSON number with a fractional part",
    )
    .with_explain_fn(|v| {
        if matches!(v, Value::Number(_)) {
            Description::new().text("which is a JSON number without a fractional part")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches JSON boolean values.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(true), j::is_boolean());
/// assert_that!(json!(0), not(j::is_boolean()));
/// ```
pub fn is_boolean() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.is_boolean(),
        "a JSON boolean",
        "which is not a JSON boolean",
    )
    .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches the JSON boolean `true` value.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(true), j::is_true());
/// assert_that!(json!(false), not(j::is_true()));
/// ```
pub fn is_true() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| matches!(v, Value::Bool(true)),
        "JSON true",
        "which is not JSON true",
    )
    .with_explain_fn(|v| match v {
        Value::Bool(false) => Description::new().text("which is JSON false"),
        _ => __internal_unstable_do_not_depend_on_these::describe_json_type(v),
    })
}

/// Matches the JSON boolean `false` value.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!(false), j::is_false());
/// assert_that!(json!(true), not(j::is_false()));
/// ```
pub fn is_false() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| matches!(v, Value::Bool(false)),
        "JSON false",
        "which is not JSON false",
    )
    .with_explain_fn(|v| match v {
        Value::Bool(true) => Description::new().text("which is JSON true"),
        _ => __internal_unstable_do_not_depend_on_these::describe_json_type(v),
    })
}

/// Matches JSON array values.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!([1, 2]), j::is_array());
/// assert_that!(json!({"a":1}), not(j::is_array()));
/// ```
pub fn is_array() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.is_array(),
        "a JSON array",
        "which is not a JSON array",
    )
    .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches an empty JSON array (`[]`).
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!([]), j::is_empty_array());
/// assert_that!(json!([1]), not(j::is_empty_array()));
/// ```
pub fn is_empty_array() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str>
{
    JsonPredicateMatcher::new(
        |v| v.as_array().is_some_and(|a| a.is_empty()),
        "an empty JSON array",
        "which is not an empty JSON array",
    )
    .with_explain_fn(|v| {
        if v.is_array() {
            Description::new().text("which is a non-empty JSON array")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches a non-empty JSON array.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!([1]), j::is_non_empty_array());
/// assert_that!(json!([]), not(j::is_non_empty_array()));
/// ```
pub fn is_non_empty_array()
-> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.as_array().is_some_and(|a| !a.is_empty()),
        "a non-empty JSON array",
        "which is not a non-empty JSON array",
    )
    .with_explain_fn(|v| {
        if v.is_array() {
            Description::new().text("which is an empty JSON array")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches JSON object values.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!({"a": 1}), j::is_object());
/// assert_that!(json!(null), not(j::is_object()));
/// ```
pub fn is_object() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.is_object(),
        "a JSON object",
        "which is not a JSON object",
    )
    .with_explain_fn(__internal_unstable_do_not_depend_on_these::describe_json_type)
}

/// Matches an empty JSON object (`{}`).
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!({}), j::is_empty_object());
/// assert_that!(json!({"a":1}), not(j::is_empty_object()));
/// ```
pub fn is_empty_object() -> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str>
{
    JsonPredicateMatcher::new(
        |v| v.as_object().is_some_and(|o| o.is_empty()),
        "an empty JSON object",
        "which is not an empty JSON object",
    )
    .with_explain_fn(|v| {
        if v.is_object() {
            Description::new().text("which is a non-empty JSON object")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

/// Matches a non-empty JSON object.
///
/// # Examples
///
/// ```rust
/// # use googletest::prelude::*;
/// # use googletest_json_serde::json as j;
/// # use serde_json::json;
/// assert_that!(json!({"a": 1}), j::is_non_empty_object());
/// assert_that!(json!({}), not(j::is_non_empty_object()));
/// ```
pub fn is_non_empty_object()
-> JsonPredicateMatcher<impl Fn(&Value) -> bool, &'static str, &'static str> {
    JsonPredicateMatcher::new(
        |v| v.as_object().is_some_and(|o| !o.is_empty()),
        "a non-empty JSON object",
        "which is not a non-empty JSON object",
    )
    .with_explain_fn(|v| {
        if v.is_object() {
            Description::new().text("which is an empty JSON object")
        } else {
            __internal_unstable_do_not_depend_on_these::describe_json_type(v)
        }
    })
}

// Path-based matchers live in `path_matcher.rs`.

#[doc(hidden)]
pub mod internal {
    use googletest::description::Description;
    use googletest::matcher::MatcherResult::{Match, NoMatch};
    use googletest::matcher::{Matcher, MatcherBase, MatcherResult};
    use serde_json::Value;

    /// Trait for types that can provide a description string.
    pub trait PredicateDescription {
        fn to_description(self) -> String;
    }

    impl PredicateDescription for &'static str {
        fn to_description(self) -> String {
            self.to_string()
        }
    }

    impl PredicateDescription for String {
        fn to_description(self) -> String {
            self
        }
    }

    impl<F> PredicateDescription for F
    where
        F: Fn() -> String,
    {
        fn to_description(self) -> String {
            self()
        }
    }
    /// Sentinel type for missing descriptions.
    #[derive(Clone, Copy, Debug)]
    pub struct NoDescription;
    impl PredicateDescription for NoDescription {
        fn to_description(self) -> String {
            String::new()
        }
    }

    /// Type alias for the explain function to reduce type complexity.
    type ExplainFn = Box<dyn Fn(&Value) -> Description>;

    #[derive(MatcherBase)]
    pub struct JsonPredicateMatcher<P, D1 = NoDescription, D2 = NoDescription>
    where
        P: Fn(&Value) -> bool,
        D1: PredicateDescription,
        D2: PredicateDescription,
    {
        predicate: P,
        positive_description: D1,
        negative_description: D2,
        explain_fn: Option<ExplainFn>,
    }

    impl<P, D1, D2> JsonPredicateMatcher<P, D1, D2>
    where
        P: Fn(&Value) -> bool,
        D1: PredicateDescription,
        D2: PredicateDescription,
    {
        pub fn new(predicate: P, positive_description: D1, negative_description: D2) -> Self {
            Self {
                predicate,
                positive_description,
                negative_description,
                explain_fn: None,
            }
        }

        pub fn with_description<D1b, D2b>(
            self,
            positive_description: D1b,
            negative_description: D2b,
        ) -> JsonPredicateMatcher<P, D1b, D2b>
        where
            D1b: PredicateDescription,
            D2b: PredicateDescription,
        {
            JsonPredicateMatcher {
                predicate: self.predicate,
                positive_description,
                negative_description,
                explain_fn: self.explain_fn,
            }
        }

        pub fn with_explain_fn<F>(mut self, f: F) -> Self
        where
            F: Fn(&Value) -> Description + 'static,
        {
            self.explain_fn = Some(Box::new(f));
            self
        }
    }

    impl<P, D1, D2> Matcher<&Value> for JsonPredicateMatcher<P, D1, D2>
    where
        P: Fn(&Value) -> bool,
        D1: PredicateDescription + Clone,
        D2: PredicateDescription + Clone,
    {
        fn matches(&self, actual: &Value) -> MatcherResult {
            if (self.predicate)(actual) {
                Match
            } else {
                NoMatch
            }
        }

        fn describe(&self, result: MatcherResult) -> Description {
            let pos = self.positive_description.clone().to_description();
            let neg = self.negative_description.clone().to_description();

            match result {
                Match if pos.is_empty() => "matches predicate".into(),
                NoMatch if neg.is_empty() => "does not match predicate".into(),
                Match => pos.into(),
                NoMatch => neg.into(),
            }
        }

        fn explain_match(&self, actual: &Value) -> Description {
            if let Some(ref f) = self.explain_fn {
                return f(actual);
            }
            match self.matches(actual) {
                Match => "which matches the predicate",
                NoMatch => "which does not match the predicate",
            }
            .into()
        }
    }
    /// Marker trait for JSON-aware matchers.
    pub trait JsonMatcher: for<'a> Matcher<&'a Value> {
        /// Returns true if this matcher allows the field to be missing in an object.
        fn allows_missing(&self) -> bool {
            false
        }
    }

    /// Trait for converting into a boxed JSON matcher.
    pub trait IntoJsonMatcher<T> {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher>;
    }

    impl<J> IntoJsonMatcher<()> for J
    where
        J: JsonMatcher + 'static,
    {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(self)
        }
    }

    // A concrete matcher that checks equality with an owned serde_json::Value.
    // This avoids lifetime issues of using googletest::eq on &Value and gives
    // us control over descriptions.
    #[derive(googletest::matcher::MatcherBase)]
    struct JsonEqMatcher {
        expected: Value,
    }

    impl Matcher<&Value> for JsonEqMatcher {
        fn matches(&self, actual: &Value) -> MatcherResult {
            if *actual == self.expected {
                Match
            } else {
                NoMatch
            }
        }

        fn describe(&self, result: MatcherResult) -> Description {
            match result {
                Match => format!("is equal to {:?}", self.expected).into(),
                NoMatch => format!("isn't equal to {:?}", self.expected).into(),
            }
        }

        fn explain_match(&self, actual: &Value) -> Description {
            if actual == &self.expected {
                format!("which is equal to {:?}", self.expected).into()
            } else {
                format!("which isn't equal to {:?}", self.expected).into()
            }
        }
    }

    impl JsonMatcher for JsonEqMatcher {}

    // Allow &serde_json::Value to be used seamlessly with JSON macros
    impl IntoJsonMatcher<Value> for &Value {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: self.clone(),
            })
        }
    }

    impl IntoJsonMatcher<Value> for Value {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher { expected: self })
        }
    }

    // Literal support marker type
    pub struct Literal;

    impl IntoJsonMatcher<Literal> for &str {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl IntoJsonMatcher<Literal> for String {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl<T: Into<Value>, const N: usize> IntoJsonMatcher<Literal> for [T; N] {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl<T: Clone + Into<Value>, const N: usize> IntoJsonMatcher<Literal> for &[T; N] {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self.as_slice()),
            })
        }
    }

    impl IntoJsonMatcher<Literal> for bool {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl IntoJsonMatcher<Literal> for i64 {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }
    impl IntoJsonMatcher<Literal> for i32 {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl IntoJsonMatcher<Literal> for u64 {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl IntoJsonMatcher<Literal> for f64 {
        fn into_json_matcher(self) -> Box<dyn JsonMatcher> {
            Box::new(JsonEqMatcher {
                expected: Value::from(self),
            })
        }
    }

    impl<P, D1, D2> JsonMatcher for JsonPredicateMatcher<P, D1, D2>
    where
        P: Fn(&Value) -> bool + 'static,
        D1: PredicateDescription + Clone + 'static,
        D2: PredicateDescription + Clone + 'static,
    {
    }

    pub fn describe_json_type(v: &Value) -> Description {
        match v {
            Value::Null => "which is a JSON null",
            Value::String(_) => "which is a JSON string",
            Value::Number(_) => "which is a JSON number",
            Value::Bool(_) => "which is a JSON boolean",
            Value::Array(_) => "which is a JSON array",
            Value::Object(_) => "which is a JSON object",
        }
        .into()
    }
}

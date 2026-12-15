![Logo](https://raw.githubusercontent.com/chege/googletest-json-serde/main/assets/logo.svg)

<p align="center"><em>
JSON matchers for testing <code>serde_json::Value</code> with <a href="https://docs.rs/googletest/">googletest-rust</a>, without manually extracting and checking each field.
</em></p>

<p align="center">
  <a href="https://crates.io/crates/googletest-json-serde"><img src="https://img.shields.io/crates/v/googletest-json-serde.svg" alt="Crates.io"></a>
  <a href="https://github.com/chege/googletest-json-serde/actions/workflows/ci.yaml"><img src="https://github.com/chege/googletest-json-serde/actions/workflows/ci.yaml/badge.svg" alt="CI"></a>
  <a href="https://docs.rs/googletest-json-serde"><img src="https://img.shields.io/docsrs/googletest-json-serde" alt="Docs.rs"></a>
  <a href="https://github.com/chege/googletest-json-serde/blob/main/LICENSE-MIT"><img src="https://img.shields.io/crates/l/googletest-json-serde" alt="License"></a>
</p>

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(
    json!({"name": "Nandor", "age": 758, "city": "Staten Island"}),
    j::pat!({"name": starts_with("Nan"), "age": gt(700), ..})
);
```

```bash
cargo add googletest googletest-json-serde serde_json --dev
```

<p align="center">
    <a href="#overview">Overview</a>
    <span> | </span>
    <a href="#getting-started">Getting Started</a>
    <span> | </span>
    <a href="#usage">Usage</a>
    <span> | </span>
    <a href="#documentation">Documentation</a>
    <span> | </span>
    <a href="#contributing">Contributing</a>
    <span> | </span>
    <a href="#license">License</a>
</p>

## Overview

It supports heterogeneous arrays, nested object patterns, and path checks, with
readable failure messages that include path context.

## Getting Started

### Installation

For a fresh test project, add the matcher crate and the directly-used crates from the snippets:

```bash
cargo add googletest googletest-json-serde serde_json --dev
```

### Prerequisites

- Consumer MSRV: Rust `1.89.0` or newer (`rust-version` in `Cargo.toml`)
- Default contributor toolchain: Rust `1.99.0` (`rust-toolchain.toml`) for reproducible `clippy`/`rustfmt` diagnostics
- Rationale: we pin a newer dev toolchain for consistent local/CI lint output while keeping crate compatibility at MSRV
- To verify MSRV locally: `rustup toolchain install 1.89.0` then `task msrv`
- Cargo with `cargo add` support
- A Rust project where you run tests (for consumer quickstart)

### First Assertion

Use this assertion body in any test function in your own project:

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

let response = json!({"ok": true, "count": 3});
assert_that!(response, j::pat!({"ok": j::is_true(), "count": ge(1), ..}));
```

Run it:

```bash
cargo test
```

To run repository-owned runnable examples, execute from this repository root:

```bash
cargo run --example quickstart
```

### After First Success

1. Use the [Matcher Selection Guide](#matcher-selection-guide) to choose the right matcher family.
2. Run the other examples:
   `cargo run --example path_matchers` and `cargo run --example arrays_unordered`.
3. Expand assertions from a single field to full object/array shape checks with `j::pat!`.

## Usage

[Matcher Selection Guide](#matcher-selection-guide) | [Features](#features) | [More Examples](#more-examples) | [Runnable Examples](#runnable-examples)

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

let actual = json!({
    "vampire": { "name": "Nandor the Relentless", "age": 758, "familiar": "Guillermo" },
    "house": { "city": "Staten Island", "roommates": ["Laszlo", "Nadja", "Colin Robinson"] }
});

assert_that!(
    actual,
    j::pat!({
        "vampire": {
            "name": starts_with("Nandor"),
            "age": gt(500),
            "familiar": eq("Guillermo"),
        },
        "house": {
            "city": eq("Staten Island"),
            "roommates": j::unordered_elements_are![
                eq("Laszlo"),
                eq("Nadja"),
                contains_substring("Robinson"),
            ],
        },
        .. // allow extra fields
    })
);
```

### Matcher Selection Guide

Use this as a quick decision table while writing assertions:

| You want to assert | Use |
| --- | --- |
| Exact object structure and values | `j::pat!({ ... })` |
| Object structure with extra fields allowed | `j::pat!({ ... , .. })` |
| Array elements in exact order | `j::elements_are![ ... ]` |
| Array elements regardless of order | `j::unordered_elements_are![ ... ]` |
| Array contains required subset | `j::contains_each![ ... ]` |
| Array subset/superset of JSON values (duplicates ignored) | `j::subset_of![ ... ]` / `j::superset_of![ ... ]` |
| Every array element matches one rule | `j::each!(...)` or `j::each_is_*()` |
| Every top-level object key/value matches one rule | `j::each_key(...)` / `j::each_value(...)` |
| Value at a specific path | `j::has_path_with!("path.to.value", ...)` |
| Required path presence | `j::has_paths(&[ ... ])` |
| Exact path set (no extras/missing) | `j::has_only_paths(&[ ... ])` |
| JSON Pointer lookup or location sets | `j::has_pointer_with!(...)`, `j::has_pointers(...)`, `j::has_only_pointers(...)` |
| Type-safe bridge to native matchers | `j::as_string(...)`, `j::as_i64(...)`, ... |
| Field can be missing/null/or matched | `j::optional!(...)` |

### Features

- Object patterns:
  - `j::matches_pattern!` / `j::pat!` (strict or relaxed)
- Arrays:
  - Ordered: `j::elements_are!`
  - Unordered: `j::unordered_elements_are!`
  - Contains-each: `j::contains_each!`
  - Contained-in: `j::is_contained_in!`
  - Set membership by JSON value: `j::subset_of!`, `j::superset_of!`
  - Length: `j::len!`
  - Apply to all elements: `j::each!`
  - Type guard: `j::each_is_string()/number/boolean/null/array/object`
- Object keys and values:
  - Top-level keys: `j::each_key`
  - Top-level values: `j::each_value`
- Primitives and kinds:
  - `j::primitive!`, `j::is_number/integer/fractional_number/whole_number/string/boolean`, `j::is_true/false`, `j::is_null`, `j::is_not_null`, `j::is_empty_string/non_empty_string`, `j::is_empty_array/object`, `j::is_non_empty_array/object`
- Paths and shape:
  - `j::has_paths`, `j::has_only_paths`, `j::has_path_with!`
  - JSON Pointer: `j::has_pointer_with!`, `j::has_pointers`, `j::has_only_pointers`
- Adapters (bridge to native matchers):
  - `j::as_string`, `j::as_bool`, `j::as_i64` (and other number types), `j::as_array`, `j::as_object`
- Optional fields:
  - `j::optional!`
- Clear diagnostics that point to the failing path or element.

### More Examples

#### Primitives

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(json!(42),         j::primitive!(gt(40_i64)));
assert_that!(json!("Laszlo"),   j::primitive!(starts_with("Las")));
assert_that!(json!(true),       j::is_true());
assert_that!(json!(null),       j::is_null());
assert_that!(json!(7),          j::is_integer());
assert_that!(json!(7.0),        j::is_whole_number());
assert_that!(json!(7.25),       j::is_fractional_number());
```

#### Adapters (Bridge to native matchers)

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

// Bridge to native googletest matchers with explicit type unwrapping
assert_that!(json!("123-ABC"), j::as_string(matches_regex(r"\d{3}-[A-Z]+")));
assert_that!(json!(std::f64::consts::PI), j::as_f64(near(std::f64::consts::PI, 0.01)));
assert_that!(json!([1, 2, 3]), j::as_array(contains(j::as_i64(eq(2)))));
```

#### Object keys and values

Apply a native googletest matcher to every key in a JSON object, or a JSON-aware matcher to every value:

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(
    json!({"usr_id": 1, "usr_name": "Nadja"}),
    j::each_key(starts_with("usr_"))
);

assert_that!(
    json!({"hp": 10, "mp": 20}),
    j::each_value(j::as_i64(gt(0)))
);
```

#### Path value matching

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

let value = json!({"user": {"id": 7, "name": "Ada"}});
assert_that!(value, j::has_path_with!("user.name", "Ada"));
assert_that!(value, j::has_path_with!("user.id", json!(7)));
assert_that!(value, j::has_path_with!("user.name", starts_with("A")));
assert_that!(value, j::has_path_with!("user", json!({"id": 7, "name": "Ada"})));
assert_that!(json!([{"id": 7}]), j::has_path_with!("0.id", 7));
```

`j::has_path_with!` traverses root arrays as well as objects. Array indices use
canonical decimal notation (`0`, `1`, `10`, ...), without a leading `+` or
leading zeroes (except for `0` itself). Object keys such as `"00"` remain valid.

#### JSON Pointer matching

Use RFC 6901 JSON Pointers when keys contain `/`, `~`, or empty strings:

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

let value = json!({"": {"a/b": {"~": 7}}});
assert_that!(value, j::has_pointer_with!("//a~1b/~0", 7));
assert_that!(value, j::has_pointers(&["/", "//a~1b"]));
assert_that!(value, j::has_only_pointers(&["", "/", "//a~1b", "//a~1b/~0"]));
```

The empty pointer `""` addresses the root, while `/` addresses an empty object
key. Escape `/` as `~1` and `~` as `~0`. Pointer sets include the root and all
intermediate and leaf locations; `has_pointers` allows extra locations, while
`has_only_pointers` requires an exact set. Invalid pointers and missing
locations do not match.

#### Predicates

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(json!(42), j::predicate(|v| v.as_i64().map_or(false, |n| n > 0)));
assert_that!(json!("Energy vampire"), j::predicate(|v| v.as_str().map_or(false, |s| s.contains("Energy"))));
```

#### Objects

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(
    json!({"name": "Laszlo", "age": 310, "familiar": null}),
    j::pat!({
        "name": starts_with("Las"),
        "age": gt(300),
        "familiar": j::is_null(),
        .. // allow extras like hobbies or cursed hats
    })
);
```

#### Arrays

In array matcher macros, an inner array is one expected JSON array value:
`j::elements_are![[1, 2]]` matches `json!([[1, 2]])`. To specify two
expected entries, use `j::elements_are![1, 2]`. Array literals use
`serde_json::json!` syntax, so they can contain mixed types, `null`, and nested
arrays. Array variables and references are also supported. Rust's repeat form
(`[value; count]`) remains a Rust array expression:

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

let numbers = [4, 5];
assert_that!(
    json!([[1, "x"], [true, null, 3], [], [4, 5]]),
    j::elements_are![[1, "x"], [true, null, 3], [], numbers]
);
assert_that!(json!([[1, "x"], [1, "x"]]), j::each!([1, "x"]));
assert_that!(json!({"values": [1, "x"]}), j::pat!({"values": [1, "x"]}));
```

Array literals are converted with `serde_json::json!`: conversion panics if a
value cannot be serialized as JSON, and non-finite floats become JSON null.
For matching nested elements with matchers rather than literal values, use a
nested matcher such as `j::elements_are![j::elements_are![gt(0), "x"]]`.
Very long lists of complex expressions or deeply nested arrays and object
patterns can still exceed Rust's macro recursion limit; increase it in the
calling crate with, for example, `#![recursion_limit = "512"]`.

**Breaking change:** `j::elements_are!([1, 2])`, `j::contains_each!([1, 2])`,
and `j::is_contained_in!([1, 2])` previously treated the inner brackets as
an argument list. Remove those inner brackets to keep the previous behavior.

`j::subset_of!` and `j::superset_of!` compare JSON values for equality, ignoring
order and duplicates in both arrays, like googletest's native set matchers.
In contrast, `j::is_contained_in!` and `j::contains_each!` accept values or
matchers and require distinct element-to-expected-entry assignments;
duplicates therefore matter.
The set macros accept mixed JSON-serializable values, not matchers, and convert
each value using `serde_json::json!`; use `json!(null)` for a top-level null.
Conversion panics if a value cannot be serialized as JSON; non-finite floats
become JSON null. Unlike `j::as_array` with the native set matchers, they own
expectations and compose inside JSON patterns.
Native set matchers can also be used after extracting an array with
`Value::as_array()`, but passing ordinary borrowed JSON expectations through
`j::as_array` encounters the native matchers' iterator lifetime bounds.

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(
    json!(["Nandor", 758, true]),
    j::elements_are![eq("Nandor"), j::is_number(), is_true()]
);

assert_that!(
    json!(["Laszlo", "Nadja", "Colin Robinson"]),
    j::unordered_elements_are![eq("Colin Robinson"), "Laszlo", "Nadja"]
);

assert_that!(
    json!(["familiar", 1, null]),
    j::contains_each![j::is_string(), j::is_not_null()]
);

assert_that!(
    json!(["Nandor", "Nadja"]),
    j::each_is_string()
);

assert_that!(
    json!({"tags": ["vampire", "vampire", 1]}),
    j::pat!({"tags": j::subset_of!["vampire", 1]})
);
assert_that!(json!([1]), j::superset_of![1, 1]);
```

#### Combined Example

```rust
use googletest::prelude::*;
use googletest_json_serde::json as j;
use serde_json::json;

assert_that!(
    json!({
        "guests": [
            {"name": "Baron Afanas", "age": 2000},
            {"name": "The Guide", "age": 500}
        ],
        "house": { "city": "Staten Island", "roommates": 4 },
        "ignored": true
    }),
    j::pat!({
        "guests": j::unordered_elements_are![
            j::pat!({ "name": starts_with("Baron"), "age": gt(1500) }),
            j::pat!({ "name": eq("The Guide"), "age": ge(400) })
        ],
        "house": { "city": eq("Staten Island"), "roommates": eq(4) },
        ..
    })
);
```

### Runnable Examples

All files in `examples/` are runnable binaries with a standard `fn main()` entry point.
Run these from this repository checkout:

```bash
cargo run --example quickstart
cargo run --example path_matchers
cargo run --example arrays_unordered
```

## Documentation

- API reference: <https://docs.rs/googletest-json-serde>
- Crate: <https://crates.io/crates/googletest-json-serde>
- Runnable examples: `examples/quickstart.rs`, `examples/path_matchers.rs`, `examples/arrays_unordered.rs`.
- Additional repo-only usage patterns live in `tests/` and `sanity/tests/sanity_test.rs`.

### Troubleshooting

- `use of unresolved module or unlinked crate 'googletest'`:
  add missing dev dependencies:
  `cargo add googletest googletest-json-serde serde_json --dev`
- `no example target named 'quickstart'`:
  run example commands from this repository root, not a consumer project.
- Path matcher fails on dotted keys:
  escape dots in field names, e.g. `user\\.name.id`.
- Assertion output is hard to interpret:
  start with `j::has_path_with!` on one leaf, then expand to `j::pat!` once the shape is confirmed.

## Contributing

- Issues: <https://github.com/chege/googletest-json-serde/issues>
- Contributions welcome!
  See [CONTRIBUTING.md](https://github.com/chege/googletest-json-serde/blob/main/CONTRIBUTING.md).

## License

Dual-licensed under MIT or Apache-2.0.

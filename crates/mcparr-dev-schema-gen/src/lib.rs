//! Library logic for `mcparr-schema-gen` — extracting and resolving `JSON`
//! schemas from `OpenAPI` 3.0 specs.
//!
//! The pure functions ([`resolve_ref`], [`resolve_refs`], [`build_schema`])
//! are unit-tested; the `I/O` ([`fetch_json`], [`write_schema`]) is exercised
//! via the binary entry point in `main.rs`.

use std::fs;

use miette::{Diagnostic, Result};
use serde_json::{Map, Value};
use thiserror::Error;

/// Errors raised while generating schemas.
#[derive(Debug, Error, Diagnostic)]
pub enum SchemaGenError {
    /// An `HTTP` fetch or transport failure.
    #[error("failed to fetch {url}: {err}")]
    #[diagnostic(
        code(mcparr_dev_schema_gen::fetch),
        help("check network connectivity and that the URL is reachable")
    )]
    Fetch {
        /// The `URL` that could not be fetched.
        url: String,
        /// The underlying transport error.
        err: String,
    },

    /// A `JSON` parse or serialisation failure.
    #[error("JSON error: {0}")]
    #[diagnostic(code(mcparr_dev_schema_gen::json))]
    Json(String),

    /// A filesystem write failure.
    #[error("failed to write {path}: {err}")]
    #[diagnostic(
        code(mcparr_dev_schema_gen::io),
        help("check that the output directory exists and is writable")
    )]
    Io {
        /// The file that could not be written.
        path: String,
        /// The underlying `I/O` error.
        err: String,
    },

    /// A named component was missing from the spec.
    #[error("component {component} not found in spec")]
    #[diagnostic(code(mcparr_dev_schema_gen::missing_component))]
    MissingComponent {
        /// The component name that was not found.
        component: String,
    },

    /// A ``$ref`` reference pointed at a path that does not exist in the spec.
    #[error("malformed $ref: segment {segment} not found in reference {reference}")]
    #[diagnostic(
        code(mcparr_dev_schema_gen::malformed_ref),
        help("the upstream OpenAPI spec may have changed; re-download and retry")
    )]
    MalformedRef {
        /// The full reference string that could not be resolved.
        reference: String,
        /// The specific path segment that was not found.
        segment: String,
    },
}

/// Fetch `JSON` from `url`.
///
/// # Errors
///
/// Returns [`SchemaGenError::Fetch`] on transport failure, or
/// [`SchemaGenError::Json`] when the body is not valid `JSON`.
pub fn fetch_json(url: &str) -> Result<Value, SchemaGenError> {
    let response = ureq::get(url).call().map_err(|err| SchemaGenError::Fetch {
        url: url.to_string(),
        err: err.to_string(),
    })?;
    let body = response
        .into_body()
        .read_to_string()
        .map_err(|err| SchemaGenError::Fetch {
            url: url.to_string(),
            err: err.to_string(),
        })?;
    serde_json::from_str(&body).map_err(|err| SchemaGenError::Json(err.to_string()))
}

/// Resolve a ``#/components/schemas/Foo`` reference to its definition within
/// `spec`.
///
/// # Errors
///
/// Returns [`SchemaGenError::MalformedRef`] when any path segment in the
/// reference does not exist in `spec`, indicating a malformed `OpenAPI` spec.
pub fn resolve_ref(reference: &str, spec: &Value) -> Result<Value, SchemaGenError> {
    let parts: Vec<&str> = reference
        .strip_prefix("#/")
        .unwrap_or(reference)
        .split('/')
        .collect();
    let mut node = spec;
    for part in parts {
        node = node.get(part).ok_or(SchemaGenError::MalformedRef {
            reference: reference.to_string(),
            segment: part.to_string(),
        })?;
    }
    Ok(node.clone())
}

/// Recursively inline every ``$ref`` in a `JSON` fragment, guarding against
/// cycles with `seen`.
///
/// # Errors
///
/// Returns [`SchemaGenError::MalformedRef`] when a ``$ref`` points at a path
/// that does not exist in `spec`.
pub fn resolve_refs(node: &Value, spec: &Value, seen: &[String]) -> Result<Value, SchemaGenError> {
    match node {
        Value::Object(map) => {
            if let Some(reference) = map.get("$ref").and_then(Value::as_str) {
                if seen.contains(&reference.to_string()) {
                    return Ok(Value::Object(Map::from_iter([(
                        "type".to_string(),
                        Value::String("object".to_string()),
                    )])));
                }
                let resolved = resolve_ref(reference, spec)?;
                let mut updated_seen = seen.to_vec();
                updated_seen.push(reference.to_string());
                return resolve_refs(&resolved, spec, &updated_seen);
            }
            let mut resolved_map = Map::new();
            for (key, value) in map {
                resolved_map.insert(key.clone(), resolve_refs(value, spec, seen)?);
            }
            Ok(Value::Object(resolved_map))
        }
        Value::Array(items) => Ok(Value::Array(
            items
                .iter()
                .map(|item| resolve_refs(item, spec, seen))
                .collect::<Result<Vec<_>, _>>()?,
        )),
        scalar => Ok(scalar.clone()),
    }
}

/// Extract a resolved schema from the `OpenAPI` spec, with `JSON` Schema
/// metadata prepended.
///
/// # Errors
///
/// Returns [`SchemaGenError::MissingComponent`] when `component_name` is not
/// present in the spec's `/components/schemas` section.
pub fn build_schema(
    spec: &Value,
    component_name: &str,
    schema_id: &str,
    description: &str,
) -> Result<Value, SchemaGenError> {
    let component = spec
        .pointer("/components/schemas")
        .and_then(|schemas| schemas.get(component_name))
        .ok_or(SchemaGenError::MissingComponent {
            component: component_name.to_string(),
        })?;
    let mut resolved = resolve_refs(component, spec, &[])?;

    if let Value::Object(ref mut map) = resolved {
        map.insert(
            "$schema".to_string(),
            Value::String("https://json-schema.org/draft/2020-12/schema".to_string()),
        );
        map.insert("$id".to_string(), Value::String(schema_id.to_string()));
        map.insert(
            "description".to_string(),
            Value::String(description.to_string()),
        );
    }

    Ok(resolved)
}

/// Write `schema` to `output_dir/<filename>`, pretty-printed with a trailing
/// newline.
///
/// # Errors
///
/// Returns [`SchemaGenError::Json`] on serialisation failure, or
/// [`SchemaGenError::Io`] when the file cannot be written.
pub fn write_schema(
    output_dir: &str,
    filename: &str,
    schema: &Value,
) -> Result<(), SchemaGenError> {
    let mut path = std::path::PathBuf::from(output_dir);
    path.push(filename);
    let pretty = serde_json::to_string_pretty(schema)
        .map_err(|err| SchemaGenError::Json(err.to_string()))?;
    fs::write(&path, format!("{pretty}\n")).map_err(|err| SchemaGenError::Io {
        path: path.display().to_string(),
        err: err.to_string(),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{SchemaGenError, build_schema, resolve_refs};
    use serde_json::json;

    /// A miniature `OpenAPI` spec fixture used across the tests.
    fn sample_spec() -> serde_json::Value {
        json!({
            "components": {
                "schemas": {
                    "SeriesResource": {
                        "type": "object",
                        "properties": {
                            "title": { "type": "string" },
                            "status": { "$ref": "#/components/schemas/Status" },
                            "seasons": {
                                "type": "array",
                                "items": { "$ref": "#/components/schemas/Season" }
                            }
                        }
                    },
                    "Status": {
                        "type": "string",
                        "enum": ["continuing", "ended"]
                    },
                    "Season": {
                        "type": "object",
                        "properties": {
                            "seasonNumber": { "type": "integer" },
                            "monitored": { "type": "boolean" }
                        }
                    }
                }
            }
        })
    }

    mod resolve_refs {
        use super::*;

        #[test]
        fn inlines_a_simple_ref() {
            let spec = sample_spec();
            let fragment = json!({ "$ref": "#/components/schemas/Status" });
            let resolved = resolve_refs(&fragment, &spec, &[])
                .expect("a valid $ref should resolve without error");
            assert_eq!(
                resolved["type"], "string",
                "a $ref should be replaced by the referenced definition",
            );
            assert_eq!(
                resolved["enum"][0], "continuing",
                "the referenced enum should be inlined",
            );
        }

        #[test]
        fn inlines_nested_refs() {
            let spec = sample_spec();
            let series = &spec["components"]["schemas"]["SeriesResource"];
            let resolved = resolve_refs(series, &spec, &[])
                .expect("nested $refs should resolve without error");

            assert!(
                resolved["properties"]["status"].get("$ref").is_none(),
                "nested $ref in properties should be resolved inline",
            );
            assert_eq!(
                resolved["properties"]["status"]["type"], "string",
                "the status property should resolve to the Status type",
            );

            let season = &resolved["properties"]["seasons"]["items"];
            assert!(
                season.get("$ref").is_none(),
                "$ref inside an array items field should be resolved inline",
            );
            assert_eq!(
                season["properties"]["seasonNumber"]["type"], "integer",
                "nested season properties should be fully resolved",
            );
        }

        #[test]
        fn guards_against_cycles() {
            let spec = json!({
                "components": {
                    "schemas": {
                        "A": { "type": "object", "properties": { "b": { "$ref": "#/components/schemas/B" } } },
                        "B": { "type": "object", "properties": { "a": { "$ref": "#/components/schemas/A" } } }
                    }
                }
            });
            let a_schema = &spec["components"]["schemas"]["A"];
            let resolved = resolve_refs(a_schema, &spec, &[])
                .expect("cyclic $refs should resolve without error");
            let b_ref = &resolved["properties"]["b"]["properties"]["a"];
            assert_eq!(
                b_ref["type"], "object",
                "a circular $ref should resolve to a generic object, not recurse forever",
            );
        }

        #[test]
        fn leaves_plain_values_untouched() {
            let spec = sample_spec();
            let scalar = json!({ "type": "string", "description": "untouched" });
            let resolved = resolve_refs(&scalar, &spec, &[])
                .expect("a fragment without $ref should resolve without error");
            assert_eq!(
                resolved, scalar,
                "a fragment without $ref should pass through unchanged",
            );
        }

        #[test]
        fn returns_error_for_malformed_ref() {
            let spec = sample_spec();
            let fragment = json!({ "$ref": "#/components/schemas/Nonexistent" });
            let error = resolve_refs(&fragment, &spec, &[])
                .expect_err("a $ref to a nonexistent path should return an error");
            assert!(
                matches!(error, SchemaGenError::MalformedRef { ref segment, .. } if segment == "Nonexistent"),
                "expected MalformedRef for a broken path, got {error:?}",
            );
        }
    }

    mod build_schema {
        use super::*;

        #[test]
        fn returns_a_resolved_schema_with_metadata() {
            let spec = sample_spec();
            let schema = build_schema(
                &spec,
                "SeriesResource",
                "https://example/series.json",
                "test description",
            )
            .expect("a valid component should produce a schema");

            assert_eq!(
                schema["$id"], "https://example/series.json",
                "the $id should be set from the argument",
            );
            assert_eq!(
                schema["description"], "test description",
                "the description should be set from the argument",
            );
            assert_eq!(
                schema["$schema"], "https://json-schema.org/draft/2020-12/schema",
                "the $schema version should be set",
            );
            assert!(
                schema["properties"]["status"].get("$ref").is_none(),
                "refs in the component should be resolved",
            );
        }

        #[test]
        fn returns_missing_component_error_for_unknown_name() {
            let spec = sample_spec();
            let result = build_schema(&spec, "Nonexistent", "id", "desc");
            let error =
                result.expect_err("a component name that does not exist should return an error");
            assert!(
                matches!(error, SchemaGenError::MissingComponent { ref component } if component == "Nonexistent"),
                "expected MissingComponent for an unknown name, got: {error:?}",
            );
        }
    }

    /// `fetch_json` against an unreachable endpoint returns a `Fetch` error.
    /// The `replace fetch_json -> Ok(Default::default())` mutant would return
    /// `Ok(Value::Null)` instead of an error, failing this assertion.
    #[test]
    fn fetch_json_returns_error_for_unreachable_url() {
        let result = crate::fetch_json("http://127.0.0.1:1/does-not-exist.json");
        let error = result.expect_err("an unreachable URL should produce a Fetch error, not Ok");
        assert!(
            matches!(error, SchemaGenError::Fetch { ref url, .. } if url == "http://127.0.0.1:1/does-not-exist.json"),
            "expected a Fetch error for the unreachable URL, got: {error:?}",
        );
    }

    mod write_schema_tests {
        use super::SchemaGenError;
        use crate::write_schema;
        use serde_json::json;
        use std::fs;

        /// `write_schema` writes a real, readable file with the correct content.
        /// The `replace write_schema -> Ok(())` mutant skips writing entirely,
        /// so the file does not exist after the call.
        #[test]
        fn writes_pretty_json_with_trailing_newline_to_disk() {
            let tmp =
                std::env::temp_dir().join(format!("schema-gen-write-test-{}", std::process::id()));
            fs::create_dir_all(&tmp).expect("temp dir should be creatable");

            let schema = json!({ "type": "object", "title": "Test" });
            write_schema(
                tmp.to_str().expect("path should be UTF-8"),
                "test-schema.json",
                &schema,
            )
            .expect("write_schema should succeed for a valid path");

            let path = tmp.join("test-schema.json");
            let content =
                fs::read_to_string(&path).expect("the schema file should exist after writing");

            assert!(
                content.ends_with('\n'),
                "the written file should end with a trailing newline, got: {content:?}",
            );
            let roundtrip: serde_json::Value =
                serde_json::from_str(&content).expect("the written file should be valid JSON");
            assert_eq!(
                roundtrip["type"], "object",
                "the written schema should round-trip the type field",
            );
            assert_eq!(
                roundtrip["title"], "Test",
                "the written schema should round-trip the title field",
            );

            fs::remove_dir_all(&tmp).ok();
        }

        /// `write_schema` to a nonexistent directory returns an `Io` error.
        #[test]
        fn returns_io_error_for_nonexistent_directory() {
            let result = write_schema("/nonexistent-dir-xyz-123", "test.json", &json!({}));
            assert!(
                result.is_err(),
                "writing to a nonexistent directory should be an error",
            );
            assert!(
                matches!(result.unwrap_err(), SchemaGenError::Io { .. }),
                "the error should be the Io variant",
            );
        }
    }
}

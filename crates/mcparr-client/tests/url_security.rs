//! Security tests for `URL` construction.
//!
//! These tests verify that user-supplied values (search terms, hashes, `ID`s)
//! cannot inject additional query parameters, path segments, or fragments into
//! the `URL`s sent to upstream services. They use `TDD` — written first to fail,
//! then the `URL` builder is hardened until they pass.

use mcparr_client::{build_query_url, build_url};

mod base_path_joining {
    use super::*;

    #[test]
    fn joins_a_simple_path() {
        let url = build_url("https://example.com", "/api/v3/series")
            .expect("valid URL + path should parse");
        assert_eq!(
            url.as_str(),
            "https://example.com/api/v3/series",
            "a simple path should be joined to the base URL",
        );
    }

    #[test]
    fn handles_base_url_with_trailing_slash() {
        let url = build_url("https://example.com/", "/api/v3/series")
            .expect("valid URL + path should parse");
        assert_eq!(
            url.as_str(),
            "https://example.com/api/v3/series",
            "a trailing slash on the base URL should not produce a double slash",
        );
    }

    #[test]
    fn handles_path_without_leading_slash() {
        let url = build_url("https://example.com", "api/v3/series")
            .expect("valid URL + path should parse");
        assert_eq!(
            url.as_str(),
            "https://example.com/api/v3/series",
            "a path without a leading slash should still be joined correctly",
        );
    }

    #[test]
    fn rejects_a_non_http_scheme() {
        let result = build_url("file:///etc/passwd", "/api");
        assert!(
            result.is_err(),
            "a file:// URL should be rejected, not used to build a request URL",
        );
    }

    #[test]
    fn rejects_an_invalid_base_url() {
        let result = build_url("not a url", "/api");
        assert!(
            result.is_err(),
            "an invalid base URL should be rejected, not silently coerced",
        );
    }
}

mod query_param_encoding {
    use super::*;

    #[test]
    fn encodes_search_term_with_spaces() {
        let url = build_query_url(
            "https://example.com",
            "/api/v3/search",
            &[("q", "Game of Thrones")],
        )
        .expect("valid URL should parse");
        assert!(
            url.as_str().contains("q=Game%20of%20Thrones")
                || url.as_str().contains("q=Game+of+Thrones"),
            "spaces in a search term should be percent-encoded, got: {}",
            url.as_str(),
        );
    }

    #[test]
    fn encodes_special_characters_in_query_value() {
        let url = build_query_url(
            "https://example.com",
            "/api/v3/search",
            &[("q", "test&injected=evil")],
        )
        .expect("valid URL should parse");
        assert!(
            !url.as_str().contains("injected=evil"),
            "an ampersand in a value must not inject a new query parameter, got: {}",
            url.as_str(),
        );
    }

    #[test]
    fn encodes_hash_in_query_value() {
        let url = build_query_url(
            "https://example.com",
            "/api/v3/search",
            &[("q", "test#fragment")],
        )
        .expect("valid URL should parse");
        assert!(
            !url.as_str().contains("#fragment"),
            "a hash in a value must not create a URL fragment, got: {}",
            url.as_str(),
        );
    }

    #[test]
    fn encodes_path_traversal_in_hash() {
        let url = build_query_url(
            "https://example.com",
            "/api/v2/torrents/properties",
            &[("hash", "../../etc/passwd")],
        )
        .expect("valid URL should parse");
        assert!(
            url.as_str().contains("hash=..%2F..%2Fetc%2Fpasswd")
                || url.as_str().contains("..%2F..%2Fetc%2Fpasswd"),
            "path traversal in a query param should be percent-encoded, got: {}",
            url.as_str(),
        );
    }

    #[test]
    fn does_not_inject_extra_params_from_api_key() {
        let url = build_query_url(
            "https://example.com",
            "/api",
            &[("mode", "queue"), ("apikey", "secret&admin=true")],
        )
        .expect("valid URL should parse");
        assert!(
            !url.as_str().contains("admin=true"),
            "an ampersand in the API key must not inject a new param, got: {}",
            url.as_str(),
        );
    }

    #[test]
    fn handles_multiple_query_params() {
        let url = build_query_url(
            "https://example.com",
            "/api",
            &[("mode", "queue"), ("name", "pause"), ("output", "json")],
        )
        .expect("valid URL should parse");
        assert!(
            url.as_str().contains("mode=queue")
                && url.as_str().contains("name=pause")
                && url.as_str().contains("output=json"),
            "all three query params should be present, got: {}",
            url.as_str(),
        );
    }
}

mod path_segment_encoding {
    use super::*;

    #[test]
    fn encodes_path_segment_with_slash() {
        let url = build_url("https://example.com", "/api/v3/series/1%2F2")
            .expect("valid URL should parse");
        assert!(
            !url.as_str().contains("/series/1/2"),
            "a slash inside an ID path segment must not be interpreted as a path separator",
        );
    }
}

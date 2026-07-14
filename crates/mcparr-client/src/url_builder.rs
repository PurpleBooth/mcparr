//! Safe `URL` construction for `HTTP` clients.
//!
//! All `URL`s sent to upstream services are built through this module. It
//! prevents `URL` injection by:
//!
//! - Parsing the base `URL` with the [`url`] crate, rejecting non-`HTTP(S)`
//!   schemes.
//! - Joining paths via [`Url::join`] so double slashes and missing slashes are
//!   handled by the `URL` parser, not by string concatenation.
//! - Encoding query parameters via [`form_urlencoded`] so `&`, `=`, `#`, and
//!   spaces in user-supplied values cannot inject additional parameters,
//!   fragments, or path segments.

use url::{Url, form_urlencoded};

/// A `URL` construction error.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum UrlBuildError {
    /// The base `URL` could not be parsed.
    #[error("invalid base URL: {0}")]
    #[diagnostic(
        code(mcparr::url::invalid_base),
        help("the base URL must be a valid HTTP or HTTPS URL")
    )]
    InvalidBase(#[from] url::ParseError),

    /// The base `URL` uses a non-`HTTP(S)` scheme.
    #[error("non-HTTP scheme: {scheme}")]
    #[diagnostic(
        code(mcparr::url::non_http_scheme),
        help("only http:// and https:// URLs are allowed")
    )]
    NonHttpScheme {
        /// The rejected scheme (e.g. `file`, `ftp`).
        scheme: String,
    },
}

/// Build a full `URL` by safely joining `path` to `base`.
///
/// The `path` is joined via [`Url::join`], which resolves `..` segments and
/// normalises slashes according to `RFC 3986`. The base must use an `HTTP` or
/// `HTTPS` scheme.
///
/// # Errors
///
/// Returns [`UrlBuildError::InvalidBase`] if `base` is not a valid `URL`, or
/// [`UrlBuildError::NonHttpScheme`] if the scheme is not `http` or `https`.
///
/// # Example
///
/// ```
/// use mcparr_client::build_url;
///
/// let url = build_url("http://localhost:8989", "/api/v3/system/status")?;
/// assert_eq!(url.as_str(), "http://localhost:8989/api/v3/system/status");
/// # Ok::<(), mcparr_client::UrlBuildError>(())
/// ```
pub fn build_url(base: &str, path: &str) -> Result<Url, UrlBuildError> {
    let mut url = Url::parse(base)?;
    let scheme = url.scheme().to_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(UrlBuildError::NonHttpScheme { scheme });
    }
    url = url.join(path.trim_start_matches('/'))?;
    Ok(url)
}

/// Build a full `URL` with percent-encoded query parameters.
///
/// Each `(key, value)` pair in `params` is encoded via
/// [`form_urlencoded::Serializer`], so special characters (`&`, `=`, `#`,
/// spaces, path separators) in the values cannot inject additional parameters
/// or alter the `URL` structure.
///
/// # Errors
///
/// Returns [`UrlBuildError::InvalidBase`] if `base` is not a valid `URL`, or
/// [`UrlBuildError::NonHttpScheme`] if the scheme is not `http` or `https`.
///
/// # Example
///
/// ```
/// use mcparr_client::build_query_url;
///
/// let url = build_query_url(
///     "http://localhost:8989",
///     "/api/v3/search",
///     &[("q", "doctor who")],
/// )?;
/// assert_eq!(url.as_str(), "http://localhost:8989/api/v3/search?q=doctor+who");
/// # Ok::<(), mcparr_client::UrlBuildError>(())
/// ```
pub fn build_query_url(
    base: &str,
    path: &str,
    params: &[(&str, &str)],
) -> Result<Url, UrlBuildError> {
    let mut url = build_url(base, path)?;
    if params.is_empty() {
        return Ok(url);
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    for (key, value) in params {
        serializer.append_pair(key, value);
    }
    let query = serializer.finish();
    url.set_query(Some(&query));
    Ok(url)
}

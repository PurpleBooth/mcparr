//! Async client for the `LazyLibrarian` `REST` `API`.
//!
//! Unlike the `Servarr` family, `LazyLibrarian` does **not** use an `X-Api-Key`
//! header. Authentication is performed exclusively via an `apikey` query
//! parameter appended to every request, and all commands share the single
//! endpoint `GET /api?apikey=<key>&cmd=<COMMAND>[&param=value]`. Most commands
//! return `JSON`; a handful of mutating commands return the plain text `"OK"`.

use serde_json::Value;

use crate::error::ClientError;
use crate::oauth::TokenManager;
use crate::url_builder::build_query_url;

/// Query-string key used by `LazyLibrarian` for `API`-key authentication.
const API_KEY_PARAM: &str = "apikey";
/// Query-string key holding the command name.
const CMD_PARAM: &str = "cmd";
/// The single `API` endpoint path shared by every `LazyLibrarian` command.
const API_PATH: &str = "/api";

/// Typed `HTTP` client for a `LazyLibrarian` upstream.
///
/// `LazyLibrarian` authenticates purely through an `apikey` query parameter
/// appended to every request, so no login step is required. When the upstream
/// is behind an `OAuth2` proxy, a [`TokenManager`] may be attached via
/// [`LazyLibrarianClient::with_oauth`] to add a `Bearer` token to every
/// request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::LazyLibrarianClient;
///
/// let client = LazyLibrarianClient::new("http://localhost:5299", "secret-key");
/// let authors = client.get_index().await?;
/// println!("{authors}");
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct LazyLibrarianClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// `API` key appended to every request as `apikey=<value>`.
    api_key: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

impl LazyLibrarianClient {
    /// Construct a new [`LazyLibrarianClient`] for the given `base_url` and
    /// `api_key`.
    ///
    /// # Panics
    ///
    /// Panics if a default [`reqwest::Client`] cannot be constructed (for
    /// example, when `TLS` backend initialisation fails).
    ///
    /// # Example
    ///
    /// ```no_run
    /// use mcparr_client::LazyLibrarianClient;
    /// let client = LazyLibrarianClient::new("http://localhost:5299", "my-api-key");
    /// ```
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            http: reqwest::Client::new(),
            oauth: None,
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] so that every request to the
    /// upstream includes a `Bearer` token alongside the `apikey` query
    /// parameter.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use mcparr_client::{LazyLibrarianClient, OAuthConfig, TokenManager};
    /// let client = LazyLibrarianClient::new("http://localhost:5299", "k")
    ///     .with_oauth(TokenManager::new(OAuthConfig {
    ///         token_url: "https://auth.example.com/token".into(),
    ///         client_id: "id".into(),
    ///         client_secret: "secret".into(),
    ///         scope: None,
    ///     }));
    /// ```
    #[must_use]
    pub fn with_oauth(mut self, oauth: TokenManager) -> Self {
        self.oauth = Some(oauth);
        self
    }

    /// Build a `GET` request to `url` and, if configured, add the `OAuth2`
    /// bearer token. The `apikey` is already embedded in the query string of
    /// `url` by [`Self::build_command_url`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `OAuth2` token cannot be obtained.
    async fn get_authenticated(&self, url: &str) -> Result<reqwest::RequestBuilder, ClientError> {
        let mut req = self.http.get(url);
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        Ok(req)
    }

    /// Build a command `URL` of the form
    /// `<base>/api?apikey=<key>&cmd=<command>[&param=value...]`.
    ///
    /// The `apikey` and `cmd` parameters always come first; any additional
    /// `(key, value)` pairs are appended afterwards. All values are
    /// percent-encoded via [`build_query_url`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `URL` cannot be constructed.
    fn build_command_url(
        &self,
        command: &str,
        params: &[(&str, &str)],
    ) -> Result<url::Url, ClientError> {
        let mut all_params: Vec<(&str, &str)> = Vec::with_capacity(params.len().saturating_add(2));
        all_params.push((API_KEY_PARAM, &self.api_key));
        all_params.push((CMD_PARAM, command));
        all_params.extend(params.iter().copied());
        Ok(build_query_url(&self.base_url, API_PATH, &all_params)?)
    }

    /// Perform a `GET /api?apikey=<key>&cmd=<command>[&params]` request and
    /// return the parsed `JSON` body.
    ///
    /// This is the building block for all `LazyLibrarian` commands that return
    /// `JSON` payloads.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status, or [`ClientError::Parse`] if the body is not valid
    /// `JSON`.
    async fn get_json(&self, command: &str, params: &[(&str, &str)]) -> Result<Value, ClientError> {
        let url = self.build_command_url(command, params)?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json::<Value>().await?)
    }

    /// Perform a `GET /api?apikey=<key>&cmd=<command>[&params]` request and
    /// return the response body as plain text.
    ///
    /// Many mutating `LazyLibrarian` commands (e.g. `addAuthor`, `queueBook`)
    /// reply with the literal text `"OK"` rather than `JSON`; this helper
    /// surfaces that text for callers that need to confirm success.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    async fn get_text(
        &self,
        command: &str,
        params: &[(&str, &str)],
    ) -> Result<String, ClientError> {
        let url = self.build_command_url(command, params)?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.text().await?)
    }

    // ---- Read-only commands (JSON) ----

    /// List all authors via `cmd=getIndex`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_index(&self) -> Result<Value, ClientError> {
        self.get_json("getIndex", &[]).await
    }

    /// Show version information via `cmd=getVersion`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_version(&self) -> Result<Value, ClientError> {
        self.get_json("getVersion", &[]).await
    }

    /// List all books in the database via `cmd=getAllBooks`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_all_books(&self) -> Result<Value, ClientError> {
        self.get_json("getAllBooks", &[]).await
    }

    /// List wanted books via `cmd=getWanted`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_wanted(&self) -> Result<Value, ClientError> {
        self.get_json("getWanted", &[]).await
    }

    /// List history entries via `cmd=getHistory`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_history(&self) -> Result<Value, ClientError> {
        self.get_json("getHistory", &[]).await
    }

    /// List magazines via `cmd=getMagazines`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_magazines(&self) -> Result<Value, ClientError> {
        self.get_json("getMagazines", &[]).await
    }

    /// List snatched books via `cmd=getSnatched`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_snatched(&self) -> Result<Value, ClientError> {
        self.get_json("getSnatched", &[]).await
    }

    /// Show database statistics via `cmd=showStats`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn show_stats(&self) -> Result<Value, ClientError> {
        self.get_json("showStats", &[]).await
    }

    /// Search for an item via `cmd=searchItem&item=<term>`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn search_item(&self, item: &str) -> Result<Value, ClientError> {
        self.get_json("searchItem", &[("item", item)]).await
    }

    // ---- Mutating commands (text or JSON) ----

    /// Add an author by name via `cmd=addAuthor&name=<name>`.
    ///
    /// Returns the raw response body text (typically `"OK"`).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn add_author(&self, name: &str) -> Result<String, ClientError> {
        self.get_text("addAuthor", &[("name", name)]).await
    }

    /// Mark a book as wanted via `cmd=queueBook&id=<id>`.
    ///
    /// `id` is the internal `LazyLibrarian` book identifier.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn queue_book(&self, id: &str) -> Result<String, ClientError> {
        self.get_text("queueBook", &[("id", id)]).await
    }

    /// Trigger a search for all wanted books via `cmd=forceBookSearch`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn force_book_search(&self) -> Result<String, ClientError> {
        self.get_text("forceBookSearch", &[]).await
    }

    /// Reload an author via `cmd=refreshAuthor&name=<name>`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn refresh_author(&self, name: &str) -> Result<String, ClientError> {
        self.get_text("refreshAuthor", &[("name", name)]).await
    }

    /// Restart `LazyLibrarian` via `cmd=restart`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn restart(&self) -> Result<String, ClientError> {
        self.get_text("restart", &[]).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod build_command_url {
        use super::*;

        #[test]
        fn places_apikey_and_cmd_first() {
            let client = LazyLibrarianClient::new("http://localhost:5299", "secret");
            let url = client
                .build_command_url("getIndex", &[])
                .expect("getIndex with no extra params should build a URL");
            let query = url.query().unwrap_or_default();
            assert!(
                query.contains("apikey=secret"),
                "the apikey must appear in the query string: got {query}",
            );
            assert!(
                query.contains("cmd=getIndex"),
                "the cmd must appear in the query string: got {query}",
            );
        }

        #[test]
        fn appends_additional_params() {
            let client = LazyLibrarianClient::new("http://localhost:5299", "secret");
            let url = client
                .build_command_url("searchItem", &[("item", "dune")])
                .expect("searchItem with an item param should build a URL");
            let query = url.query().unwrap_or_default();
            assert!(
                query.contains("item=dune"),
                "extra params must be appended to the query string: got {query}",
            );
        }

        #[test]
        fn targets_the_api_path() {
            let client = LazyLibrarianClient::new("http://localhost:5299", "secret");
            let url = client
                .build_command_url("getVersion", &[])
                .expect("getVersion should build a URL");
            assert_eq!(
                url.path(),
                "/api",
                "every LazyLibrarian command targets the /api path",
            );
        }

        #[test]
        fn percent_encodes_special_chars_in_params() {
            let client = LazyLibrarianClient::new("http://localhost:5299", "secret");
            let url = client
                .build_command_url("searchItem", &[("item", "a & b=c")])
                .expect("special characters should be percent-encoded, not rejected");
            let query = url.query().unwrap_or_default();
            assert!(
                !query.contains("a & b=c"),
                "raw special characters must NOT appear unencoded: got {query}",
            );
            assert!(
                query.contains("a+%26+b%3Dc") || query.contains("a+%26+b%3Dc"),
                "the ampersand and equals must be percent-encoded: got {query}",
            );
        }
    }
}

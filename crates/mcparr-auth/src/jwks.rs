//! `JWKS` (`JSON` Web Key Set) fetching and caching.
//!
//! The [`JwksClient`] fetches signing keys from an `OIDC` provider's `JWKS`
//! endpoint and caches them. When a token's `kid` (key ID) is not in the cache,
//! the client re-fetches the `JWKS` to pick up key rotations.
//!
//! # `SSRF` mitigation
//!
//! Before issuing the `HTTP` request, the client resolves the endpoint hostname
//! via `DNS` and rejects any address that falls in a private or reserved range.
//! This prevents an attacker who controls the `JWKS` `URL` from making the
//! server fetch arbitrary internal resources. The blocked ranges are:
//!
//! | Range | Description |
//! |-------|-------------|
//! | `10.0.0.0/8` | `RFC1918` private |
//! | `172.16.0.0/12` | `RFC1918` private |
//! | `192.168.0.0/16` | `RFC1918` private |
//! | `127.0.0.0/8` | `IPv4` loopback |
//! | `169.254.0.0/16` | link-local |
//! | `fc00::/7` | `IPv6` unique local |
//! | `fe80::/10` | `IPv6` link-local |
//!
//! Hostnames in the [`SsrfConfig`] allowlist bypass the check, which lets
//! development environments point at `localhost`-bound identity providers.

use std::net::IpAddr;
use std::sync::Arc;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use ipnet::IpNet;
use jsonwebtoken::jwk::JwkSet;
use tokio::sync::RwLock;

use crate::error::AuthError;

/// How long to cache the `JWKS` before re-fetching.
const JWKS_CACHE_TTL: Duration = Duration::from_secs(5 * 60);

/// Returns `true` when the given elapsed `age` means the cache entry is stale
/// and must be re-fetched.
///
/// Extracted from [`JwksClient::check_cache`] so the exact boundary can be
/// pinned by a unit test.
#[must_use]
pub(crate) fn cache_is_stale(age: Duration) -> bool {
    age > JWKS_CACHE_TTL
}

/// `CIDR` blocks that a `JWKS` endpoint must **not** resolve into.
///
/// Mirrors the ranges enumerated in the `MCP` Security Best Practices `SSRF`
/// guidance.
const BLOCKED_RANGES: &[&str] = &[
    "10.0.0.0/8",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "fc00::/7",
    "fe80::/10",
];

/// Pre-parsed [`BLOCKED_RANGES`], converted to [`IpNet`] once at first use.
///
/// The source table holds compile-time constants known to be valid `CIDR`
/// strings; parsing them here — at initialisation time — lets the hot path
/// iterate over already-parsed networks instead of re-parsing on every check.
/// If the table is ever edited incorrectly this `panic`s exactly once on first
/// access, surfacing the programmer error immediately.
static BLOCKED_NETS: LazyLock<Vec<IpNet>> = LazyLock::new(|| {
    BLOCKED_RANGES
        .iter()
        .map(|range| {
            range
                .parse::<IpNet>()
                .unwrap_or_else(|_| panic!("BLOCKED_RANGES entry '{range}' is not valid CIDR"))
        })
        .collect()
});

/// Configuration for the `SSRF` guard.
///
/// By default the guard rejects all private/reserved ranges. Populate
/// [`SsrfConfig::allowed_hosts`] with hostnames that should bypass the check —
/// for example `localhost` in a development environment where the `OIDC`
/// provider runs on the same machine.
#[derive(Debug, Clone, Default)]
pub struct SsrfConfig {
    /// Hostnames (matched case-insensitively, as `ASCII`) whose resolved
    /// addresses are exempt from the private-range block list.
    ///
    /// Typical entries: `localhost`, an `IP` literal used in tests, or the
    /// short hostname of an internal `OIDC` provider.
    pub allowed_hosts: Vec<String>,
}

impl SsrfConfig {
    /// Construct an empty (strictest) configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a hostname to the allowlist.
    #[must_use]
    pub fn allow_host(mut self, host: impl Into<String>) -> Self {
        self.allowed_hosts.push(host.into().to_ascii_lowercase());
        self
    }

    /// Returns `true` if `host` is on the allowlist.
    ///
    /// The comparison is case-insensitive and matches the host as given — it
    /// does **not** resolve `DNS`.
    fn is_allowed(&self, host: &str) -> bool {
        let lower = host.to_ascii_lowercase();
        self.allowed_hosts.contains(&lower)
    }
}

/// Returns `Ok(())` if `addr` does not fall in any blocked range.
pub(crate) fn check_ip(addr: IpAddr) -> Result<(), AuthError> {
    for net in BLOCKED_NETS.iter() {
        if net.contains(&addr) {
            return Err(AuthError::JwksFetch {
                url: addr.to_string(),
                err: format!("address {addr} falls in blocked private/reserved range"),
            });
        }
    }
    Ok(())
}

/// Resolve `host` via the system resolver and reject if every address is
/// blocked. A single allowed address short-circuits success.
pub(crate) async fn assert_host_safe(host: &str, ssrf: &SsrfConfig) -> Result<(), AuthError> {
    // Allowlisted hostnames bypass the `IP` check entirely. This is the
    // escape hatch for development (`localhost`).
    if ssrf.is_allowed(host) {
        return Ok(());
    }

    // If the "host" is already an `IP` literal there is no `DNS` step; just
    // check it directly.
    if let Ok(addr) = host.parse::<IpAddr>() {
        return check_ip(addr);
    }

    let addrs = tokio::net::lookup_host(format!("{host}:0"))
        .await
        .map_err(|err| AuthError::JwksFetch {
            url: host.to_string(),
            err: format!("DNS resolution failed for '{host}': {err}"),
        })?;

    for socket_addr in addrs {
        let ip = socket_addr.ip();
        // If any resolved address passes, we allow the fetch. This matches the
        // common pattern where a host has both internal and external records.
        if check_ip(ip).is_ok() {
            return Ok(());
        }
    }

    // Every resolved address was blocked.
    Err(AuthError::JwksFetch {
        url: host.to_string(),
        err: format!("'{host}' resolves only to private/reserved IP ranges"),
    })
}

/// A cached `JWKS` with its fetch time.
#[derive(Debug)]
struct CachedJwks {
    /// The parsed key set.
    keys: JwkSet,
    /// When the key set was fetched.
    fetched_at: Instant,
}

/// An async client that fetches and caches `JWKS` from an `OIDC` provider.
#[derive(Debug)]
pub(crate) struct JwksClient {
    /// The `JWKS` endpoint `URL`.
    url: String,
    /// The cached key set.
    cached: RwLock<Option<CachedJwks>>,
    /// The inner `HTTP` client.
    http: reqwest::Client,
    /// `SSRF` guard configuration.
    ssrf: SsrfConfig,
}

impl JwksClient {
    /// Construct a new [`JwksClient`] with a custom [`SsrfConfig`].
    #[must_use]
    pub(crate) fn with_ssrf_config(url: impl Into<String>, ssrf: SsrfConfig) -> Self {
        Self {
            url: url.into(),
            cached: RwLock::new(None),
            http: reqwest::Client::new(),
            ssrf,
        }
    }

    /// Find the key with the given `kid`, re-fetching the `JWKS` if the cache
    /// is stale or does not contain the key.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::JwksFetch`] if the endpoint is unreachable (or
    /// blocked by the `SSRF` guard), or [`AuthError::KeyNotFound`] if the key
    /// ID is not present after a fresh fetch.
    pub async fn find_key(&self, kid: &str) -> Result<Arc<jsonwebtoken::jwk::Jwk>, AuthError> {
        if let Some(key) = self.check_cache(kid).await {
            return Ok(Arc::new(key));
        }

        self.refresh().await?;

        if let Some(key) = self.check_cache(kid).await {
            return Ok(Arc::new(key));
        }

        Err(AuthError::KeyNotFound {
            kid: kid.to_string(),
        })
    }

    /// Check the in-memory cache for a key with the given `kid`.
    async fn check_cache(&self, kid: &str) -> Option<jsonwebtoken::jwk::Jwk> {
        let cache = self.cached.read().await;
        let cached = cache.as_ref()?;
        if cache_is_stale(cached.fetched_at.elapsed()) {
            return None;
        }
        cached
            .keys
            .keys
            .iter()
            .find(|k| k.common.key_id.as_deref() == Some(kid))
            .cloned()
    }

    /// Force-fetch the `JWKS` and update the cache.
    ///
    /// The `SSRF` guard runs before any network `I/O`: the hostname is
    /// resolved and every resulting address is checked against
    /// [`BLOCKED_RANGES`]. Only if at least one address is safe does the
    /// `HTTP` request proceed.
    async fn refresh(&self) -> Result<(), AuthError> {
        // --- SSRF guard -------------------------------------------------
        let parsed = self
            .url
            .parse::<url::Url>()
            .map_err(|err| AuthError::JwksFetch {
                url: self.url.clone(),
                err: format!("invalid URL: {err}"),
            })?;

        let host = parsed.host_str().ok_or_else(|| AuthError::JwksFetch {
            url: self.url.clone(),
            err: "URL has no host component".to_string(),
        })?;

        assert_host_safe(host, &self.ssrf).await?;
        // --- end SSRF guard ---------------------------------------------

        let response =
            self.http
                .get(&self.url)
                .send()
                .await
                .map_err(|err| AuthError::JwksFetch {
                    url: self.url.clone(),
                    err: err.to_string(),
                })?;

        let jwks: JwkSet = response.json().await.map_err(|err| AuthError::JwksFetch {
            url: self.url.clone(),
            err: err.to_string(),
        })?;

        let mut cache = self.cached.write().await;
        *cache = Some(CachedJwks {
            keys: jwks,
            fetched_at: Instant::now(),
        });

        Ok(())
    }
}

#[cfg(test)]
mod ssrf_tests {
    use super::*;

    /// Helper: run the guard against a raw `IpAddr` and report whether it is
    /// blocked.
    fn is_blocked(addr: &str) -> bool {
        let ip: IpAddr = addr.parse().expect("valid IP literal");
        check_ip(ip).is_err()
    }

    #[test]
    fn blocks_private_v4_ranges() {
        assert!(is_blocked("10.0.0.1"));
        assert!(is_blocked("10.255.255.255"));
        assert!(is_blocked("172.16.0.1"));
        assert!(is_blocked("172.31.255.255"));
        assert!(is_blocked("192.168.1.1"));
        assert!(is_blocked("192.168.0.0"));
    }

    #[test]
    fn blocks_loopback_v4() {
        assert!(is_blocked("127.0.0.1"));
        assert!(is_blocked("127.255.255.255"));
        assert!(is_blocked("127.0.0.0"));
    }

    #[test]
    fn blocks_link_local_v4() {
        assert!(is_blocked("169.254.0.1"));
        assert!(is_blocked("169.254.169.254"));
        assert!(is_blocked("169.254.255.255"));
    }

    #[test]
    fn blocks_private_v6_ranges() {
        assert!(is_blocked("fc00::1"));
        assert!(is_blocked("fd12:3456:789a::1"));
        assert!(is_blocked("fe80::1"));
        assert!(is_blocked("fe80::1234:5678:9abc:def0"));
    }

    #[test]
    fn allows_public_addresses() {
        assert!(!is_blocked("8.8.8.8"));
        assert!(!is_blocked("1.1.1.1"));
        assert!(!is_blocked("203.0.113.5"));
        assert!(!is_blocked("2606:4700:4700::1111"));
        assert!(!is_blocked("2001:4860:4860::8888"));
    }

    #[test]
    fn does_not_block_addresses_adjacent_to_private_ranges() {
        // 172.15.x.x and 172.32.x.x are outside 172.16.0.0/12
        assert!(!is_blocked("172.15.0.1"));
        assert!(!is_blocked("172.32.0.1"));
        // 11.0.0.1 is outside 10.0.0.0/8
        assert!(!is_blocked("11.0.0.1"));
        // 128.0.0.1 is outside 127.0.0.0/8
        assert!(!is_blocked("128.0.0.1"));
        // 168.254.0.1 is outside 169.254.0.0/16
        assert!(!is_blocked("168.254.0.1"));
        // 170.0.0.1 is outside 169.254.0.0/16
        assert!(!is_blocked("170.0.0.1"));
    }

    #[tokio::test]
    async fn rejects_ip_literal_in_blocked_range() {
        let client =
            JwksClient::with_ssrf_config("http://10.0.0.1/jwks.json", SsrfConfig::default());
        let err = client.refresh().await.expect_err("10.x should be blocked");
        assert!(
            matches!(err, AuthError::JwksFetch { .. }),
            "expected JwksFetch, got {err:?}"
        );
    }

    #[tokio::test]
    async fn rejects_loopback_ip_literal_without_allowlist() {
        let client =
            JwksClient::with_ssrf_config("http://127.0.0.1:8080/jwks.json", SsrfConfig::default());
        let err = client
            .refresh()
            .await
            .expect_err("127.x should be blocked without allowlist");
        assert!(
            matches!(err, AuthError::JwksFetch { .. }),
            "expected JwksFetch, got {err:?}"
        );
    }

    #[tokio::test]
    async fn rejects_link_local_ip_literal() {
        let client =
            JwksClient::with_ssrf_config("http://169.254.169.254/jwks.json", SsrfConfig::default());
        let err = client
            .refresh()
            .await
            .expect_err("169.254.x should be blocked");
        assert!(
            matches!(err, AuthError::JwksFetch { .. }),
            "expected JwksFetch, got {err:?}"
        );
    }

    #[tokio::test]
    async fn allowlist_permits_localhost() {
        let ssrf = SsrfConfig::new().allow_host("localhost");
        let client = JwksClient::with_ssrf_config("http://localhost:8080/jwks.json", ssrf);
        // The guard should pass (no error from the SSRF check). The subsequent
        // HTTP fetch will fail because nothing is listening, but that failure
        // should be a transport error, NOT an SSRF block.
        let err = client.refresh().await.expect_err("nothing is listening");
        let msg = err.to_string();
        assert!(
            !msg.contains("private/reserved"),
            "allowlisted host should not be SSRF-blocked, got: {msg}"
        );
    }

    #[tokio::test]
    async fn allowlist_permits_127_ip_literal() {
        let ssrf = SsrfConfig::new().allow_host("127.0.0.1");
        let client = JwksClient::with_ssrf_config("http://127.0.0.1:0/jwks.json", ssrf);
        let err = client.refresh().await.expect_err("port 0 won't connect");
        let msg = err.to_string();
        assert!(
            !msg.contains("private/reserved"),
            "allowlisted IP should not be SSRF-blocked, got: {msg}"
        );
    }

    #[tokio::test]
    async fn allowlist_is_case_insensitive() {
        let ssrf = SsrfConfig::new().allow_host("LOCALHOST");
        assert!(ssrf.is_allowed("localhost"));
        assert!(ssrf.is_allowed("Localhost"));
        assert!(!ssrf.is_allowed("remote"));
    }

    #[test]
    fn cache_is_stale_treats_age_above_ttl_as_stale() {
        // Real code: stale iff age > 5*60 = 300s.
        // `*`->`+` constant mutant: TTL becomes 65s, so 200s is wrongly stale.
        assert!(
            super::cache_is_stale(Duration::from_secs(301)),
            "an age above the TTL must be considered stale"
        );
        // Below the mutant threshold (65s) but within the real TTL (300s).
        assert!(
            !super::cache_is_stale(Duration::from_secs(200)),
            "an age below the 5-minute TTL must not be considered stale"
        );
    }

    #[test]
    fn cache_is_stale_treats_age_at_exactly_the_ttl_as_not_stale() {
        // At the boundary (300s), real code (>) is NOT stale.
        // `>`->`>=` mutant: 300s IS stale → assertion fails.
        // `>`->`==` mutant: 300s IS stale → assertion fails.
        assert!(
            !super::cache_is_stale(Duration::from_secs(300)),
            "an age exactly at the TTL must NOT be considered stale (strictly greater)"
        );
    }

    #[tokio::test]
    async fn assert_host_safe_accepts_public_ip_literal() {
        // A public IP literal must pass the guard (the mutant that replaces
        // the whole function body with Ok(()) would also pass here, so this
        // test alone does not kill it — but the blocked-range test below does).
        let result = assert_host_safe("8.8.8.8", &SsrfConfig::default()).await;
        assert!(
            result.is_ok(),
            "a public IP literal should pass the SSRF guard, got: {result:?}",
        );
    }

    #[tokio::test]
    async fn assert_host_safe_rejects_private_ip_literal_without_allowlist() {
        // The `replace assert_host_safe -> Ok(())` mutant accepts everything;
        // this test fails under that mutant because the real code rejects a
        // private IP literal.
        let result = assert_host_safe("10.0.0.5", &SsrfConfig::default()).await;
        assert!(
            result.is_err(),
            "a private IP literal must be rejected without an allowlist, got: {result:?}",
        );
    }

    #[tokio::test]
    async fn assert_host_safe_allowlist_bypasses_private_ip_literal() {
        // The allowlisted-host short-circuit must run before the IP check, so
        // a private IP on the allowlist passes the guard. Under the
        // `assert_host_safe -> Ok(())` mutant this also passes, but combined
        // with the reject test above the two pin both branches.
        let ssrf = SsrfConfig::new().allow_host("10.0.0.5");
        let result = assert_host_safe("10.0.0.5", &ssrf).await;
        assert!(
            result.is_ok(),
            "an allowlisted private IP literal should bypass the SSRF guard, got: {result:?}",
        );
    }
}

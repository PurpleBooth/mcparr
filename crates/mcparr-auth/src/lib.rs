//! `OIDC` / `JWKS` token validation for `mcparr` `MCP` servers.
//!
//! When configured, the server validates `JWT` bearer tokens presented by `MCP`
//! clients against the identity provider's `JSON` Web Key Set (`JWKS`)
//! endpoint. Only clients with a valid, unexpired token signed by the trusted
//! issuer are allowed to complete the `MCP` `initialize` handshake.
//!
//! This implements the resource-server side of the `OAuth2`/`OIDC` flow:
//! the client obtains a token from the identity provider (`Authentik`,
//! `Keycloak`, `Dex`, etc.) and presents it to the server. The server fetches
//! the signing keys from the `JWKS` endpoint, verifies the token signature,
//! checks the `issuer` (`iss`) and `audience` (`aud`) claims, and confirms the
//! token has not expired.

mod authenticator;
mod error;
mod jwks;
mod jwt_issuer;
mod validator;

pub use authenticator::{Authenticator, Credentials, StaticTokenAuthenticator};
pub use error::AuthError;
pub use jwks::SsrfConfig;
pub use jwt_issuer::TokenIssuer;
pub use validator::{AuthProvider, AuthValidation};

#[cfg(test)]
mod tests;

use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use tracing::{debug, warn};

use super::claims::AuthentikClaims;
use super::config::AuthConfig;
use super::error::AuthError;
use super::jwks::JwksCache;
use super::user::AuthenticatedUser;

/// JWT validator for Authentik tokens
pub struct JwtValidator {
    config: AuthConfig,
    jwks_cache: JwksCache,
}

impl JwtValidator {
    /// Create a new JWT validator with the given configuration
    pub fn new(config: AuthConfig) -> Self {
        let jwks_url = config.get_jwks_url();
        let cache_duration = config.jwks_cache_duration;

        Self {
            config,
            jwks_cache: JwksCache::new(jwks_url, cache_duration),
        }
    }

    /// Validate a JWT token and return the claims
    pub async fn validate(&self, token: &str) -> Result<AuthentikClaims, AuthError> {
        // Decode the header to get the key ID
        let header = decode_header(token)
            .map_err(|e| AuthError::DecodeError(format!("invalid token header: {}", e)))?;

        let kid = header
            .kid
            .ok_or_else(|| AuthError::DecodeError("token missing kid header".to_string()))?;

        debug!(kid = %kid, "validating JWT");

        // Get the key from JWKS
        let jwk = self.jwks_cache.get_key(&kid).await?;

        // Convert JWK to decoding key
        let decoding_key = DecodingKey::from_jwk(&jwk)
            .map_err(|e| AuthError::DecodeError(format!("invalid JWK: {}", e)))?;

        // Set up validation
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[&self.config.issuer_url]);

        // Configure audience validation
        if !self.config.audiences.is_empty() {
            validation.set_audience(&self.config.audiences);
        } else {
            validation.validate_aud = false;
        }

        // Apply clock skew
        validation.leeway = self.config.clock_skew.as_secs();

        // Decode and validate the token
        let token_data = decode::<AuthentikClaims>(token, &decoding_key, &validation)
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
                jsonwebtoken::errors::ErrorKind::ImmatureSignature => AuthError::TokenNotYetValid,
                jsonwebtoken::errors::ErrorKind::InvalidSignature => AuthError::InvalidSignature,
                jsonwebtoken::errors::ErrorKind::InvalidIssuer => AuthError::InvalidIssuer {
                    expected: self.config.issuer_url.clone(),
                    actual: "unknown".to_string(),
                },
                jsonwebtoken::errors::ErrorKind::InvalidAudience => AuthError::InvalidAudience,
                _ => AuthError::DecodeError(e.to_string()),
            })?;

        let claims = token_data.claims;

        // Validate additional claims
        self.validate_claims(&claims)?;

        debug!(sub = %claims.sub, "JWT validated successfully");
        Ok(claims)
    }

    /// Validate and extract an authenticated user from a JWT token
    pub async fn validate_user(&self, token: &str) -> Result<AuthenticatedUser, AuthError> {
        let claims = self.validate(token).await?;
        AuthenticatedUser::from_claims(&claims)
    }

    /// Validate additional claims beyond standard JWT validation
    fn validate_claims(&self, claims: &AuthentikClaims) -> Result<(), AuthError> {
        // Check email requirement
        if self.config.require_email && claims.email.is_none() {
            return Err(AuthError::MissingClaim("email".to_string()));
        }

        // Check required groups
        if let Some(ref required_groups) = self.config.required_groups {
            let user_groups = claims.groups.as_ref().map(|g| g.as_slice()).unwrap_or(&[]);
            let has_required_group = required_groups
                .iter()
                .any(|rg| user_groups.iter().any(|ug| ug == rg));

            if !has_required_group {
                warn!(
                    required = ?required_groups,
                    user_groups = ?user_groups,
                    "user missing required groups"
                );
                return Err(AuthError::InsufficientPermissions);
            }
        }

        // Manual timestamp validation with clock skew (belt and suspenders)
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let skew = self.config.clock_skew.as_secs() as i64;

        if claims.exp < now - skew {
            return Err(AuthError::TokenExpired);
        }

        if let Some(nbf) = claims.nbf {
            if nbf > now + skew {
                return Err(AuthError::TokenNotYetValid);
            }
        }

        Ok(())
    }
}

/// Extract bearer token from Authorization header
pub fn extract_bearer_token(auth_header: &str) -> Result<&str, AuthError> {
    if !auth_header.starts_with("Bearer ") {
        return Err(AuthError::InvalidHeaderFormat);
    }

    let token = auth_header.trim_start_matches("Bearer ").trim();
    if token.is_empty() {
        return Err(AuthError::InvalidHeaderFormat);
    }

    Ok(token)
}

/// Map auth errors to HTTP status codes (for use in middleware)
pub fn auth_error_to_status_code(error: &AuthError) -> u16 {
    match error {
        AuthError::MissingHeader | AuthError::InvalidHeaderFormat => 401,
        AuthError::TokenExpired | AuthError::TokenNotYetValid => 401,
        AuthError::InvalidSignature | AuthError::InvalidIssuer { .. } | AuthError::InvalidAudience => 401,
        AuthError::KeyNotFound | AuthError::DecodeError(_) => 401,
        AuthError::InvalidSubjectFormat | AuthError::MissingClaim(_) => 401,
        AuthError::InsufficientPermissions => 403,
        AuthError::JwksFetchError(_) => 503,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_bearer_token_valid() {
        let token = extract_bearer_token("Bearer abc123").unwrap();
        assert_eq!(token, "abc123");
    }

    #[test]
    fn test_extract_bearer_token_with_whitespace() {
        let token = extract_bearer_token("Bearer   abc123  ").unwrap();
        assert_eq!(token, "abc123");
    }

    #[test]
    fn test_extract_bearer_token_invalid_prefix() {
        let result = extract_bearer_token("Basic abc123");
        assert!(matches!(result, Err(AuthError::InvalidHeaderFormat)));
    }

    #[test]
    fn test_extract_bearer_token_empty() {
        let result = extract_bearer_token("Bearer ");
        assert!(matches!(result, Err(AuthError::InvalidHeaderFormat)));
    }

    #[test]
    fn test_auth_error_to_status_code() {
        assert_eq!(auth_error_to_status_code(&AuthError::MissingHeader), 401);
        assert_eq!(auth_error_to_status_code(&AuthError::TokenExpired), 401);
        assert_eq!(auth_error_to_status_code(&AuthError::InsufficientPermissions), 403);
        assert_eq!(
            auth_error_to_status_code(&AuthError::JwksFetchError("test".to_string())),
            503
        );
    }
}

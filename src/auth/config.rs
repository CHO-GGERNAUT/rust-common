use std::time::Duration;

/// Configuration for Authentik JWT authentication
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// OIDC issuer URL (e.g., https://auth.example.com/application/o/myapp/)
    pub issuer_url: String,

    /// Expected audience values (at least one must match)
    pub audiences: Vec<String>,

    /// JWKS endpoint URL (defaults to {issuer_url}/jwks/ if not specified)
    pub jwks_url: Option<String>,

    /// How long to cache JWKS keys (default: 1 hour)
    pub jwks_cache_duration: Duration,

    /// Whether to require email claim
    pub require_email: bool,

    /// Required groups (user must have at least one)
    pub required_groups: Option<Vec<String>>,

    /// Clock skew tolerance for exp/nbf validation (default: 60 seconds)
    pub clock_skew: Duration,
}

impl AuthConfig {
    /// Create a new AuthConfig with required fields
    pub fn new(issuer_url: impl Into<String>, audiences: Vec<String>) -> Self {
        Self {
            issuer_url: issuer_url.into(),
            audiences,
            jwks_url: None,
            jwks_cache_duration: Duration::from_secs(3600),
            require_email: false,
            required_groups: None,
            clock_skew: Duration::from_secs(60),
        }
    }

    /// Set custom JWKS URL
    pub fn with_jwks_url(mut self, url: impl Into<String>) -> Self {
        self.jwks_url = Some(url.into());
        self
    }

    /// Set JWKS cache duration
    pub fn with_jwks_cache_duration(mut self, duration: Duration) -> Self {
        self.jwks_cache_duration = duration;
        self
    }

    /// Set whether email is required
    pub fn with_require_email(mut self, require: bool) -> Self {
        self.require_email = require;
        self
    }

    /// Set required groups
    pub fn with_required_groups(mut self, groups: Vec<String>) -> Self {
        self.required_groups = Some(groups);
        self
    }

    /// Set clock skew tolerance
    pub fn with_clock_skew(mut self, duration: Duration) -> Self {
        self.clock_skew = duration;
        self
    }

    /// Get the JWKS URL (uses default if not explicitly set)
    pub fn get_jwks_url(&self) -> String {
        self.jwks_url.clone().unwrap_or_else(|| {
            let base = self.issuer_url.trim_end_matches('/');
            format!("{}/jwks/", base)
        })
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            issuer_url: String::new(),
            audiences: Vec::new(),
            jwks_url: None,
            jwks_cache_duration: Duration::from_secs(3600),
            require_email: false,
            required_groups: None,
            clock_skew: Duration::from_secs(60),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_jwks_url() {
        let config = AuthConfig::new("https://auth.example.com/application/o/myapp", vec![]);
        assert_eq!(
            config.get_jwks_url(),
            "https://auth.example.com/application/o/myapp/jwks/"
        );
    }

    #[test]
    fn test_custom_jwks_url() {
        let config = AuthConfig::new("https://auth.example.com", vec![])
            .with_jwks_url("https://auth.example.com/.well-known/jwks.json");
        assert_eq!(
            config.get_jwks_url(),
            "https://auth.example.com/.well-known/jwks.json"
        );
    }

    #[test]
    fn test_builder_pattern() {
        let config = AuthConfig::new("https://auth.example.com", vec!["my-app".to_string()])
            .with_require_email(true)
            .with_required_groups(vec!["admin".to_string()])
            .with_clock_skew(Duration::from_secs(30));

        assert!(config.require_email);
        assert_eq!(config.required_groups, Some(vec!["admin".to_string()]));
        assert_eq!(config.clock_skew, Duration::from_secs(30));
    }
}

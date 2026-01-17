use std::sync::Arc;
use std::time::{Duration, Instant};

use jsonwebtoken::jwk::JwkSet;
use tokio::sync::RwLock;
use tracing::{debug, warn};

use super::error::AuthError;

/// Cached JWKS data with expiration
struct CachedJwks {
    jwks: JwkSet,
    fetched_at: Instant,
}

/// JWKS cache with automatic refresh
pub struct JwksCache {
    jwks_url: String,
    cache_duration: Duration,
    cache: Arc<RwLock<Option<CachedJwks>>>,
    http_client: reqwest::Client,
}

impl JwksCache {
    /// Create a new JWKS cache
    pub fn new(jwks_url: String, cache_duration: Duration) -> Self {
        Self {
            jwks_url,
            cache_duration,
            cache: Arc::new(RwLock::new(None)),
            http_client: reqwest::Client::new(),
        }
    }

    /// Get the JWKS, fetching from remote if cache is expired or empty
    pub async fn get_jwks(&self) -> Result<JwkSet, AuthError> {
        // Check if we have a valid cached version
        {
            let cache = self.cache.read().await;
            if let Some(ref cached) = *cache {
                if cached.fetched_at.elapsed() < self.cache_duration {
                    debug!("using cached JWKS");
                    return Ok(cached.jwks.clone());
                }
            }
        }

        // Cache is expired or empty, fetch new JWKS
        self.fetch_and_cache().await
    }

    /// Force refresh the JWKS cache (useful when a key is not found)
    pub async fn refresh(&self) -> Result<JwkSet, AuthError> {
        debug!("forcing JWKS refresh");
        self.fetch_and_cache().await
    }

    /// Fetch JWKS from remote and update cache
    async fn fetch_and_cache(&self) -> Result<JwkSet, AuthError> {
        debug!(url = %self.jwks_url, "fetching JWKS");

        let response = self
            .http_client
            .get(&self.jwks_url)
            .send()
            .await
            .map_err(|e| AuthError::JwksFetchError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "JWKS fetch failed");
            return Err(AuthError::JwksFetchError(format!(
                "HTTP {}: {}",
                status, body
            )));
        }

        let jwks: JwkSet = response
            .json()
            .await
            .map_err(|e| AuthError::JwksFetchError(format!("failed to parse JWKS: {}", e)))?;

        debug!(keys = jwks.keys.len(), "JWKS fetched successfully");

        // Update cache
        {
            let mut cache = self.cache.write().await;
            *cache = Some(CachedJwks {
                jwks: jwks.clone(),
                fetched_at: Instant::now(),
            });
        }

        Ok(jwks)
    }

    /// Get a specific key by kid, with automatic refresh on miss
    pub async fn get_key(&self, kid: &str) -> Result<jsonwebtoken::jwk::Jwk, AuthError> {
        let jwks = self.get_jwks().await?;

        // Try to find the key
        if let Some(key) = jwks.find(kid) {
            return Ok(key.clone());
        }

        // Key not found, try refreshing (might be a key rotation)
        debug!(kid = %kid, "key not found in cache, refreshing JWKS");
        let jwks = self.refresh().await?;

        jwks.find(kid)
            .cloned()
            .ok_or(AuthError::KeyNotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_creation() {
        let cache = JwksCache::new(
            "https://example.com/.well-known/jwks.json".to_string(),
            Duration::from_secs(3600),
        );
        assert_eq!(cache.jwks_url, "https://example.com/.well-known/jwks.json");
        assert_eq!(cache.cache_duration, Duration::from_secs(3600));
    }
}

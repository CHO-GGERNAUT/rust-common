use serde::{Deserialize, Serialize};

/// JWT claims from Authentik (OIDC-compliant)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthentikClaims {
    /// Subject identifier (UUID in Authentik)
    pub sub: String,

    /// Issuer URL
    pub iss: String,

    /// Audience (can be single string or array)
    pub aud: StringOrVec,

    /// Expiration time (Unix timestamp)
    pub exp: i64,

    /// Issued at time (Unix timestamp)
    pub iat: i64,

    /// Not before time (Unix timestamp)
    #[serde(default)]
    pub nbf: Option<i64>,

    /// User's email address
    #[serde(default)]
    pub email: Option<String>,

    /// Whether the email has been verified
    #[serde(default)]
    pub email_verified: Option<bool>,

    /// User's full name
    #[serde(default)]
    pub name: Option<String>,

    /// User's preferred username
    #[serde(default)]
    pub preferred_username: Option<String>,

    /// Groups the user belongs to
    #[serde(default)]
    pub groups: Option<Vec<String>>,
}

/// Audience can be either a single string or an array of strings
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StringOrVec {
    String(String),
    Vec(Vec<String>),
}

impl StringOrVec {
    /// Check if the audience contains a specific value
    pub fn contains(&self, value: &str) -> bool {
        match self {
            StringOrVec::String(s) => s == value,
            StringOrVec::Vec(v) => v.iter().any(|s| s == value),
        }
    }

    /// Check if any of the provided values match the audience
    pub fn contains_any(&self, values: &[String]) -> bool {
        values.iter().any(|v| self.contains(v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_or_vec_contains_string() {
        let aud = StringOrVec::String("my-app".to_string());
        assert!(aud.contains("my-app"));
        assert!(!aud.contains("other-app"));
    }

    #[test]
    fn test_string_or_vec_contains_vec() {
        let aud = StringOrVec::Vec(vec!["app1".to_string(), "app2".to_string()]);
        assert!(aud.contains("app1"));
        assert!(aud.contains("app2"));
        assert!(!aud.contains("app3"));
    }

    #[test]
    fn test_string_or_vec_contains_any() {
        let aud = StringOrVec::Vec(vec!["app1".to_string(), "app2".to_string()]);
        assert!(aud.contains_any(&["app1".to_string(), "app3".to_string()]));
        assert!(!aud.contains_any(&["app3".to_string(), "app4".to_string()]));
    }
}

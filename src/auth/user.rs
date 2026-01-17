use uuid::Uuid;

use super::claims::AuthentikClaims;
use super::error::AuthError;

/// Authenticated user extracted from a validated JWT
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    /// User ID (parsed from the `sub` claim)
    pub user_id: Uuid,

    /// Original subject claim value
    pub subject: String,

    /// User's email address (if provided)
    pub email: Option<String>,

    /// User's display name (if provided)
    pub name: Option<String>,

    /// User's preferred username (if provided)
    pub preferred_username: Option<String>,

    /// Groups the user belongs to
    pub groups: Vec<String>,
}

impl AuthenticatedUser {
    /// Create an AuthenticatedUser from validated JWT claims
    pub fn from_claims(claims: &AuthentikClaims) -> Result<Self, AuthError> {
        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AuthError::InvalidSubjectFormat)?;

        Ok(Self {
            user_id,
            subject: claims.sub.clone(),
            email: claims.email.clone(),
            name: claims.name.clone(),
            preferred_username: claims.preferred_username.clone(),
            groups: claims.groups.clone().unwrap_or_default(),
        })
    }

    /// Check if the user belongs to a specific group
    pub fn has_group(&self, group: &str) -> bool {
        self.groups.iter().any(|g| g == group)
    }

    /// Check if the user belongs to any of the specified groups
    pub fn has_any_group(&self, groups: &[&str]) -> bool {
        groups.iter().any(|g| self.has_group(g))
    }

    /// Check if the user belongs to all of the specified groups
    pub fn has_all_groups(&self, groups: &[&str]) -> bool {
        groups.iter().all(|g| self.has_group(g))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::claims::StringOrVec;

    fn create_test_claims(sub: &str, groups: Option<Vec<String>>) -> AuthentikClaims {
        AuthentikClaims {
            sub: sub.to_string(),
            iss: "https://auth.example.com".to_string(),
            aud: StringOrVec::String("my-app".to_string()),
            exp: 0,
            iat: 0,
            nbf: None,
            email: Some("test@example.com".to_string()),
            email_verified: Some(true),
            name: Some("Test User".to_string()),
            preferred_username: Some("testuser".to_string()),
            groups,
        }
    }

    #[test]
    fn test_from_claims_valid_uuid() {
        let uuid = Uuid::now_v7();
        let claims = create_test_claims(&uuid.to_string(), Some(vec!["users".to_string()]));

        let user = AuthenticatedUser::from_claims(&claims).unwrap();
        assert_eq!(user.user_id, uuid);
        assert_eq!(user.email, Some("test@example.com".to_string()));
        assert_eq!(user.name, Some("Test User".to_string()));
        assert_eq!(user.groups, vec!["users".to_string()]);
    }

    #[test]
    fn test_from_claims_invalid_uuid() {
        let claims = create_test_claims("not-a-uuid", None);
        let result = AuthenticatedUser::from_claims(&claims);
        assert!(matches!(result, Err(AuthError::InvalidSubjectFormat)));
    }

    #[test]
    fn test_has_group() {
        let uuid = Uuid::now_v7();
        let claims = create_test_claims(
            &uuid.to_string(),
            Some(vec!["users".to_string(), "admin".to_string()]),
        );

        let user = AuthenticatedUser::from_claims(&claims).unwrap();
        assert!(user.has_group("users"));
        assert!(user.has_group("admin"));
        assert!(!user.has_group("superadmin"));
    }

    #[test]
    fn test_has_any_group() {
        let uuid = Uuid::now_v7();
        let claims = create_test_claims(&uuid.to_string(), Some(vec!["users".to_string()]));

        let user = AuthenticatedUser::from_claims(&claims).unwrap();
        assert!(user.has_any_group(&["users", "admin"]));
        assert!(!user.has_any_group(&["admin", "superadmin"]));
    }

    #[test]
    fn test_has_all_groups() {
        let uuid = Uuid::now_v7();
        let claims = create_test_claims(
            &uuid.to_string(),
            Some(vec!["users".to_string(), "admin".to_string()]),
        );

        let user = AuthenticatedUser::from_claims(&claims).unwrap();
        assert!(user.has_all_groups(&["users", "admin"]));
        assert!(!user.has_all_groups(&["users", "superadmin"]));
    }
}

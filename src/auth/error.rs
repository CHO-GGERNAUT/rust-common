use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("missing Authorization header")]
    MissingHeader,

    #[error("invalid Authorization header format")]
    InvalidHeaderFormat,

    #[error("token has expired")]
    TokenExpired,

    #[error("token is not yet valid")]
    TokenNotYetValid,

    #[error("invalid token signature")]
    InvalidSignature,

    #[error("invalid issuer: expected {expected}, got {actual}")]
    InvalidIssuer { expected: String, actual: String },

    #[error("invalid audience")]
    InvalidAudience,

    #[error("missing required claim: {0}")]
    MissingClaim(String),

    #[error("insufficient permissions: required group not found")]
    InsufficientPermissions,

    #[error("failed to fetch JWKS: {0}")]
    JwksFetchError(String),

    #[error("key not found in JWKS")]
    KeyNotFound,

    #[error("failed to decode token: {0}")]
    DecodeError(String),

    #[error("invalid subject format: expected UUID")]
    InvalidSubjectFormat,
}

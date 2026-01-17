# Common Package

Shared utilities for FinanceTrack backend services.

## Installation

```toml
# Basic usage (ID macros, pagination)
common = { path = "../common" }

# With authentication support
common = { path = "../common", features = ["auth"] }
```

## Modules

### 1. ID Macro (`define_id!`)

Generates strongly-typed ID wrapper types using UUIDv7.

```rust
use common::define_id;

define_id!(UserId);
define_id!(AccountId);
define_id!(TransactionId);
```

**Generated API:**

| Method | Description |
|--------|-------------|
| `new(uuid)` | Wrap existing UUID |
| `generate()` | Generate new UUIDv7 |
| `value()` | Extract inner UUID |

**Traits implemented:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Serialize`, `Deserialize`, `Display`, `From<Uuid>`

**Usage:**

```rust
let id = UserId::generate();           // New UUIDv7
let id = UserId::new(some_uuid);       // Wrap existing
let uuid: Uuid = id.value();           // Extract
println!("{}", id);                    // Display
```

### 2. Pagination (`utils::pagination`)

Cursor-based pagination utilities.

```rust
use common::utils::{PaginationQuery, PaginatedResponse};
```

**PaginationQuery** - Request parameters:

```rust
#[derive(Deserialize)]
pub struct ListParams {
    #[serde(flatten)]
    pub pagination: PaginationQuery,
    // other filters...
}

// Usage in handler
let limit = query.pagination.limit();   // Clamped 1-100, default 20
let cursor = query.pagination.cursor(); // Option<Uuid>
```

**PaginatedResponse** - Response wrapper:

```rust
// In repository: fetch limit + 1 items
let items = repo.find_with_filter(filter).await?;

// Create response (automatically handles has_more detection)
let response = PaginatedResponse::new(
    items.into_iter().map(Response::from).collect(),
    limit,
    |item| item.id,  // ID extractor for cursor
);

// Response structure:
// {
//   "data": [...],
//   "next_cursor": "uuid-or-null",
//   "has_more": true/false
// }
```

### 3. Authentication (`auth` feature)

JWT validation with Authentik OIDC support.

```rust
use common::auth::{AuthConfig, JwtValidator, AuthenticatedUser, AuthError};
```

#### AuthConfig

```rust
let config = AuthConfig::new(
    "https://auth.example.com/application/o/myapp/",
    vec!["my-app".to_string()],
)
.with_require_email(true)
.with_required_groups(vec!["users".to_string()])
.with_clock_skew(Duration::from_secs(60));
```

| Option | Default | Description |
|--------|---------|-------------|
| `issuer_url` | required | OIDC issuer URL |
| `audiences` | required | Expected audience values |
| `jwks_url` | auto | JWKS endpoint (defaults to `{issuer}/jwks/`) |
| `jwks_cache_duration` | 1 hour | JWKS cache TTL |
| `require_email` | false | Require email claim |
| `required_groups` | None | Required group membership |
| `clock_skew` | 60s | Token time validation tolerance |

#### JwtValidator

```rust
let validator = JwtValidator::new(config);

// Validate token and get claims
let claims = validator.validate(token).await?;

// Or get AuthenticatedUser directly
let user = validator.validate_user(token).await?;
```

#### AuthenticatedUser

```rust
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub subject: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub preferred_username: Option<String>,
    pub groups: Vec<String>,
}

// Group checks
user.has_group("admin");
user.has_any_group(&["admin", "moderator"]);
user.has_all_groups(&["users", "verified"]);
```

#### Helper Functions

```rust
use common::auth::{extract_bearer_token, auth_error_to_status_code};

// Extract token from "Authorization: Bearer <token>"
let token = extract_bearer_token(header_value)?;

// Map AuthError to HTTP status code (401, 403, 503)
let status = auth_error_to_status_code(&error);
```

#### AuthError

| Error | HTTP Status |
|-------|-------------|
| `MissingHeader` | 401 |
| `InvalidHeaderFormat` | 401 |
| `TokenExpired` | 401 |
| `TokenNotYetValid` | 401 |
| `InvalidSignature` | 401 |
| `InvalidIssuer` | 401 |
| `InvalidAudience` | 401 |
| `MissingClaim` | 401 |
| `KeyNotFound` | 401 |
| `DecodeError` | 401 |
| `InvalidSubjectFormat` | 401 |
| `InsufficientPermissions` | 403 |
| `JwksFetchError` | 503 |

## Example: Axum Middleware

```rust
use axum::{extract::Request, middleware::Next, response::Response};
use common::auth::{JwtValidator, AuthenticatedUser, extract_bearer_token};

pub async fn auth_middleware(
    State(validator): State<Arc<JwtValidator>>,
    mut request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let header = request
        .headers()
        .get("Authorization")
        .ok_or((StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing token"}))))?
        .to_str()
        .map_err(|_| (StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid header"}))))?;

    let token = extract_bearer_token(header)
        .map_err(|e| (StatusCode::UNAUTHORIZED, Json(json!({"error": e.to_string()}))))?;

    let user = validator
        .validate_user(token)
        .await
        .map_err(|e| (auth_error_to_status_code(&e), Json(json!({"error": e.to_string()}))))?;

    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}
```

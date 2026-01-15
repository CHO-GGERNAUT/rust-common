# Common

Shared utilities package.

## Usage

```toml
# Cargo.toml
[dependencies]
common = { path = "../common" }
```

```rust
// ID macro
use common::define_id;
define_id!(UserId);

// Pagination
use common::utils::{PaginatedResponse, PaginationQuery};
```

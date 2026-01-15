//! Common pagination utilities for cursor-based pagination

use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_LIMIT: i32 = 20;
const MAX_LIMIT: i32 = 100;

/// Query parameters for cursor-based pagination
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PaginationQuery {
    pub cursor: Option<Uuid>,
    pub limit: Option<i32>,
}

impl PaginationQuery {
    /// Returns the limit clamped between 1 and MAX_LIMIT, defaulting to DEFAULT_LIMIT
    pub fn limit(&self) -> i32 {
        self.limit
            .map(|l| l.clamp(1, MAX_LIMIT))
            .unwrap_or(DEFAULT_LIMIT)
    }

    /// Returns the cursor for pagination
    pub fn cursor(&self) -> Option<Uuid> {
        self.cursor
    }
}

/// Response wrapper for paginated data
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub next_cursor: Option<Uuid>,
    pub has_more: bool,
}

impl<T> PaginatedResponse<T> {
    /// Creates a new paginated response
    ///
    /// # Arguments
    /// * `data` - The data items (should contain limit + 1 items if there are more pages)
    /// * `limit` - The requested page limit
    /// * `get_id` - Function to extract the ID from each item for cursor generation
    pub fn new(data: Vec<T>, limit: i32, get_id: impl Fn(&T) -> Uuid) -> Self {
        let has_more = data.len() as i32 > limit;
        let mut items = data;

        // If we fetched one extra item for pagination check, remove it
        if has_more {
            items.pop();
        }

        let next_cursor = if has_more {
            items.last().map(&get_id)
        } else {
            None
        };

        Self {
            data: items,
            next_cursor,
            has_more,
        }
    }
}

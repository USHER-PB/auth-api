// This module contains the shared structs for your application.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// This struct is the single source of truth for your 'registration' table.
// The field names MUST match your database column names exactly.
#[derive(Debug, Serialize, FromRow, Deserialize)]
pub struct Registration {
    pub user: String,
    pub password: String, // This will store the hashed password.
}
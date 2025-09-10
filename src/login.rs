use actix_web::{post, web, HttpResponse, Responder};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordVerifier},
};
use serde::Deserialize;
use sqlx::{prelude::*};

use crate::Db;
// Import the shared `Registration` struct.
use crate::models::Registration;

// This struct is for the incoming login request from the user.
// It's good practice to keep this separate from your database struct.
#[derive(Debug, Deserialize)]
struct LoginCredentials {
    user: String,
    password: String,
}

#[post("/login")]
pub async fn login(
    credentials: web::Json<LoginCredentials>,
    data: web::Data<Db>,
) -> impl Responder {
    // 1. Get the user's stored data from the database.
  let stored_user_result = sqlx::query_as::<_, Registration>(
        "SELECT * FROM registration  WHERE user = $1"
    )
    .bind(Registration.user)
  
    .fetch_optional(&data.db)
    .await;

    let stored_user = match stored_user_result {
        Ok(Some(user)) => user,
        Ok(None) => return HttpResponse::Unauthorized().body("Invalid username or password"),
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            return HttpResponse::InternalServerError().body("Database error");
        }
    };

    // 2. Parse the stored hash string.
    let parsed_hash = match PasswordHash::new(&stored_user.password) {
        Ok(hash) => hash,
        Err(e) => {
            eprintln!("Error parsing stored hash: {:?}", e);
            return HttpResponse::InternalServerError().body("Error with stored password hash");
        }
    };
    
    // 3. Verify the user's provided password against the stored hash.
    let is_valid = Argon2::default()
        .verify_password(credentials.password.as_bytes(), &parsed_hash)
        .is_ok();
        
    if is_valid {
        HttpResponse::Ok().body(format!("Login successful for {}", stored_user.user))
    } else {
        HttpResponse::Unauthorized().body("Invalid username or password")
    }
}
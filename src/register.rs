
use crate::Db;
use actix_web::{post, web, HttpResponse, Responder};
use argon2::{
    password_hash::{Error as PasswordHashError, SaltString},
    Argon2, PasswordHasher,
};
use argon2::password_hash::rand_core::OsRng;
// Import the shared `Registration` struct from our models module.
use crate::models::Registration;

#[post("/register")]
pub async fn registration(user: web::Json<Registration>, data: web::Data<Db>) -> impl Responder {
    let hashed_password = match password_hash(&user.password) {
        Ok(hash) => hash,
        Err(e) => {
            eprintln!("Error hashing password: {:?}", e);
            return HttpResponse::InternalServerError().body("Failed to hash password");
        }
    };

    let result = sqlx::query!(
        "INSERT INTO registration (user, password) VALUES ($1, $2)",
        user.user,
        hashed_password
    )
    .execute(&data.db)
    .await;

    match result {
        Ok(_) => HttpResponse::Ok().body("User registered successfully!"),
        Err(e) => {
            eprintln!("Database error during registration: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to register user")
        }
    }
}

// Helper function to hash a password using Argon2.
fn password_hash(password: &str) -> Result<String, PasswordHashError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();
    let password_hash = argon.hash_password(password.as_bytes(), &salt)?;
    Ok(password_hash.to_string())
}
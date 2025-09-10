use actix_web::{web, App, HttpServer};
use sqlx::{PgPool, Postgres, Pool};

#[derive(Clone, Debug)]
pub struct Db {
    pub db: Pool<Postgres>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load DATABASE_URL from env
    let db_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in the environment");

    // Establish DB connection
    let db_pool = sqlx::postgres::PgPool::connect(&db_url)
        .await
        .expect("Failed to connect to database");

    // Wrap in our Db struct
    let db_data = web::Data::new(Db { db: db_pool });

    // Launch the server
    HttpServer::new(move || {
        App::new()
            .app_data(db_data.clone())
            .service(register::registration) 
            .service(login::login)
    })
    .bind("0.0.0.0:8000")?
    .run()
    .await
}
mod register;
mod login;
mod models;
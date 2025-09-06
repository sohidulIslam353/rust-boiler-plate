use actix_web::{App, HttpServer};
use dotenvy::dotenv;

use std::io;

mod app;
mod config;
mod routes;

#[actix_web::main]
async fn main() -> io::Result<()> {
    // .env Load
    dotenv().ok();

    // Database Connection
    let _ = config::database::get_database_connection().await;
    println!("Connected to PostgreSQL!");

    HttpServer::new(|| App::new().configure(routes::register))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}

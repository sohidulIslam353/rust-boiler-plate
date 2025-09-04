use actix_web::{App, HttpServer};
use std::io;

mod app;
mod routes;

#[actix_web::main]
async fn main() -> io::Result<()> {
    HttpServer::new(|| App::new().configure(routes::register))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}

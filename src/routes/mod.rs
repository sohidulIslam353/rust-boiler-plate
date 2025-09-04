use actix_web::web;

pub mod admin;
pub mod index;
pub mod user;

pub fn register(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/admin").configure(admin::config));
    cfg.service(web::scope("/user").configure(user::config));
    cfg.service(web::scope("/").configure(index::config)); // Moved root to index
}

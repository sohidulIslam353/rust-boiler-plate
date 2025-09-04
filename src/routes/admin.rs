use crate::app::controllers::admin::admin_controller;
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/index").route(web::get().to(admin_controller::index)), // Basic version
    );
}

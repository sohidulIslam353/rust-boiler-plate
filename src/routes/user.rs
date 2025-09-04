use crate::app::controllers::user::index_controller;
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/index").route(web::get().to(index_controller::index)));
}

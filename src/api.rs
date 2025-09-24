use actix_web::{post, web, HttpResponse, Responder};
use std::sync::{Arc, Mutex};
use crate::tx::Tx;

pub struct AppState {
    pub tx_pool: Arc<Mutex<Vec<Tx>>>,
}

#[post("/tx")]
async fn submit_tx(tx: web::Json<Tx>, data: web::Data<AppState>) -> impl Responder {
    let mut pool = data.tx_pool.lock().unwrap();
    pool.push(tx.into_inner());
    HttpResponse::Ok().body("Transaction accepted")
}
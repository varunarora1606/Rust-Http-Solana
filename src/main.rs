use std::io::Error;

use actix_web::{
    App, HttpServer,
    web::{get, post},
};

use crate::routes::{create_token, generate_keypair, mint_token, send_sol, send_token, sign_message, verify_message};

pub mod outputs;
pub mod routes;
pub mod request;

#[actix_web::main]
async fn main() -> Result<(), Error> {
    HttpServer::new(|| {
        App::new()
            .route("/keypair", get().to(generate_keypair))
            .route("/token/create", post().to(create_token))
            .route("/token/mint", post().to(mint_token))
            .route("/message/sign", post().to(sign_message))
            .route("/message/verify", post().to(verify_message))
            .route("/send/sol", post().to(send_sol))
            .route("/send/token", post().to(send_token))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

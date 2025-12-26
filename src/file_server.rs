use actix_files as fs;
use actix_web::{App, HttpServer, Responder, get};

#[get("/")]
async fn index() -> impl Responder {
    "Healthy"
}

pub async fn start_server(root_path: String, host: String, port: u16) -> std::io::Result<()> {
    println!("Serving {root_path} on {host}:{port}");

    HttpServer::new(move || {
        App::new().service(fs::Files::new("/static", root_path.clone()).show_files_listing())
    })
    .bind((host, port))?
    .run()
    .await
}

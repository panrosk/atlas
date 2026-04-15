use crate::app::App;

mod app;
mod commands;

#[tokio::main]
async fn main() {
    let _ = App::run().await;
}

use tui_components::demo::run_demo;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run_demo().await
}

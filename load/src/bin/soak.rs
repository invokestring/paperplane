use paperplane_load::soak;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [] => soak::run().await,
        [command] if command == "serve" => soak::serve().await,
        _ => Err("usage: paperplane-soak [serve]".into()),
    }
}

use buzzheavier_api::client::BuzzheavierClient;
use clap::Parser;

#[derive(Parser)]
struct Args {
    name: String,
    content: String,
    location_id: Option<String>,
    note: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let client = BuzzheavierClient::new_anonymous();
    let info = client
        .upload_anonymous(
            args.name,
            args.content,
            args.location_id.as_deref(),
            args.note.as_deref(),
        )
        .await
        .unwrap();

    dbg!(info);
}

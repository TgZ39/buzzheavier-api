use buzzheavier_api::client::BuzzheavierClient;
use clap::Parser;

#[derive(Parser)]
struct Args {
    name: String,
    parent_directory_id: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let client = BuzzheavierClient::new_authenticated("02N21H5K1UPJ1UZNT3T6");
    let info = client
        .create_directory(args.name, args.parent_directory_id.as_deref())
        .await
        .unwrap();

    dbg!(info);
}

use buzzheavier_api::{BuzzheavierClient, StorageLocation};
use uuid::Uuid;

pub const TEST_ACCOUNT_LOGIN: &str = "WQXE3R39FFWXYO28NRQH";
pub const TEST_ACCOUNT_ID: &str = "3dwcxfj2605r";
pub const TEST_ROOT_DIR_ID: &str = "ozm2yrz77n11";

fn random_name() -> String {
    Uuid::new_v4().to_string()
}

#[tokio::test]
async fn upload_authenticated() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

    let info = client
        .upload(random_name(), TEST_ROOT_DIR_ID, "Hello World!", None, None)
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
    assert_eq!(info.parent_id.as_deref(), Some(TEST_ROOT_DIR_ID));
}

#[tokio::test]
async fn upload_authenticated_location_id() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

    let info = client
        .upload(
            random_name(),
            TEST_ROOT_DIR_ID,
            "Hello World!",
            Some(StorageLocation::LOCATION_ID_EASTERN_US),
            None,
        )
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
    assert_eq!(info.location_id, StorageLocation::LOCATION_ID_EASTERN_US);
    assert_eq!(info.parent_id.as_deref(), Some(TEST_ROOT_DIR_ID));
}

#[tokio::test]
async fn upload_authenticated_note() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

    let info = client
        .upload(
            random_name(),
            TEST_ROOT_DIR_ID,
            "Hello World!",
            None,
            Some("Some Note"),
        )
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
    assert_eq!(info.note.as_deref(), Some("Some Note"));
    assert_eq!(info.parent_id.as_deref(), Some(TEST_ROOT_DIR_ID));
}

#[tokio::test]
async fn account_information() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

    let info = client.account_information().await.unwrap();

    assert_eq!(info.id, TEST_ACCOUNT_ID);
}

#[tokio::test]
async fn get_root_directory() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

    let info = client.get_root_directory().await.unwrap();

    assert_eq!(info.name, "root");
    assert_eq!(info.id, TEST_ROOT_DIR_ID);
}

#[tokio::test]
async fn create_directory() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

    let _info = client.create_directory(random_name(), None).await.unwrap();
}

// #[tokio::test]
// async fn get_directory() {
//     let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_LOGIN);

//     let info = client.get_directory(directory_id)

//     assert_eq!(info.name, "root");
//     assert_eq!(info.id, TEST_ROOT_DIR_ID);
// }

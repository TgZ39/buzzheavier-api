use buzzheavier_api::{BuzzheavierClient, StorageLocation};

pub const TEST_ACCOUNT_ID: &str = "WQXE3R39FFWXYO28NRQH";
pub const TEST_ROOT_DIR_ID: &str = "ozm2yrz77n11";

#[tokio::test]
async fn upload_authenticated() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_ID);

    let info = client
        .upload(
            "test_upload_authenticated.txt",
            TEST_ROOT_DIR_ID,
            "Hello World!",
            None,
            None,
        )
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
    assert_eq!(info.parent_id.as_deref(), Some(TEST_ROOT_DIR_ID));
}

#[tokio::test]
async fn upload_authenticated_location_id() {
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_ID);

    let info = client
        .upload(
            "test_upload_authenticated_location_id.txt",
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
    let client = BuzzheavierClient::new_authenticated(TEST_ACCOUNT_ID);

    let info = client
        .upload(
            "test_upload_authenticated_note.txt",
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

use buzzheavier_api::{BuzzheavierClient, StorageLocation};



#[tokio::test]
async fn upload_anonymous() {
    let client = BuzzheavierClient::new_anonymous();

    let info = client
        .upload_anonymous("test_upload_anonymous.txt", "Hello World!", None, None)
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
}

#[tokio::test]
async fn upload_anonymous_location_id() {
    let client = BuzzheavierClient::new_anonymous();

    let info = client
        .upload_anonymous(
            "test_upload_anonymous_location_id.txt",
            "Hello World!",
            Some(StorageLocation::LOCATION_ID_CENTRAL_EUROPE),
            None,
        )
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
    assert_eq!(
        info.location_id,
        StorageLocation::LOCATION_ID_CENTRAL_EUROPE
    );
}

#[tokio::test]
async fn upload_anonymous_note() {
    let client = BuzzheavierClient::new_anonymous();

    let info = client
        .upload_anonymous(
            "test_upload_anonymous_note.txt",
            "Hello World!",
            None,
            Some("Some Note"),
        )
        .await
        .expect("upload failed");

    assert_eq!(info.sha1, "2ef7bde608ce5404e97d5f042f95f89f1c232871");
    assert_eq!(info.note.as_deref(), Some("Some Note"));
}

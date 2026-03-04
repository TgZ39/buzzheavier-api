use std::{fmt::Display, path::Path};

use base64::{Engine, prelude::BASE64_URL_SAFE};
use reqwest::{Body, Client};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::OnceCell;

use crate::{AccountInformation, DirectoryInformation, FileInformation, error::Error};

pub struct Authenticated {
    account_id: String,
    root_directory_id: OnceCell<String>,
}
pub struct Anonymous;

pub struct BuzzheavierClient<S> {
    client: Client,
    state: S,
}

impl BuzzheavierClient<()> {
    pub fn new_authenticated(account_id: impl Into<String>) -> BuzzheavierClient<Authenticated> {
        BuzzheavierClient {
            client: Client::builder()
                .user_agent("Buzzheavier API Client")
                .build()
                .unwrap(),
            state: Authenticated {
                account_id: account_id.into(),
                root_directory_id: OnceCell::new(),
            },
        }
    }

    pub fn new_anonymous() -> BuzzheavierClient<Anonymous> {
        BuzzheavierClient {
            client: Client::builder()
                .user_agent("Buzzheavier API Client")
                .build()
                .unwrap(),
            state: Anonymous,
        }
    }
}

impl BuzzheavierClient<Anonymous> {
    pub fn authenticate(self, account_id: impl Into<String>) -> BuzzheavierClient<Authenticated> {
        BuzzheavierClient {
            client: self.client,
            state: Authenticated {
                account_id: account_id.into(),
                root_directory_id: OnceCell::new(),
            },
        }
    }
}

#[derive(Deserialize)]
struct Wrapper<D> {
    data: D,
}

impl<S> BuzzheavierClient<S> {
    pub async fn upload_anonymous(
        &self,
        name: impl AsRef<str>,
        content: impl Into<Body>,
        location_id: Option<&str>,
        note: Option<&str>,
    ) -> crate::error::Result<FileInformation> {
        let name = name.as_ref();

        if name.len() > 500 {
            return Err(Error::NameTooLong { length: name.len() });
        }

        let note_base64;
        let query_params = {
            let mut params = Vec::new();

            if let Some(location) = location_id {
                params.push(("locationId", location));
            }

            if let Some(note) = note {
                if note.len() > 500 {
                    return Err(Error::NoteTooLong { length: name.len() });
                }

                note_base64 = BASE64_URL_SAFE.encode(note);
                params.push(("note", &note_base64));
            }

            params
        };

        let url = format!("https://w.buzzheavier.com/{name}");
        let resp = self
            .client
            .put(url)
            .query(&query_params)
            .body(content)
            .send()
            .await?
            .error_for_status()?;

        let wrap_resp = resp.json::<Wrapper<FileInformation>>().await?;

        Ok(wrap_resp.data)
    }
}

impl BuzzheavierClient<Authenticated> {
    pub fn account_id(&self) -> &str {
        &self.state.account_id
    }

    pub async fn upload(
        &self,
        name: impl AsRef<str>,
        parent_id: impl AsRef<str>,
        content: impl Into<Body>,
        location_id: Option<&str>,
        note: Option<&str>,
    ) -> crate::error::Result<FileInformation> {
        let name = name.as_ref();

        if name.len() > 500 {
            return Err(Error::NameTooLong { length: name.len() });
        }

        let note_b64;
        let query_params = {
            let mut params = Vec::new();

            if let Some(location) = location_id {
                params.push(("locationId", location));
            }

            if let Some(note) = note {
                if note.len() > 500 {
                    return Err(Error::NoteTooLong { length: name.len() });
                }

                note_b64 = BASE64_URL_SAFE.encode(note);
                params.push(("note", &note_b64));
            }

            params
        };

        let url = format!("https://w.buzzheavier.com/{}/{name}", parent_id.as_ref());
        let resp = self
            .client
            .put(url)
            .bearer_auth(self.account_id())
            .query(&query_params)
            .body(content)
            .send()
            .await?
            .error_for_status()?;

        let wrap_resp = resp.json::<Wrapper<FileInformation>>().await?;

        Ok(wrap_resp.data)
    }

    pub async fn account_information(&self) -> crate::error::Result<AccountInformation> {
        let url = "https://buzzheavier.com/api/account";
        let resp = self
            .client
            .get(url)
            .bearer_auth(self.account_id())
            .send()
            .await?
            .error_for_status()?;

        let wrap_resp = resp.json::<Wrapper<AccountInformation>>().await?;

        Ok(wrap_resp.data)
    }

    pub async fn get_root_directory(&self) -> crate::error::Result<DirectoryInformation> {
        let url = "https://buzzheavier.com/api/fs";
        let resp = self
            .client
            .get(url)
            .bearer_auth(self.account_id())
            .send()
            .await?
            .error_for_status()?;

        let wrap_resp = resp.json::<Wrapper<DirectoryInformation>>().await?;

        Ok(wrap_resp.data)
    }

    pub async fn get_directory(
        &self,
        directory_id: impl AsRef<str>,
    ) -> crate::error::Result<DirectoryInformation> {
        let url = format!("https://buzzheavier.com/api/fs/{}", directory_id.as_ref());
        let resp = self
            .client
            .get(url)
            .bearer_auth(self.account_id())
            .send()
            .await?
            .error_for_status()?;

        let wrap_resp = resp.json::<Wrapper<DirectoryInformation>>().await?;

        Ok(wrap_resp.data)
    }

    pub async fn get_file(
        &self,
        file_id: impl AsRef<str>,
    ) -> crate::error::Result<FileInformation> {
        let url = format!("https://buzzheavier.com/api/fs/{}", file_id.as_ref());
        let resp = self
            .client
            .get(url)
            .bearer_auth(self.account_id())
            .send()
            .await?
            .error_for_status()?;

        let wrap_resp = resp.json::<Wrapper<FileInformation>>().await?;

        Ok(wrap_resp.data)
    }

    pub async fn create_directory(
        &self,
        name: impl AsRef<str>,
        parent_directory_id: Option<&str>,
    ) -> crate::error::Result<String> {
        async fn get_root_id(
            client: &BuzzheavierClient<Authenticated>,
        ) -> crate::error::Result<String> {
            let root_dir_info = client.get_root_directory().await?;
            Ok(root_dir_info.id)
        }

        let parent_id = match parent_directory_id {
            Some(id) => id,
            None => {
                // TODO: don't use tokios OnceCell for this
                self
                    .state
                    .root_directory_id
                    .get_or_try_init(async || get_root_id(self).await)
                    .await?
            }
        };

        let body = json!({ "name": name.as_ref() });

        let url = format!("https://buzzheavier.com/api/fs/{parent_id}");
        let resp = self
            .client
            .post(url)
            .bearer_auth(self.account_id())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;

        #[derive(Deserialize)]
        struct Response {
            id: String,
        }

        let wrap_resp = resp.json::<Wrapper<Response>>().await?;

        Ok(wrap_resp.data.id)
    }

    pub async fn rename_item(
        &self,
        id: impl AsRef<str>,
        new_name: impl AsRef<str>,
    ) -> crate::error::Result<()> {
        let body = json!({ "name": new_name.as_ref()});

        let url = format!("https://buzzheavier.com/api/fs/{}", id.as_ref());
        self.client
            .patch(url)
            .bearer_auth(self.account_id())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    pub async fn move_item(
        &self,
        current_id: impl AsRef<str>,
        new_parent_id: impl AsRef<str>,
    ) -> crate::error::Result<()> {
        let body = json!({ "parentId": new_parent_id.as_ref()});

        let url = format!("https://buzzheavier.com/api/fs/{}", current_id.as_ref());
        self.client
            .put(url)
            .bearer_auth(self.account_id())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    pub async fn delete_item(&self, id: impl AsRef<str>) -> crate::error::Result<()> {
        let url = format!("https://buzzheavier.com/api/fs/{}", id.as_ref());
        self.client
            .delete(url)
            .bearer_auth(self.account_id())
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    pub async fn add_file_note(
        &self,
        file_id: impl AsRef<str>,
        note: impl Display,
    ) -> crate::error::Result<()> {
        let body = json!({ "note": note.to_string() });

        let url = format!("https://buzzheavier.com/api/fs/{}", file_id.as_ref());
        self.client
            .put(url)
            .bearer_auth(self.account_id())
            .json(&body)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }
}

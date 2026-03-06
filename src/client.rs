use std::{fmt::Display, str::FromStr};

use base64::{Engine, prelude::BASE64_URL_SAFE};
use reqwest::{Body, Client, Method};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use tokio::sync::OnceCell;

use crate::{
    AccountInformation, DirectoryInformation, FileInformation,
    error::{BuzzError, BuzzResult},
};

pub struct Authenticated {
    login_id: String,
    root_directory_id: OnceCell<String>,
}
pub struct Anonymous;

pub struct BuzzheavierClient<S> {
    client: Client,
    state: S,
}

impl BuzzheavierClient<()> {
    pub fn new_authenticated(login_id: impl Into<String>) -> BuzzheavierClient<Authenticated> {
        BuzzheavierClient {
            client: Client::builder()
                .user_agent("Buzzheavier API Client")
                .build()
                .unwrap(),
            state: Authenticated {
                login_id: login_id.into(),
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
    pub fn authenticate(self, login_id: impl Into<String>) -> BuzzheavierClient<Authenticated> {
        BuzzheavierClient {
            client: self.client,
            state: Authenticated {
                login_id: login_id.into(),
                root_directory_id: OnceCell::new(),
            },
        }
    }
}

// #[derive(Deserialize)]
// struct Wrapper<D> {
//     data: D,
// }

#[derive(Deserialize)]
#[serde(untagged)]
enum ResultWrapper<T> {
    Ok { code: u16, data: T },
    Error { code: u16, error: String },
}

impl<T> From<ResultWrapper<T>> for BuzzResult<T> {
    fn from(value: ResultWrapper<T>) -> Self {
        match value {
            ResultWrapper::Ok { code: _code, data } => Ok(data),
            ResultWrapper::Error { code: _code, error } => {
                Err(BuzzError::from_str(&error).unwrap())
            }
        }
    }
}

impl<S> BuzzheavierClient<S> {
    pub async fn upload_anonymous(
        &self,
        name: impl AsRef<str>,
        content: impl Into<Body>,
        location_id: Option<&str>,
        note: Option<&str>,
    ) -> BuzzResult<FileInformation> {
        let name = name.as_ref();

        if name.len() > 500 {
            return Err(BuzzError::NameTooLong { length: name.len() });
        }

        let note_base64;
        let query_params = {
            let mut params = Vec::new();

            if let Some(location) = location_id {
                params.push(("locationId", location));
            }

            if let Some(note) = note {
                if note.len() > 500 {
                    return Err(BuzzError::NoteTooLong { length: name.len() });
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

        let resp = resp.json::<ResultWrapper<FileInformation>>().await?;
        resp.into()
    }
}

impl BuzzheavierClient<Authenticated> {
    async fn execute<T: DeserializeOwned>(
        &self,
        url: &str,
        method: Method,
        body: Option<impl Into<Body>>,
        body_json: Option<&impl Serialize>,
        query_params: Option<&impl Serialize>,
    ) -> BuzzResult<T> {
        let mut req = self
            .client
            .request(method, url)
            .bearer_auth(self.login_id());

        if let Some(body) = body {
            req = req.body(body);
        }
        if let Some(json) = body_json {
            req = req.json(json);
        }

        if let Some(query_params) = query_params {
            req = req.query(query_params);
        }

        let resp = req.send().await?.error_for_status()?;
        let resp = resp.json::<ResultWrapper<T>>().await?;
        resp.into()
    }

    pub fn login_id(&self) -> &str {
        &self.state.login_id
    }

    pub async fn upload(
        &self,
        name: impl AsRef<str>,
        parent_id: impl AsRef<str>,
        content: impl Into<Body>,
        location_id: Option<&str>,
        note: Option<&str>,
    ) -> BuzzResult<FileInformation> {
        let name = name.as_ref();

        if name.len() > 500 {
            return Err(BuzzError::NameTooLong { length: name.len() });
        }

        let note_b64;
        let query_params = {
            let mut params = Vec::new();

            if let Some(location) = location_id {
                params.push(("locationId", location));
            }

            if let Some(note) = note {
                if note.len() > 500 {
                    return Err(BuzzError::NoteTooLong { length: name.len() });
                }

                note_b64 = BASE64_URL_SAFE.encode(note);
                params.push(("note", &note_b64));
            }

            params
        };

        let body = content.into();
        let url = format!("https://w.buzzheavier.com/{}/{name}", parent_id.as_ref());
        self.execute(
            &url,
            Method::PUT,
            Some(body),
            None::<&()>,
            Some(&query_params),
        )
        .await
    }

    pub async fn account_information(&self) -> BuzzResult<AccountInformation> {
        let url = "https://buzzheavier.com/api/account";
        self.execute(
            url,
            Method::GET,
            None::<String>,
            None::<&()>,
            None::<&String>,
        )
        .await
    }

    pub async fn get_root_directory(&self) -> BuzzResult<DirectoryInformation> {
        let url = "https://buzzheavier.com/api/fs";
        self.execute(
            url,
            Method::GET,
            None::<String>,
            None::<&()>,
            None::<&String>,
        )
        .await
    }

    pub async fn get_directory(
        &self,
        directory_id: impl AsRef<str>,
    ) -> BuzzResult<DirectoryInformation> {
        let url = format!("https://buzzheavier.com/api/fs/{}", directory_id.as_ref());
        self.execute(
            &url,
            Method::GET,
            None::<String>,
            None::<&()>,
            None::<&String>,
        )
        .await
    }

    pub async fn get_file(&self, file_id: impl AsRef<str>) -> BuzzResult<FileInformation> {
        let url = format!("https://buzzheavier.com/api/fs/{}", file_id.as_ref());
        self.execute(
            &url,
            Method::GET,
            None::<String>,
            None::<&()>,
            None::<&String>,
        )
        .await
    }

    pub async fn create_directory(
        &self,
        name: impl AsRef<str>,
        parent_directory_id: Option<&str>,
    ) -> BuzzResult<String> {
        async fn get_root_id(client: &BuzzheavierClient<Authenticated>) -> BuzzResult<String> {
            let root_dir_info = client.get_root_directory().await?;
            Ok(root_dir_info.id)
        }

        let parent_id = match parent_directory_id {
            Some(id) => id,
            None => {
                // TODO: don't use tokios OnceCell for this
                self.state
                    .root_directory_id
                    .get_or_try_init(async || get_root_id(self).await)
                    .await?
            }
        };

        #[derive(Deserialize)]
        struct Response {
            id: String,
        }

        let body = json!({ "name": name.as_ref() });

        let url = format!("https://buzzheavier.com/api/fs/{parent_id}");
        let resp = self
            .execute::<Response>(
                &url,
                Method::POST,
                None::<String>,
                Some(&body),
                None::<&String>,
            )
            .await;
        resp.map(|res| res.id)
    }

    pub async fn rename_item(
        &self,
        id: impl AsRef<str>,
        new_name: impl AsRef<str>,
    ) -> BuzzResult<()> {
        let body = json!({ "name": new_name.as_ref()});

        let url = format!("https://buzzheavier.com/api/fs/{}", id.as_ref());
        self.execute(
            &url,
            Method::PATCH,
            None::<String>,
            Some(&body),
            None::<&String>,
        )
        .await
    }

    pub async fn move_item(
        &self,
        current_id: impl AsRef<str>,
        new_parent_id: impl AsRef<str>,
    ) -> BuzzResult<()> {
        let body = json!({ "parentId": new_parent_id.as_ref()});

        let url = format!("https://buzzheavier.com/api/fs/{}", current_id.as_ref());
        self.execute(
            &url,
            Method::PUT,
            None::<String>,
            Some(&body),
            None::<&String>,
        )
        .await
    }

    pub async fn delete_item(&self, id: impl AsRef<str>) -> BuzzResult<()> {
        let url = format!("https://buzzheavier.com/api/fs/{}", id.as_ref());
        self.execute(
            &url,
            Method::DELETE,
            None::<String>,
            None::<&()>,
            None::<&String>,
        )
        .await
    }

    pub async fn add_file_note(
        &self,
        file_id: impl AsRef<str>,
        note: impl Display,
    ) -> BuzzResult<()> {
        let body = json!({ "note": note.to_string() });

        let url = format!("https://buzzheavier.com/api/fs/{}", file_id.as_ref());
        self.execute(
            &url,
            Method::PUT,
            None::<String>,
            Some(&body),
            None::<&String>,
        )
        .await
    }
}

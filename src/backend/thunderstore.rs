use std::{collections::HashMap, sync::mpsc, thread};

use reqwest::*;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ThunderstoreMarkdownResponse {
    html: String
}

pub async fn html_from_thunderstore_markdown(md: &String) -> Option<String> {
    let client = Client::new();
    let mut params = HashMap::new();
    params.insert("markdown", md);
    let res = client.post("url")
        .json(&params)
        .send()
        .await;
    match res {
        Err(_) => None,
        Ok(html) => {
            let json = html.json::<ThunderstoreMarkdownResponse>().await;
            if let Ok(body) = json {
                Some(body.html)
            } else {
                None
            }
        }
    }
}
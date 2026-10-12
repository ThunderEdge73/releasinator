use std::{collections::HashMap, path::Path};

use directories::BaseDirs;
use serde::{Deserialize, Serialize};

fn get_config_dir() -> Box<Path> {
    let cfg = BaseDirs::new().expect("could not locate home directory");
    cfg.config_dir().join("Releasinator").into()
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    thunderstore_token: String,
    github_token: String,
    mod_config: HashMap<String, ModPublishConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ThunderstorePublishConfig {
    namespace: String,
    categories: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ModPublishConfig {
    thunderstore_cfg: ThunderstorePublishConfig,
    custom_path: Option<String>,
    tag_format: String,
}

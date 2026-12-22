use std::{
    collections::HashMap,
    fs,
    io::{
        Error,
        ErrorKind::{AlreadyExists, Other},
        Result as IOResult,
    },
    path::PathBuf,
};

use directories::BaseDirs;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use crate::backend::{metadata::{SteamoddedMetadata, ThunderstoreMetadata}, thunderstore::{UploadError, upload_zip_to_thunderstore}};

const CONFIG_FILE_NAME: &'static str = "releasinator_config.json";

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub users: Vec<User>,
    pub mods: HashMap<String, Vec<Mod>>,
    pub curr_user: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            users: vec![],
            mods: HashMap::default(),
            curr_user: None,
        }
    }
}

impl AppConfig {
    /// Saves the current config to a file.
    pub fn save_config(&self) -> IOResult<()> {
        let data = serde_json::to_string_pretty(self);
        match data {
            Ok(valid) => fs::write(get_app_config_dir(), valid),
            Err(_) => Err(Error::new(Other, "Could not serialize user config")),
        }
    }
    /// Removes a stored user at a given index.
    /// Returns true if a user was removed.
    pub fn remove_user(&mut self, index: usize) -> bool {
        if self.users.get(index).is_some() {
            self.users.remove(index);
            true
        } else {
            false
        }
    }
    /// Adds a new user.
    /// Returns true if a unique user was added.
    pub fn add_user(&mut self, user: User) -> bool {
        let users = &mut self.users;
        for existing_user in users.clone() {
            if existing_user.name == user.name {
                return false;
            }
        }
        users.push(user);
        self.curr_user = Some(users.last().unwrap().name.clone());
        true
    }
    /// Removes a mod from this program's config data. Does not delete any files.
    /// Returns true if a mod was successfully removed.
    pub fn unregister_mod(&mut self, target_mod: &Mod) -> bool {
        match &mut self.curr_user {
            None => false,
            Some(user) => {
                let mods = self.mods.get_mut(user).unwrap();
                let mut index: i32 = -1;
                for (i, existing_mod) in mods.clone().iter().enumerate() {
                    if existing_mod.path == target_mod.path {
                        index = i.try_into().unwrap();
                        break;
                    }
                }
                if index != -1 {
                    mods.remove(index.try_into().unwrap());
                }
                index != -1
            }
        }
    }
    /// Registers a mod under the current user.
    /// Returns true if there is a user to register a mod for.
    pub fn register_mod(&mut self, new_mod: Mod) -> bool {
        match &mut self.curr_user {
            None => false,
            Some(user) => {
                let mods = self.mods.get_mut(user).unwrap();
                mods.push(new_mod);
                true
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct User {
    pub github_token: String,
    pub thunderstore_tokens: HashMap<String, String>,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct ModPublishConfig {
    pub author_name: String,
    pub categories: Vec<String>,
    pub has_nsfw_content: bool,
}

impl Default for ModPublishConfig {
    fn default() -> Self {
        ModPublishConfig {
            author_name: "".to_string(),
            categories: vec![],
            has_nsfw_content: false,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Mod {
    pub path: PathBuf,
    pub thunderstore_metadata: ThunderstoreMetadata,
    pub steamodded_metadata: SteamoddedMetadata,
    pub publish_config: ModPublishConfig,
    pub repo_name: String,
    pub git_owner: String,
}

impl Mod {
    pub async fn publish(&self, token: &SecretString) -> Result<(), UploadError> {
        upload_zip_to_thunderstore(&self.path, token, &self.publish_config).await
    }
}

pub fn get_app_config_dir() -> PathBuf {
    let base = BaseDirs::new().unwrap();
    base.data_local_dir().join("releasinator")
}

pub fn get_packages_dir() -> PathBuf {
    get_app_config_dir().join("packages")
}

pub fn init_app_config_dir() -> IOResult<()> {
    let res = fs::create_dir(get_app_config_dir());
    if res.is_ok() || res.is_err_and(|e| e.kind() == AlreadyExists) {
        let res2 = fs::create_dir(get_packages_dir());
        match res2 {
            Ok(_) => return Ok(()),
            Err(e) if e.kind() == AlreadyExists => return Ok(()),
            Err(_) => {
                return Err(Error::new(
                    Other,
                    "Could not create directory for release packages",
                ))
            }
        }
    };
    Err(Error::new(Other, "Could not create config directory"))
}

pub fn get_app_config() -> IOResult<AppConfig> {
    let cfg_str = fs::read_to_string(get_app_config_dir().join(CONFIG_FILE_NAME))?;
    let cfg_struct_res = serde_json::from_str::<AppConfig>(&cfg_str);
    match cfg_struct_res {
        Ok(cfg) => Ok(cfg),
        Err(_) => Err(Error::new(Other, "Invalid config file"))
    }
}

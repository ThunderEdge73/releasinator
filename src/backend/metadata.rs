use std::result::Result::*;

use serde::{Deserialize, Serialize};
use serde_json::from_str;

/// The metadata for a Balatro mod as required by Steamodded.
/// This struct includes only the fields required in order
/// for Steamodded to identify a particular JSON file as
/// a Steamodded JSON metadata file.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, Clone)]
pub struct SteamoddedMetadata {
    id: String,
    pub name: String,
    pub author: Vec<String>,
    description: String,
    prefix: String,
    main_file: String,
    priority: i32,
    pub version: String,
}

/// The metadata for a Balatro mod as required by Thunderstore.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, Clone)]
pub struct ThunderstoreMetadata {
    name: String,
    description: String,
    pub version_number: String,
    dependencies: Vec<String>,
    website_url: String,
}

/// A Balatro mod's version.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct ModVersion {
    major: i32,
    minor: i32,
    patch: i32,
}

/// An error that could happen while parsing a Balatro mod's version string.
#[derive(Debug, PartialEq, Eq)]
pub enum ModVersionError {
    NegativeVersion,
    InvalidVersion,
    TooManyVersionFields,
    TooFewVersionFields,
}

impl ModVersion {
    /// Attempts to initialize a ModVersion based on the version number that
    /// was read from a mod's metadata files. If the version does not conform
    /// to Thunderstore's standards (X.Y.Z where X, Y and Z are all integers
    /// greater than or equal to 0), then the initialization fails.
    pub fn new(version_number: &String) -> Result<ModVersion, ModVersionError> {
        let mut major = 0;
        let mut minor = 0;
        let mut patch = 0;
        let mut patch_ver_found = false;
        let chunks = version_number.split(".");
        for (index, chunk) in chunks.enumerate() {
            let parsed = i32::from_str_radix(chunk, 10);
            match (index, parsed) {
                (_, Ok(num)) if num < 0 => return Err(ModVersionError::NegativeVersion),
                (0, Ok(num)) => major = num,
                (1, Ok(num)) => minor = num,
                (2, Ok(num)) => {
                    patch = num;
                    patch_ver_found = true;
                },
                (3.., Ok(_)) => return Err(ModVersionError::TooManyVersionFields),
                (_, Err(_)) => return Err(ModVersionError::InvalidVersion),
            };
        };
        if !patch_ver_found {
            return Err(ModVersionError::TooFewVersionFields)
        }
        Ok(ModVersion {
            major: major,
            minor: minor,
            patch: patch,
        })
    }
    /// Sets this version to a new version given by a user.
    /// Returns false if the given version string is invalid.
    pub fn set_version(&mut self, version_number: &String) -> bool {
        let new_version = ModVersion::new(version_number);
        match new_version {
            Err(_) => false,
            Ok(ver) => {
                self.major = ver.major;
                self.minor = ver.minor;
                self.patch = ver.patch;
                true
            }
        }
    }
    pub fn increment_major_ver(&mut self) {
        self.major += 1;
    }
    pub fn increment_minor_ver(&mut self) {
        self.minor += 1;
    }
    pub fn increment_patch_ver(&mut self) {
        self.patch += 1;
    }
    /// Returns a string representation of this version.
    pub fn to_string(&self) -> String {
        let ModVersion { major: maj, minor: min, patch: pat } = self;
        format!("{maj}.{min}.{pat}")
    }
}

#[test]
fn test_mod_version_init() {
    assert_eq!(ModVersion::new(&"v0.1.2".into()), Err(ModVersionError::InvalidVersion));
    assert_eq!(ModVersion::new(&"0.1.2a".into()), Err(ModVersionError::InvalidVersion));
    assert_eq!(ModVersion::new(&"0.1.2.3".into()), Err(ModVersionError::TooManyVersionFields));
    assert_eq!(ModVersion::new(&"0.1".into()), Err(ModVersionError::TooFewVersionFields));
    assert_eq!(ModVersion::new(&"0.-1.2".into()), Err(ModVersionError::NegativeVersion));
    assert_eq!(ModVersion::new(&"0.1.-2".into()), Err(ModVersionError::NegativeVersion));
    assert!(ModVersion::new(&"0.1.2".into()).is_ok());
}

#[test]
fn test_smods_deserialization() {
    let metadata: SteamoddedMetadata = from_str(include_str!("../../test_data/smods.json")).unwrap();
    assert_eq!(metadata.id, "example_mod");
    assert_eq!(metadata.author.len(), 1);
    assert_eq!(metadata.prefix, "em");
}

#[test]
fn test_thunderstore_deserialization() {
    let metadata: ThunderstoreMetadata = from_str(include_str!("../../test_data/manifest.json")).unwrap();
    assert_eq!(metadata.name, "Example Mod");
    assert_eq!(metadata.dependencies.len(), 1);
    assert_eq!(metadata.version_number, "0.0.1");
}
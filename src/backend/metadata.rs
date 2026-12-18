use std::result::Result::*;

/// The metadata for a Balatro mod as required by Steamodded.
#[derive(Debug, PartialEq, Eq)]
pub struct SteamoddedMetadata {
    id: String,
    name: String,
    author: Vec<String>,
    description: String,
    prefix: String,
    main_file: String,
    priority: i32,
}

/// The metadata for a Balatro mod as required by Thunderstore.
#[derive(Debug, PartialEq, Eq)]
pub struct ThunderstoreMetadata {
    name: String,
    description: String,
    version_number: String,
    dependencies: Vec<String>,
    website_url: String,
}

/// A Balatro mod's version.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    fn new(version_number: &String) -> Result<ModVersion, ModVersionError> {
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
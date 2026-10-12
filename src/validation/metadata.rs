use std::{error::Error, fmt::Display, fs::read_to_string, path::Path};

use serde::{Deserialize, Serialize};
use serde_json::from_str;
use walkdir::WalkDir;

/**
 * This trait should only be implemented by structs that
 * represent a metadata json file.
 */
pub trait Metadata {
    fn get_version(&self) -> &String;
    fn set_version(&mut self, version: &SemanticVersion);
    fn get_metadata_type(&self) -> MetadataType;
}

/**
 * Contents of a Steamodded metadata file.
 */
#[derive(Deserialize, Serialize, Debug)]
pub struct SteamoddedMetadata {
    id: String,
    name: String,
    author: Vec<String>,
    description: String,
    prefix: String,
    main_file: String,
    version: String,
    priority: Option<i32>,
    badge_colour: Option<String>,
    badge_text_colour: Option<String>,
    badge_text_no_shadow: Option<bool>,
    badge_shader: Option<String>,
    display_name: Option<String>,
    no_marquee: Option<bool>,
    icon_path: Option<String>,
    icon_width: Option<u32>,
    icon_fps: Option<u32>,
    dependencies: Option<Vec<String>>,
    conflicts: Option<Vec<String>>,
    provides: Option<Vec<String>>,
    dump_loc: Option<bool>,
}

impl Metadata for SteamoddedMetadata {
    fn get_version(&self) -> &String {
        &self.version
    }
    fn set_version(&mut self, version: &SemanticVersion) {
        self.version = version.to_string();
    }
    fn get_metadata_type(&self) -> MetadataType {
        MetadataType::Steamodded
    }
}

/**
 * Contents of a Thunderstore metadata file.
 */
#[derive(Deserialize, Serialize, Debug)]
pub struct ThunderstoreMetadata {
    name: String,
    description: String,
    version_number: String,
    dependencies: Vec<String>,
    website_url: String,
}

impl Metadata for ThunderstoreMetadata {
    fn get_version(&self) -> &String {
        &self.version_number
    }
    fn set_version(&mut self, version: &SemanticVersion) {
        self.version_number = version.to_string();
    }
    fn get_metadata_type(&self) -> MetadataType {
        MetadataType::Thunderstore
    }
}

/**
 * A representation of a mod's version that conforms to semantic versioning.
 */
#[derive(Debug, Clone, Copy)]
pub struct SemanticVersion {
    major: u32,
    minor: u32,
    patch: u32,
}

impl SemanticVersion {
    pub fn to_string(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
    pub fn increment_major(&mut self) {
        self.major += 1;
        self.minor = 0;
        self.patch = 0;
    }
    pub fn increment_minor(&mut self) {
        self.minor += 1;
        self.patch = 0;
    }
    pub fn increment_patch(&mut self) {
        self.patch += 1;
    }
}

pub fn to_sem_ver(version: &String) -> Option<SemanticVersion> {
    let mut version_parts = vec![];
    for (i, part) in version.split(".").enumerate() {
        let parse_attempt = part.parse::<u32>();
        if i <= 2
            && let Ok(parsed) = parse_attempt
        {
            version_parts.push(parsed);
        } else {
            return None;
        }
    }
    return Some(SemanticVersion {
        major: *version_parts.get(1).unwrap(),
        minor: *version_parts.get(2).unwrap(),
        patch: *version_parts.get(3).unwrap(),
    });
}

/**
 * Metadata whose version conforms to semantic versioning.
 */
#[derive(Debug)]
pub struct VerifiedMetadata<T>
where
    T: Metadata,
{
    metadata: T,
    sem_ver: SemanticVersion,
    location: Box<Path>,
}

impl<T> Metadata for VerifiedMetadata<T>
where
    T: Metadata,
{
    fn get_version(&self) -> &String {
        self.metadata.get_version()
    }
    fn set_version(&mut self, version: &SemanticVersion) {
        self.sem_ver = *version;
        self.metadata.set_version(version);
    }
    fn get_metadata_type(&self) -> MetadataType {
        self.metadata.get_metadata_type()
    }
}

impl<T> VerifiedMetadata<T>
where
    T: Metadata,
{
    fn get_sem_ver(&self) -> &SemanticVersion {
        &self.sem_ver
    }
}

// Structs and enums for better handling of invalid metadata files

pub enum ValidationResult<T>
where
    T: Metadata,
{
    Ok(VerifiedMetadata<T>),
    Err(MetadataValidationError),
}

#[derive(Debug)]
pub enum MetadataErrorType {
    IllegalVersion,
    NoValidFile,
    MultipleValidFiles,
}

#[derive(Debug)]
pub enum MetadataType {
    Steamodded,
    Thunderstore,
}

#[derive(Debug)]
pub struct MetadataValidationError {
    err_type: MetadataErrorType,
    metadata_type: MetadataType,
}

impl MetadataValidationError {
    fn get_message(&self) -> String {
        let metadata_type_text = match &self.metadata_type {
            MetadataType::Steamodded => "Steamodded",
            MetadataType::Thunderstore => "Thunderstore",
        };
        match &self.err_type {
            MetadataErrorType::IllegalVersion => format!(
                "{} metadata file does not conform to Thunderstore versioning conventions",
                metadata_type_text
            ),
            MetadataErrorType::NoValidFile => {
                format!("no valid {} metadata file was found", metadata_type_text)
            }
            MetadataErrorType::MultipleValidFiles => format!(
                "multiple valid {} metadata files were found",
                metadata_type_text
            ),
        }
    }
    fn new(metadata_type: MetadataType, err_type: MetadataErrorType) -> MetadataValidationError {
        MetadataValidationError {
            err_type,
            metadata_type,
        }
    }
}

impl Display for MetadataValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_message())
    }
}

impl Error for MetadataValidationError {}

/**
 * If the given metadata has a version string that matches the Thunderstore versioning
 * schema, then it is wrapped into a VerifiedMetadata struct and returned inside a Some.
 * Otherwise, None is returned.
 *
 * It is expected that `path` points to the metadata file that `metadata` represents.
 */
fn verify_metadata<T>(metadata: T, path: Box<Path>) -> Option<VerifiedMetadata<T>>
where
    T: Metadata,
{
    if let Some(sem_ver) = to_sem_ver(metadata.get_version()) {
        Some(VerifiedMetadata {
            metadata,
            sem_ver,
            location: path,
        })
    } else {
        None
    }
}

/**
 * Given a mod's directory, returns a list of paths to all json files in the directory.
 *
 * Note that this does not recursively search for json files in subfolders of the given
 * directory because Thunderstore only looks in the root of the mod directory for metadata.
 */
pub fn find_metadata_candidates(mod_dir: Box<Path>) -> Vec<Box<Path>> {
    let mut candidates: Vec<Box<Path>> = vec![];
    for file in WalkDir::new(mod_dir)
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_entry(|e| e.path().extension().unwrap_or_default() == "json")
    {
        if let Ok(valid_file) = file {
            candidates.push(valid_file.path().into());
        }
    }
    return candidates;
}

pub fn get_steamodded_metadata(
    candidates: &Vec<Box<Path>>,
) -> ValidationResult<SteamoddedMetadata> {
    let mut valid_found = 0;
    let mut verified_found = false;
    let mut final_metadata: Option<VerifiedMetadata<SteamoddedMetadata>> = None;
    for candidate in candidates {
        if let Ok(json_data) = read_to_string(candidate) {
            let metadata: Option<SteamoddedMetadata> = from_str(&json_data).ok();
            if let Some(valid_metadata) = metadata {
                valid_found += 1;
                if let Some(verified_metadata) = verify_metadata(valid_metadata, candidate.clone())
                {
                    final_metadata = Some(verified_metadata);
                    verified_found = true;
                }
            }
        }
    }
    if valid_found == 0 {
        ValidationResult::Err(MetadataValidationError::new(
            MetadataType::Steamodded,
            MetadataErrorType::NoValidFile,
        ))
    } else if valid_found > 1 {
        ValidationResult::Err(MetadataValidationError::new(
            MetadataType::Steamodded,
            MetadataErrorType::MultipleValidFiles,
        ))
    } else if !verified_found {
        ValidationResult::Err(MetadataValidationError::new(
            MetadataType::Steamodded,
            MetadataErrorType::IllegalVersion,
        ))
    } else {
        ValidationResult::Ok(final_metadata.expect("verified metadata should exist"))
    }
}

pub fn get_thunderstore_metadata(
    candidates: &Vec<Box<Path>>,
) -> ValidationResult<ThunderstoreMetadata> {
    let mut valid_found = 0;
    let mut verified_found = false;
    let mut final_metadata: Option<VerifiedMetadata<ThunderstoreMetadata>> = None;
    for candidate in candidates {
        if let Ok(json_data) = read_to_string(candidate)
            && candidate.ends_with("manifest.json")
        {
            let metadata: Option<ThunderstoreMetadata> = from_str(&json_data).ok();
            if let Some(valid_metadata) = metadata {
                valid_found += 1;
                if let Some(verified_metadata) = verify_metadata(valid_metadata, candidate.clone())
                {
                    final_metadata = Some(verified_metadata);
                    verified_found = true;
                }
            }
        }
    }
    if valid_found == 0 {
        ValidationResult::Err(MetadataValidationError::new(
            MetadataType::Thunderstore,
            MetadataErrorType::NoValidFile,
        ))
    } else if !verified_found {
        ValidationResult::Err(MetadataValidationError::new(
            MetadataType::Thunderstore,
            MetadataErrorType::IllegalVersion,
        ))
    } else {
        ValidationResult::Ok(final_metadata.expect("verified metadata should exist"))
    }
}

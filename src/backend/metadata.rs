pub struct SteamoddedMetadata {
    id: String,
    name: String,
    author: Vec<String>,
    description: String,
    prefix: String,
    main_file: String,
    priority: i32,
    
}

pub struct ThunderstoreMetadata {
    name: String,
    description: String,
    version_number: String,
    dependencies: Vec<String>,
    website_url: String,
}
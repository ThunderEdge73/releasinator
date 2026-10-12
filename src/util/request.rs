use std::collections::HashMap;

use serde::Deserialize;
use ureq::get;

const BALATRO_CATEGORIES_URL: &'static str =
    "https://thunderstore.io/api/experimental/community/balatro/category/";

#[derive(Debug, Deserialize)]
struct BalatroCommunityCategories {
    #[allow(dead_code)]
    pagination: HashMap<String, Option<String>>,
    results: Vec<HashMap<String, String>>,
}

impl BalatroCommunityCategories {
    fn get_categories(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for category in &self.results {
            map.insert(
                category.get("slug").expect("failed to get slug from category data").clone(),
                category.get("name").expect("failed to get name from category data").clone(),
            );
        }
        map
    }
}

pub fn get_balatro_mod_categories() -> Option<HashMap<String, String>> {
    if let Ok(mut response) =
        get(BALATRO_CATEGORIES_URL).call()
    {
        Some(
            response
                .body_mut()
                .read_json::<BalatroCommunityCategories>()
                .expect("failed to convert to BalatroCommunityCategories struct")
                .get_categories(),
        )
    } else {
        None
    }
}

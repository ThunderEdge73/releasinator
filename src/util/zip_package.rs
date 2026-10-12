use std::{path::Path};

use directories::BaseDirs;

fn get_temp_package_dir() -> Box<Path> {
    let tmp = BaseDirs::new().expect("could not locate home directory");
    tmp.cache_dir().join("Releasinator").into()
}


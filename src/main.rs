use serde::Deserialize;
use std::{fs};

// sneaky commit for my green github
#[derive(Deserialize, Debug)]
#[serde(rename = "controller_mappings")]
struct ControllerMapping {
    version: String,
    #[serde(rename = "group")]
    groups: Vec<Group>
}

#[derive(Deserialize, Debug)]
#[serde(rename = "group")]
struct Group {
    id: u8,
    mode: String
}

fn main() {
    let vdf_text = fs::read_to_string("/home/serhiy/.config/steamless_input/2952182193_controller_config.vdf").unwrap();  
    let test_mapping: ControllerMapping = keyvalues_serde::from_str(&vdf_text).unwrap();
    println!("version: {}", test_mapping.version);
    for group in test_mapping.groups {
        println!("group id: {} group mode: {}", group.id, group.mode);
    }
}

use serde::Deserialize;
use std::{fs, collections::HashMap};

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
    mode: String,
    inputs: HashMap<String, Input>
}

#[derive(Deserialize, Debug)]
struct Input {
    activators: HashMap<String, Activator>,
}

#[derive(Deserialize, Debug)]
struct Activator {
    bindings: Bindings,
}

#[derive(Deserialize, Debug)]
struct Bindings {
    #[serde(rename = "binding", default)]
    binding: Vec<String>,
}

fn main() {
    let vdf_text = fs::read_to_string("/home/serhiy/.config/steamless_input/2952182193_controller_config.vdf").unwrap();  
    let test_mapping: ControllerMapping = keyvalues_serde::from_str(&vdf_text).unwrap();
    println!("version: {}", test_mapping.version);
    for group in test_mapping.groups {
        for (input_name, input) in &group.inputs {
            if let Some(full_press) = input.activators.get("Full_Press") {
                for raw_binding in &full_press.bindings.binding {
                    println!("{input_name}: {raw_binding}");
                }
            }
        }
    }
}

use rfd::FileDialog;
use std::{
    fs,
    env,
    path::PathBuf,
    io::{self, Write}
};

pub fn pseudo_tui() {
    let config_dir = PathBuf::from(env::var_os("HOME").unwrap()).join(".config/steamless_input");
    list_files(&config_dir);

    if prompt_yes_no("Do you wish to put custom vdf file?") && let Some(path) = FileDialog::new().pick_file() && is_vdf(&path) {
        cp_file_to_dir(&config_dir, &path);  
        println!("Your file path: {}", path.to_str().unwrap_or("")); 
    }
    println!("config dir: {}", config_dir.to_str().unwrap());
}

fn prompt_yes_no(prompt: &str) -> bool {
    print!("{} (y/n): ", prompt);
    io::stdout().flush().unwrap();   // important: print! doesn't auto-flush

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    // trim whitespace/newline, lowercase for case-insensitive match
    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

fn cp_file_to_dir(dir_path: &PathBuf, file_path: &PathBuf) {
    fs::create_dir_all(dir_path).unwrap();
    let dest_path = dir_path.join(file_path.file_name().unwrap());
    fs::copy(file_path, dest_path).unwrap();
}

fn is_vdf(path: &PathBuf) -> bool {
    let str_ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
    str_ext.eq_ignore_ascii_case("vdf")
}

fn list_files(dir: &PathBuf) {
    if let Ok(entries) = fs::read_dir(dir) {  // &PathBuf coerces to &Path
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                println!("{}", path.display());
            }
        }
    } else {
        println!("No files found.")
    }
}


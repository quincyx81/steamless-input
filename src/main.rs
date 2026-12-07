use std::process::Command;

fn main() {
    run_antimicrox_command();
    std::thread::sleep(std::time::Duration::from_secs(5));
    kill_antimicrox_command();
}

fn run_antimicrox_command() {
    let mut command = Command::new("antimicrox");

    if let Ok(child) = command.args(["--hidden"]).spawn() {
        std::fs::write("playground/antimicrox.pid", child.id().to_string()).unwrap();
        println!("Process started with pid: {}", child.id())
    } else {
        println!("Process did not start")
    }
}

fn kill_antimicrox_command() {
    let mut command = Command::new("kill");
    let pid = std::fs::read_to_string("playground/antimicrox.pid").unwrap();
    command.args([pid]).spawn().unwrap();
}

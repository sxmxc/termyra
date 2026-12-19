#[path = "../build_info.rs"]
mod build_info;
fn main() {
    build_info::identify();
    println!("cargo:rerun-if-changed=../../migrations");
}

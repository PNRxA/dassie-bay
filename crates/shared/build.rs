fn main() {
    // `include_dir!` does not track files itself.
    println!("cargo:rerun-if-changed=../../content");
}

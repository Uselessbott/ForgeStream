fn main() {
    let manifest_dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let ui_path = manifest_dir.join("../../ui/app.slint");
    println!("cargo:rerun-if-changed={}", ui_path.display());
    slint_build::compile(&ui_path).unwrap();
}

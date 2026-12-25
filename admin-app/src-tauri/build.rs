fn main() {
    println!("cargo:rerun-if-env-changed=DFIVE_BUILD_SHA");
    tauri_build::build()
}

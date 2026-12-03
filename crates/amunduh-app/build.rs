//! Embeds the app icon into the Windows executable; a no-op on other targets.

fn main() -> Result<(), embed_resource::CompilationResult> {
    println!("cargo:rerun-if-changed=amunduh.rc");
    println!("cargo:rerun-if-changed=assets/amunduh.ico");
    // Required, not optional: a Windows build without its icon should fail, not ship silently.
    embed_resource::compile("amunduh.rc", embed_resource::NONE).manifest_required()
}

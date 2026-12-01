extern crate embed_resource;

fn main() {
    let mode = if cfg!(feature = "musteri") {
        "musteri"
    } else {
        "destek"
    };
    println!("cargo:rustc-env=ARMADAREMOTE_PACKER_MODE={mode}");
    println!("cargo:rerun-if-changed=data.bin");
    embed_resource::compile("icon.rc");
}

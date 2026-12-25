fn main() {
    println!("cargo:rerun-if-changed=src/connect/wire.proto");
    protobuf_codegen::Codegen::new()
        .pure()
        .include("src/connect")
        .input("src/connect/wire.proto")
        .cargo_out_dir("connect")
        .run_from_script();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir");
    let icon = std::path::Path::new(&manifest)
        .join("../../assets/rustify.ico")
        .canonicalize()
        .expect("assets/rustify.ico");
    println!("cargo:rerun-if-changed={}", icon.display());

    let mut res = winresource::WindowsResource::new();
    res.set_language(0x0409);
    res.set_icon(icon.to_str().expect("icon path"));
    res.set("ProductName", "RustGlass");
    res.set("FileDescription", "RustGlass");
    res.set("OriginalFilename", "RustGlass.exe");
    res.set("InternalName", "RustGlass");
    res.set("CompanyName", "RustGlass");
    res.set("LegalCopyright", "Copyright (c) 2026 RustGlass / Rustify contributors");
    res.set("Comments", "RustGlass - lightweight Liquid Glass music client");
    res.compile().expect("compile Windows resources");
}

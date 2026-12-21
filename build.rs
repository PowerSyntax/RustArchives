fn main() {
    println!("cargo:rerun-if-changed=assets/icon.png");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR no definido");
        let ico_path = std::path::Path::new(&out_dir).join("icon.ico");

        let img = image::open("assets/icon.png")
            .expect("No se pudo abrir assets/icon.png")
            .resize(256, 256, image::imageops::FilterType::Lanczos3);

        img.save(&ico_path)
            .expect("No se pudo generar icon.ico temporal");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().expect("Ruta inválida"));
        res.compile()
            .expect("Error al compilar recursos de Windows");
    }
}

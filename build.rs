fn main() {
    slint_build::compile("ui/app.slint")
        .expect("Nie udało się skompilować interfejsu Slint");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        resource
            .set("FileDescription", "BrickPingwin - sterowanie modelami LEGO i Mould King")
            .set("ProductName", "BrickPingwin")
            .set("CompanyName", "PingwinBlok")
            .set("InternalName", "brickpingwin")
            .set("OriginalFilename", "BrickPingwin.exe")
            .set("LegalCopyright", "Copyright (c) PingwinBlok");
        resource
            .compile()
            .expect("Nie udało się dodać metadanych do pliku EXE Windows");
    }
}

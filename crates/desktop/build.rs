fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=kalk.ico");
        println!("cargo:rerun-if-changed=Cargo.toml");
        winresource::WindowsResource::new()
            .set_icon("kalk.ico")
            .set("ProductName", "Kalk")
            .set("FileDescription", "Kalk")
            .compile()
            .expect("embed Kalk Windows icon");
    }
}

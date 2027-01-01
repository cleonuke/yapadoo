fn main() {
    slint_build::compile("ui/app.slint").expect("the files in ui are right");
    #[cfg(windows)]
    {
        let mut resources = winresource::WindowsResource::new();
        resources.set_icon("icons/icon.ico");
        resources.set("ProductName", "Yapadoo");
        resources.set("FileDescription", "Yapadoo");
        resources.compile().expect("the icon fits into the app");
    }
}

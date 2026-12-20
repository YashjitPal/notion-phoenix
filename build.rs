fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/phoenix.ico");
        println!("cargo:rerun-if-changed=assets/phoenix.rc");
        embed_resource::compile(
            "assets/phoenix.rc",
            embed_resource::ParamsIncludeDirs(["assets"]),
        )
        .manifest_required()
        .expect("compile Windows app icon and version information");
    }
}

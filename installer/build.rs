fn main() {
    // Bez tego Windows zgaduje po nazwie, że to instalator, i żąda administratora.
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:level='asInvoker' uiAccess='false'");
}

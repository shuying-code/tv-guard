fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }

    let cc = std::env::var("CC").unwrap_or_else(|_| "clang".to_string());
    let Ok(output) = std::process::Command::new(cc)
        .arg("--print-search-dirs")
        .output()
    else {
        return;
    };
    if !output.status.success() {
        return;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    if let Some(base) = stdout
        .lines()
        .find_map(|line| line.strip_prefix("libraries: ="))
    {
        println!("cargo:rustc-link-search={base}/lib/darwin");
        println!("cargo:rustc-link-lib=clang_rt.osx");
    }
}

use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=mac/host.m");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        "x86_64" => "x86_64",
        other => panic!("Unsupported Mac architecture {other}"),
    };
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("host.o");
    let status = Command::new("xcrun")
        .args([
            "--sdk",
            "macosx",
            "clang",
            "-arch",
            arch,
            "-mmacosx-version-min=14.0",
            "-fobjc-arc",
            "-fblocks",
            "-O2",
            "-c",
            "mac/host.m",
            "-o",
        ])
        .arg(&output)
        .status()
        .expect("Xcode command line tools are required");
    assert!(status.success(), "Mac host compilation failed");
    println!("cargo:rustc-link-arg={}", output.display());
    for framework in ["AppKit", "WebKit", "Foundation", "Carbon", "CoreFoundation"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
    println!("cargo:rustc-link-lib=objc");
}

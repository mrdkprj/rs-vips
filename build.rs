// (c) Copyright 2019-2025 OLX
// (c) Copyright 2025 mrdkprj
fn main() {
    #[cfg(all(target_os = "windows", target_env = "msvc"))]
    if vcpkg_find_vips().is_err() {
        println!("cargo:rustc-link-lib=dylib=libvips");
    }

    #[cfg(not(all(target_os = "windows", target_env = "msvc")))]
    if pkg_config::probe_library("vips").is_err() {
        println!("cargo:rustc-link-lib=vips");
        println!("cargo:rustc-link-lib=glib-2.0");
        println!("cargo:rustc-link-lib=gobject-2.0");
    }
}

#[cfg(all(target_os = "windows", target_env = "msvc"))]
fn vcpkg_find_vips() -> Result<vcpkg::Library, vcpkg::Error> {
    let mut config = vcpkg::Config::new();
    if let Ok(triplet) = std::env::var("VCPKGRS_TRIPLET") {
        config.target_triplet(triplet);
    } else {
        let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("x86_64") => Some("x64"),
            Ok("x86") => Some("x86"),
            Ok("aarch64") => Some("arm64"),
            Ok("arm") => Some("arm"),
            Ok("wasm32") => Some("wasm32"),
            _ => None,
        };
        if let Some(arch) = arch {
            let crt_static = std::env::var("CARGO_CFG_TARGET_FEATURE")
                .unwrap_or_default()
                .split(',')
                .any(|feature| feature == "crt-static");

            let suffix = if crt_static { "static" } else { "static-md" };
            config.target_triplet(format!(
                "{arch}-windows-{suffix}"
            ));
        }
    }

    config
        .find_package("libvips")
        .or_else(|_| {
            std::env::set_var(
                "VCPKGRS_DYNAMIC",
                "1",
            );
            vcpkg::find_package("libvips")
        })
}

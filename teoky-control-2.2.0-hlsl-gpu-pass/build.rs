fn main() {
    println!("cargo:rerun-if-changed=native/d3d11_bridge.cpp");
    println!("cargo:rerun-if-changed=shaders/d3d11_liquid_glass.hlsl");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        cc::Build::new()
            .cpp(true)
            .file("native/d3d11_bridge.cpp")
            .flag_if_supported("/std:c++17")
            .compile("teoky_d3d11_bridge");
        println!("cargo:rustc-link-lib=d3d11");
        println!("cargo:rustc-link-lib=d3dcompiler");
        println!("cargo:rustc-link-lib=dxgi");
    }
}

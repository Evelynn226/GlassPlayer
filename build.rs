use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=native");
    winresource::WindowsResource::new()
        .set_icon("assets/app.ico")
        // RIFE checks model paths with a narrow stream before its wide Win32 load.
        .set_manifest_file("native/player.manifest")
        .set("FileDescription", "GlassPlayer")
        .set("ProductName", "GlassPlayer")
        .set("ProductVersion", env!("CARGO_PKG_VERSION"))
        .set("FileVersion", env!("CARGO_PKG_VERSION"))
        .compile()
        .unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let ptx = fs::read_to_string("native/convert.ptx").unwrap();
    fs::write(
        out.join("kernel.inc"),
        format!("static const char ptx[]=R\"GPU({ptx})GPU\";"),
    )
    .unwrap();
    let cl = cc::Build::new().cpp(true).get_compiler();
    let bridge = out
        .ancestors()
        .find(|p| p.ends_with("build"))
        .unwrap()
        .parent()
        .unwrap()
        .join("GlassVFG.dll");
    let status = cl
        .to_command()
        .args([
            "/nologo",
            "/std:c++17",
            "/EHsc",
            "/LD",
            "/utf-8",
            "/O2",
            "/MT",
            "/W3",
        ])
        .arg(format!("/I{}", out.display()))
        .arg(format!("/Fo{}", out.join("vfg.obj").display()))
        .arg("native/vfg.cpp")
        .arg("/link")
        .arg(format!("/OUT:{}", bridge.display()))
        .arg(format!("/IMPLIB:{}", out.join("GlassVFG.lib").display()))
        .status()
        .unwrap();
    assert!(status.success(), "native VFG bridge build failed");
}

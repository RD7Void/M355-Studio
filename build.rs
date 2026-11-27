/* Rust | build.rs | Cargo/MSVC | Windows */
fn main() {
    use std::{fs, path::PathBuf, process::Command};
    println!("cargo:rerun-if-changed=m355.ico");
    let Ok(sdk) = fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin") else {
        return;
    };
    let Some(rc) = sdk
        .flatten()
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|path| path.is_file())
        .max()
    else {
        return;
    };
    let directory = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let script = directory.join("m355.rc");
    let resource = directory.join("m355.res");
    fs::write(&script, "1 ICON \"m355.ico\"\n").unwrap();
    assert!(
        Command::new(rc)
            .args(["/nologo", "/fo"])
            .arg(&resource)
            .arg(&script)
            .status()
            .unwrap()
            .success()
    );
    println!(
        "cargo:rustc-link-arg-bin=m355-studio={}",
        resource.display()
    );
}

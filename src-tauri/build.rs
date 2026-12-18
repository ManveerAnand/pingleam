use std::{fs, path::Path};

fn main() {
    // Only embed runtime assets. ui/ also contains large QA screenshots and a dev mock.
    let ui = Path::new("../ui");
    let output = Path::new("gen/ui");
    println!("cargo:rerun-if-changed=../ui");
    if output.exists() {
        fs::remove_dir_all(output).expect("clear staged UI");
    }
    for subdir in ["", "picker"] {
        let destination = output.join(subdir);
        fs::create_dir_all(&destination).expect("create staged UI directory");
        for file in fs::read_dir(ui.join(subdir)).expect("read UI files") {
            let file = file.expect("read UI entry");
            if cfg!(feature = "store")
                && matches!(file.file_name().to_str(), Some("update.js" | "update.css"))
            {
                continue;
            }
            if file.file_type().unwrap().is_file() && file.file_name() != "dev-mock.js" {
                fs::copy(file.path(), destination.join(file.file_name())).expect("stage UI file");
            }
        }
    }
    tauri_build::build()
}

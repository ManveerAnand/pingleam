//! Release gate. Use the actual updater and pinned public key, without networking or installing.
use serde_json::{Value, json};
use std::{fs, path::Path};
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

#[test]
#[ignore = "requires a signed release build in target/release/bundle/nsis"]
fn verify_and_write_manifest() {
    let version = env!("CARGO_PKG_VERSION");
    let dir = Path::new("target/release/bundle/nsis");
    let name = format!("PinGleam_{version}_x64-setup.exe");
    let signature = fs::read_to_string(dir.join(format!("{name}.sig"))).unwrap();
    let mut installer = fs::read(dir.join(&name)).unwrap();
    let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let repo =
        std::env::var("GITHUB_REPOSITORY").unwrap_or_else(|_| "ManveerAnand/pingleam".into());
    let base = format!("https://github.com/{repo}/releases");
    assert!(
        config["plugins"]["updater"]["endpoints"][0]
            .as_str()
            .unwrap()
            .eq_ignore_ascii_case(&format!("{base}/latest/download/latest.json"))
    );
    let manifest = json!({
        "version": version,
        "platforms": { "windows-x86_64": {
            "signature": signature.trim(),
            "url": format!("{base}/download/v{version}/{name}")
        }}
    });

    let mut context = mock_context(noop_assets());
    context.config_mut().plugins = serde_json::from_value(config["plugins"].clone()).unwrap();
    context.package_info_mut().version = "0.0.0".parse().unwrap();
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap();
    let update = app
        .updater()
        .unwrap()
        .restore_update(manifest.clone())
        .unwrap()
        .unwrap();
    update
        .verify(&installer)
        .expect("installer or signed version does not match");
    installer[0] ^= 1;
    assert!(
        update.verify(&installer).is_err(),
        "tampered installer accepted"
    );
    fs::write(
        dir.join("latest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

use std::ffi::OsString;
use std::path::PathBuf;

use super::{ConfigError, FileConfig, default_path, load};

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| OsString::from(v))
    }
}

#[test]
fn the_path_is_under_xdg_config_home_then_home() {
    assert_eq!(
        default_path(env(&[("XDG_CONFIG_HOME", "/x"), ("HOME", "/h")])),
        Some(PathBuf::from("/x/waysip/config.toml"))
    );
    assert_eq!(
        default_path(env(&[("XDG_CONFIG_HOME", ""), ("HOME", "/h")])),
        Some(PathBuf::from("/h/.config/waysip/config.toml"))
    );
    assert_eq!(default_path(env(&[])), None);
}

#[test]
fn a_missing_file_is_the_defaults() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        load(&dir.path().join("config.toml")),
        Ok(FileConfig::default())
    );
}

#[test]
fn the_font_keys_are_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "font = \"Sans\"\nfont_size = 18\n").unwrap();
    assert_eq!(
        load(&path),
        Ok(FileConfig {
            font: Some("Sans".into()),
            font_size: Some(18),
        })
    );
}

#[test]
fn an_unknown_key_is_an_error_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "fnot = \"Sans\"\n").unwrap();
    let Err(ConfigError::Parse { reason, .. }) = load(&path) else {
        panic!("an unknown key loaded");
    };
    assert!(reason.contains("fnot"), "{reason}");
}

/// `examples/config.toml` loads, and resolves to the defaults, so it can't drift.
#[test]
fn the_example_config_is_the_defaults() {
    use clap::Parser;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/config.toml");
    let config = load(&path).expect("examples/config.toml loads");
    assert!(
        config.font.is_some() && config.font_size.is_some(),
        "every key shown"
    );
    let cli = crate::cli::Cli::try_parse_from(["waysip"]).unwrap();
    assert_eq!(
        crate::settings::resolve(&cli, &config),
        crate::settings::resolve(&cli, &FileConfig::default())
    );
}

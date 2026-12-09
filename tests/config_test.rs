use std::{fs, process::Command};

use rstest::rstest;
use uuid::Uuid;

#[rstest]
#[case(None, "bore.toml")]
#[case(Some("settings/client.toml"), "settings/client.toml")]
fn creates_client_config_without_overwriting_it(
    #[case] config_arg: Option<&str>,
    #[case] config_path: &str,
) {
    let directory = std::env::temp_dir().join(format!("bore-config-{}", Uuid::new_v4()));
    fs::create_dir(&directory).unwrap();
    let config_path = directory.join(config_path);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bore"));
    command
        .current_dir(&directory)
        .args(["203.0.113.10", "test"]);
    if let Some(path) = config_arg {
        command.args(["--config", path]);
    }
    let initial = command.output().unwrap();
    let generated = fs::read(&config_path).unwrap();

    let invalid_config = b"invalid TOML\n";
    fs::write(&config_path, invalid_config).unwrap();
    let existing = command.output().unwrap();
    let preserved = fs::read(&config_path).unwrap();
    fs::remove_dir_all(directory).unwrap();

    assert!(initial.status.success());
    assert!(String::from_utf8_lossy(&initial.stdout).contains("with example tunnels"));
    assert_eq!(generated.as_slice(), include_bytes!("../bore.example.toml"));
    assert!(!existing.status.success());
    assert!(String::from_utf8_lossy(&existing.stderr).contains("could not parse"));
    assert_eq!(preserved.as_slice(), invalid_config);
}

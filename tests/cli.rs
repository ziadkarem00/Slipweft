use std::{fs, process::Command};
#[test]
fn cli_contract() {
    let tmp = std::env::temp_dir().join(format!("slipweft-test-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let call = |flags: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_slipweft"))
            .current_dir(&tmp)
            .args([
                concat!(env!("CARGO_MANIFEST_DIR"), "/examples/triage.flow"),
                concat!(env!("CARGO_MANIFEST_DIR"), "/examples/inbox"),
            ])
            .args(flags)
            .output()
            .unwrap()
    };
    let denied = call(&[]);
    assert!(!denied.status.success());
    assert!(!String::from_utf8_lossy(&denied.stderr).contains("@"));
    assert!(call(&["--provider", "bayes", "--dry-run"]).status.success());
    assert!(!tmp.join("runs").exists());
    for mode in ["mock", "bayes"] {
        let output = call(&["--provider", mode]);
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(!stdout.contains("@"));
        let dir = tmp.join(stdout.trim().split_once("output=").unwrap().1);
        for name in ["records.csv", "records.md", "records.json", "run.json"] {
            let text = fs::read_to_string(dir.join(name)).unwrap();
            assert!(!text.contains("example.invalid"));
            if name == "records.json" {
                let data: serde_json::Value = serde_json::from_str(&text).unwrap();
                assert_eq!(data.as_array().unwrap().len(), 8);
                assert_eq!(
                    data[0]["queue"],
                    if mode == "mock" { "mock" } else { "billing" }
                );
            }
        }
    }
    assert_eq!(fs::read_dir(tmp.join("runs")).unwrap().count(), 2);
    fs::remove_dir_all(tmp).unwrap();
}

#![forbid(unsafe_code)]
//! Exercise the same literal run blocks as the workflow with synthetic GitHub responses.
use std::{fs, path::Path, process::Command};

const APPROVED: &str =
    r#"[{"state":"approved","user":{"id":8},"environments":[{"name":"release-candidate"}]}]"#;
const HEAD: &str = r#"{"protected":true,"commit":{"sha":"abc"}}"#;

fn step(name: &str) -> String {
    let (_, body) = include_str!("workflows/release.yml")
        .split_once(&format!("      - name: {name}\n"))
        .expect("missing release step");
    let (_, script) = body.split_once("        run: |\n").unwrap();
    let block = script
        .lines()
        .map_while(|line| line.strip_prefix("          "))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(block.starts_with("set -euo pipefail"));
    block
}

fn run(dir: &Path, name: &str, overrides: &[(&str, &str)]) -> bool {
    let stub = r#"
    gh() {
      case "$*" in
        "api repos/test/repo/branches/main") echo "$HEAD_JSON" ;;
        "api repos/test/repo/actions/runs/33/approvals") echo "$REVIEWS" ;;
        "api --paginate "*) echo "$TAGS" ;;
        "release create candidate-abc --draft --prerelease "*) touch staged ;;
        *) exit 99 ;;
      esac
    }
    "#;
    let out = Command::new("/bin/bash")
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("RUNNER_TEMP", dir.parent().unwrap())
        .envs([
            ("GITHUB_REF", "refs/heads/main"),
            ("GITHUB_REF_PROTECTED", "true"),
            ("GITHUB_RUN_ATTEMPT", "1"),
            ("GITHUB_REPOSITORY", "test/repo"),
            ("GH_REPO", "test/repo"),
            ("GITHUB_SHA", "abc"),
            ("GITHUB_ACTOR_ID", "7"),
            ("GITHUB_RUN_ID", "33"),
            ("GITHUB_SERVER_URL", "https://example.invalid"),
            ("HEAD_JSON", HEAD),
            ("REVIEWS", APPROVED),
            ("TAGS", ""),
        ])
        .envs(overrides.iter().copied())
        .arg("-c")
        .arg(format!("{stub}\n{}", step(name)))
        .output()
        .unwrap();
    assert_ne!(out.status.code(), Some(99), "unexpected gh arguments");
    out.status.success()
}
fn fixture(name: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("zip-{name}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let dir = root.join("evidence");
    fs::create_dir(&dir).unwrap();
    dir
}
#[test]
fn fresh_approval_and_live_tip() {
    let dir = fixture("review");
    let branch = "Require the protected source branch";
    let stage = "Verify independent environment approval";
    let draft = "Stage a draft only and refuse duplicate candidates";
    for gate in [branch, stage] {
        assert!(run(&dir, gate, &[]));
        for bad in [
            ("GITHUB_RUN_ATTEMPT", "2"),
            ("GITHUB_REF", "refs/heads/other"),
            ("GITHUB_REF_PROTECTED", "false"),
        ] {
            assert!(!run(&dir, gate, &[bad]), "{gate} accepted {bad:?}");
        }
    }
    for reviews in [
        "[]".to_string(),
        APPROVED.replace("approved", "rejected"),
        APPROVED.replace("release-candidate", "other"),
        APPROVED.replace('8', "7"),
        APPROVED.replace('8', "null"),
        format!(
            "[{},{}]",
            &APPROVED[1..APPROVED.len() - 1],
            &APPROVED[1..APPROVED.len() - 1]
        ),
    ] {
        assert!(!run(&dir, stage, &[("REVIEWS", &reviews)]));
    }
    for gate in [stage, draft] {
        for head in [HEAD.replace("abc", "def"), HEAD.replace("true", "false")] {
            assert!(!run(&dir, gate, &[("HEAD_JSON", &head)]));
        }
    }
    assert!(!run(&dir, draft, &[("TAGS", "candidate-abc")]));
    assert!(!dir.join("staged").exists());
    assert!(run(&dir, draft, &[]));
    assert!(dir.join("staged").exists());
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}
#[test]
fn exact_evidence_set() {
    let dir = fixture("files");
    let gate = "Verify candidate identity and files";
    let files = [
        "Cargo.lock",
        "compiler.txt",
        "disk.lock",
        "revision.txt",
        "sbom.cdx.json",
        "zipporah-source.tar.gz",
    ];
    for f in files {
        fs::write(dir.join(f), "abc\n").unwrap()
    }
    let write_manifest = || {
        let hashes = Command::new("sha256sum")
            .current_dir(&dir)
            .args(files)
            .output()
            .unwrap();
        assert!(hashes.status.success());
        fs::write(dir.join("SHA256SUMS"), hashes.stdout).unwrap();
    };
    write_manifest();
    let output = Command::new("sha256sum")
        .current_dir(&dir)
        .arg("SHA256SUMS")
        .output()
        .unwrap();
    assert!(output.status.success());
    let digest = String::from_utf8(output.stdout).unwrap();
    let expected = ("MANIFEST_SHA256", &digest[..64]);
    assert!(run(&dir, gate, &[expected]));
    assert!(!run(&dir, gate, &[]));
    assert!(!run(&dir, gate, &[("MANIFEST_SHA256", "malformed")]));
    assert!(!run(&dir, gate, &[expected, ("GITHUB_SHA", "def")]));
    fs::write(dir.join("extra"), "").unwrap();
    assert!(!run(&dir, gate, &[expected]));
    fs::remove_file(dir.join("extra")).unwrap();
    fs::write(dir.join("Cargo.lock"), "tampered").unwrap();
    assert!(!run(&dir, gate, &[expected]));
    write_manifest();
    assert!(!run(&dir, gate, &[expected]));
    fs::remove_file(dir.join("Cargo.lock")).unwrap();
    assert!(!run(&dir, gate, &[expected]));
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

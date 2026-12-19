//! Run in a fresh process so the working directory is set before constructors run.
use lino_arguments::{make_config_from, Parser};
use std::{env, fs, process::Command};
use tempfile::tempdir;

#[derive(Parser)]
struct Args {
    #[arg(long, env = "LINO_TEST_INHERITED")]
    inherited: String,
}

fn check_environment() {
    assert_eq!(env::var("LINO_TEST_INHERITED").unwrap(), "parent");
    let enabled = cfg!(feature = "auto-init");
    assert_eq!(
        env::var("LINO_TEST_SHARED").as_deref().ok(),
        enabled.then_some("lenv")
    );
    assert_eq!(
        env::var("LINO_TEST_ENV_ONLY").as_deref().ok(),
        enabled.then_some("dotenv")
    );
}

#[test]
fn startup_environment() {
    let dir = tempdir().unwrap();
    let mut child = Command::new(env::current_exe().unwrap());
    child
        .current_dir(dir.path())
        .args(["--exact", "startup_environment"]);

    match env::var("LINO_TEST_ROLE").as_deref() {
        Ok("wrapper") => {
            check_environment();
            let config = make_config_from(["probe"], |builder| {
                builder.option("unrelated", "Unrelated option", "default")
            });
            assert_eq!(config.get("unrelated"), "default");
            assert_eq!(Args::parse_from(["probe"]).inherited, "parent");
            check_environment();
            // The child runs in an empty directory and can only inherit values.
            assert!(child
                .env("LINO_TEST_ROLE", "child")
                .status()
                .unwrap()
                .success());
            lino_arguments::init_with(Some(".lenv"), None);
            assert_eq!(env::var("LINO_TEST_SHARED").unwrap(), "lenv");
        }
        Ok("child") => check_environment(),
        _ => {
            fs::write(
                dir.path().join(".lenv"),
                "LINO_TEST_INHERITED: lenv\nLINO_TEST_SHARED: lenv\n",
            )
            .unwrap();
            fs::write(
                dir.path().join(".env"),
                "LINO_TEST_INHERITED=dotenv\nLINO_TEST_SHARED=dotenv\nLINO_TEST_ENV_ONLY=dotenv\n",
            )
            .unwrap();
            assert!(child
                .env("LINO_TEST_ROLE", "wrapper")
                .env("LINO_TEST_INHERITED", "parent")
                .env_remove("LINO_TEST_SHARED")
                .env_remove("LINO_TEST_ENV_ONLY")
                .status()
                .unwrap()
                .success());
        }
    }
}

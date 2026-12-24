//! This file contains the test for the data directory set by a game launcher.
//!
//! It changes the environment of the process, so it has its own file and must stay the only test in
//! here.

#[test]
fn launcher_data_dir_should_be_used_for_home_and_log() {
    use stracciatella::config::{EngineOptions, find_stracciatella_home};
    use stracciatella::fs;
    use stracciatella::logger::Logger;

    const ENV: &str = "RECOMPLAUNCHER_DATA";
    let set_env = |value: &std::path::Path| unsafe { std::env::set_var(ENV, value) };

    unsafe { std::env::remove_var(ENV) };
    let default_home = find_stracciatella_home().unwrap();
    let default_log = Logger::get_log_file_path("ja2.log");
    assert_eq!(default_log, std::env::temp_dir().join("ja2.log"));

    // An empty variable is the same as none
    set_env("".as_ref());
    assert_eq!(find_stracciatella_home().unwrap(), default_home);
    assert_eq!(Logger::get_log_file_path("ja2.log"), default_log);

    let temp_dir = tempfile::TempDir::new().unwrap();
    let game_dir = temp_dir.path().join("game");
    let data_dir = temp_dir.path().join("data dir");
    fs::create_dir(&game_dir).unwrap();
    set_env(&data_dir);

    let home = find_stracciatella_home().unwrap();
    assert_eq!(home, data_dir);

    Logger::init("ja2.log");
    assert!(data_dir.join("logs/ja2.log").is_file());

    let args = [
        "ja2".to_owned(),
        format!("--gamedir={}", game_dir.to_str().unwrap()),
    ];
    let engine_options = EngineOptions::from_home_and_args(&home, &args).unwrap();
    assert_eq!(engine_options.stracciatella_home, data_dir);
    assert_eq!(engine_options.save_game_dir, data_dir.join("SavedGames"));
    assert!(data_dir.join("ja2.json").is_file());
    assert!(data_dir.join("SavedGames").is_dir());

    // Nothing is written to the directory of the original game
    assert_eq!(game_dir.read_dir().unwrap().count(), 0);
}

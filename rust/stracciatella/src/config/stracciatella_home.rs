use crate::fs::resolve_existing_components;
use std::path::PathBuf;

#[cfg(not(windows))]
const STRACCIATELLA_HOME_DIR_NAME: &str = ".ja2";
#[cfg(windows)]
const STRACCIATELLA_HOME_DIR_NAME: &str = "JA2";

/// Environment variable with the data directory a game launcher wants everything to be written to
const LAUNCHER_DATA_DIR_ENV: &str = "RECOMPLAUNCHER_DATA";

/// Returns the data directory set by a game launcher, if there is one
///
/// It is used instead of the usual directories, so that the launcher can move, back up and remove
/// everything that belongs to the game.
pub fn find_launcher_data_dir() -> Option<PathBuf> {
    std::env::var_os(LAUNCHER_DATA_DIR_ENV)
        .filter(|dir| !dir.is_empty())
        .map(|dir| resolve_existing_components(&PathBuf::from(dir), None, true))
}

#[cfg(not(windows))]
/// Find ja2 stracciatella configuration directory inside the user's home directory or the android app dir
///
/// The data directory of a game launcher takes precedence.
pub fn find_stracciatella_home() -> Result<PathBuf, String> {
    if let Some(dir) = find_launcher_data_dir() {
        return Ok(dir);
    }

    #[cfg(not(target_os = "android"))]
    let base = dirs::home_dir();
    #[cfg(target_os = "android")]
    let base = match crate::android::get_android_app_dir() {
        Ok(v) => Some(v),
        Err(e) => {
            log::error!("JNI Error: {}", e);
            None
        }
    };

    match base {
        Some(mut path) => {
            path.push(STRACCIATELLA_HOME_DIR_NAME);
            Ok(resolve_existing_components(&path, None, true))
        }
        None => Err(String::from("Could not find home directory")),
    }
}

#[cfg(windows)]
/// Find ja2 stracciatella configuration directory
/// First try the new one inside the appdata directory. If that does not exist and the old one does, return the old one. Otherwise return the new one.
///
/// The data directory of a game launcher takes precedence.
pub fn find_stracciatella_home() -> Result<PathBuf, String> {
    use std::borrow::Cow;

    if let Some(dir) = find_launcher_data_dir() {
        return Ok(dir);
    }

    let get_dir_info = |p: PathBuf| {
        let p = resolve_existing_components(&p.join(STRACCIATELLA_HOME_DIR_NAME), None, true);
        let exists = p.exists();
        (p, exists)
    };
    let old = dirs::document_dir().map(get_dir_info);
    let new = dirs::config_dir().map(get_dir_info);

    if let Some((new, true)) = new {
        // New one already exists, use this one
        return Ok(new);
    }
    if let Some((old, true)) = old {
        // Old one exists, warn and use this one
        log::warn!(
            "The old configuration directory `{}` is deprecated. Please move your data to the new one: `{}`.",
            old.to_string_lossy(),
            new.as_ref()
                .map(|(p, _)| p.to_string_lossy())
                .unwrap_or_else(|| Cow::Borrowed("<failed to find new directory>")),
        );
        return Ok(old);
    }
    if let Some((new, _)) = new {
        // None of them exists, use new one
        return Ok(new);
    }
    Err(String::from("Could not find home directory"))
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(all(not(windows), not(target_os = "android")))]
    fn find_stracciatella_home_should_find_the_correct_stracciatella_home_path_on_unixlike() {
        use std::path::Path;

        use crate::config::find_stracciatella_home;

        let stracciatella_home = find_stracciatella_home().unwrap();
        let expected = format!("{}/.ja2", std::env::var("HOME").unwrap());

        assert_eq!(stracciatella_home, Path::new(&expected));
    }

    #[test]
    #[cfg(windows)]
    fn find_stracciatella_home_should_find_the_correct_stracciatella_home_path_on_windows() {
        use crate::config::find_stracciatella_home;
        use regex::Regex;

        let stracciatella_home = find_stracciatella_home().unwrap();

        let result = stracciatella_home.to_str().unwrap();
        let regex = Regex::new(r"^[A-Z]:\\(.*)+\\JA2").unwrap();
        assert!(
            regex.is_match(result),
            "{} is not a valid home dir for windows",
            result
        );
    }
}

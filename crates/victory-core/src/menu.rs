//! The settings of the in-game menu (`VICTORY_MENU=1`, F1): the ones the
//! README lists for `run.conf`. The menu edits a file of `NAME=value` lines
//! (`VICTORY_MENU_FILE`, `local/menu.conf` under `run.sh`) that `run.sh`
//! sources after `run.conf`; every setting takes effect at the next start.

use std::path::Path;

/// One setting: a `run.conf` variable and the values the menu cycles through
/// (besides "not set").
pub struct Setting {
    pub name: &'static str,
    pub choices: &'static [&'static str],
}

const SIZES: &[&str] = &[
    "1280x720",
    "1664x936",
    "1920x1080",
    "2560x1440",
    "3840x2160",
];
const FLAG: &[&str] = &["0", "1"];

/// The `run.conf` table of the README.
pub const SETTINGS: &[Setting] = &[
    Setting {
        name: "CONSOLE",
        choices: &["series-x", "series-s"],
    },
    Setting {
        name: "VICTORY_OUTPUT",
        choices: SIZES,
    },
    Setting {
        name: "VICTORY_FULLSCREEN",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_FULLSCREEN_RES",
        choices: SIZES,
    },
    Setting {
        name: "VICTORY_BVH_BUILDER",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_BVH_HARDWARE",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_PAGES",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_PAGE_PASS_MS",
        choices: &["200", "400", "800"],
    },
    Setting {
        name: "VICTORY_PAGE_MOVE_MB",
        choices: &["16", "32", "64", "128"],
    },
    Setting {
        name: "VICTORY_PAGE_ADAPTIVE",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_POOL_MOVE",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_CARD_PULL",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_PAGES_SEEN",
        choices: FLAG,
    },
    Setting {
        name: "KEEP_FREE",
        choices: &["2048", "4096", "8192", "12288"],
    },
    Setting {
        name: "VICTORY_FSR_4K",
        choices: &["quality", "balanced", "performance"],
    },
    Setting {
        name: "VICTORY_FIDELITYFX_FRAMEGEN",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_UI_PLANE",
        choices: &["3840x2160"],
    },
    Setting {
        name: "VICTORY_FSR_HOST",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_PRESENT_TIMING",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_SKIP_BINK",
        choices: &["1", "all"],
    },
    Setting {
        name: "VICTORY_WARM",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_PLACED_COPIED",
        choices: FLAG,
    },
    Setting {
        name: "VICTORY_KEEP_GPU_WRITTEN",
        choices: FLAG,
    },
    Setting {
        name: "MUTE",
        choices: FLAG,
    },
];

/// Whether the menu is enabled (`VICTORY_MENU=1`; off by default).
pub fn enabled() -> bool {
    std::env::var("VICTORY_MENU").is_ok_and(|v| v.trim() == "1")
}

/// The menu's state: a value (or none) for each of [`SETTINGS`], and the
/// selected row.
pub struct Menu {
    values: Vec<Option<String>>,
    pub selected: usize,
}

impl Menu {
    /// The values in `conf` (`NAME=value` lines), else those the process was
    /// started with.
    pub fn new(conf: &str, env: impl Fn(&str) -> Option<String>) -> Menu {
        let parsed = parse(conf);
        let values = SETTINGS
            .iter()
            .map(|s| {
                parsed
                    .iter()
                    .find(|(n, _)| n == s.name)
                    .map(|(_, v)| v.clone())
                    .or_else(|| env(s.name).filter(|v| !v.is_empty()))
            })
            .collect();
        Menu {
            values,
            selected: 0,
        }
    }

    pub fn load(path: &Path) -> Menu {
        let conf = std::fs::read_to_string(path).unwrap_or_default();
        Menu::new(&conf, |n| std::env::var(n).ok())
    }

    pub fn up(&mut self) {
        self.selected = (self.selected + SETTINGS.len() - 1) % SETTINGS.len();
    }

    pub fn down(&mut self) {
        self.selected = (self.selected + 1) % SETTINGS.len();
    }

    /// The selected setting to its next (`step` 1) or previous (-1) value;
    /// "not set" sits before the first and after the last.
    pub fn change(&mut self, step: i32) {
        let choices = SETTINGS[self.selected].choices;
        let at = match &self.values[self.selected] {
            None => 0,
            Some(v) => choices.iter().position(|c| c == v).map_or(0, |i| i + 1),
        };
        let n = choices.len() as i32 + 1;
        let next = (at as i32 + step).rem_euclid(n) as usize;
        self.values[self.selected] = (next > 0).then(|| choices[next - 1].to_owned());
    }

    pub fn reset(&mut self) {
        self.values[self.selected] = None;
    }

    pub fn value(&self, row: usize) -> Option<&str> {
        self.values[row].as_deref()
    }

    /// The file's text: a line for each setting that has a value.
    pub fn conf(&self) -> String {
        SETTINGS
            .iter()
            .zip(&self.values)
            .filter_map(|(s, v)| v.as_ref().map(|v| format!("{}={v}\n", s.name)))
            .collect()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.conf())
    }
}

/// `NAME=value` lines of the known settings (anything else is ignored, so a
/// hand-edited file can't make `run.sh` run what the menu doesn't list).
fn parse(conf: &str) -> Vec<(String, String)> {
    conf.lines()
        .filter_map(|l| l.trim().split_once('='))
        .filter(|(n, v)| {
            SETTINGS.iter().any(|s| s.name == *n)
                && !v.is_empty()
                && v.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.x".contains(c))
        })
        .map(|(n, v)| (n.to_owned(), v.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn cycles_through_unset_and_the_choices() {
        let mut m = Menu::new("", none);
        let row = SETTINGS
            .iter()
            .position(|s| s.name == "VICTORY_WARM")
            .unwrap();
        m.selected = row;
        assert_eq!(m.value(row), None);
        m.change(1);
        assert_eq!(m.value(row), Some("0"));
        m.change(1);
        assert_eq!(m.value(row), Some("1"));
        m.change(1);
        assert_eq!(m.value(row), None);
        m.change(-1);
        assert_eq!(m.value(row), Some("1"));
        m.reset();
        assert_eq!(m.value(row), None);
    }

    #[test]
    fn the_file_round_trips_and_wins_over_the_environment() {
        let env = |n: &str| (n == "MUTE").then(|| "1".to_owned());
        let m = Menu::new("VICTORY_OUTPUT=1920x1080\nMUTE=0\n", env);
        let at = |name| SETTINGS.iter().position(|s| s.name == name).unwrap();
        assert_eq!(m.value(at("VICTORY_OUTPUT")), Some("1920x1080"));
        assert_eq!(m.value(at("MUTE")), Some("0"));
        assert_eq!(m.conf(), "VICTORY_OUTPUT=1920x1080\nMUTE=0\n");
        let again = Menu::new(&m.conf(), none);
        assert_eq!(again.conf(), m.conf());
        // Not set in the file: what the process was started with.
        let m = Menu::new("", env);
        assert_eq!(m.value(at("MUTE")), Some("1"));
    }

    #[test]
    fn unknown_names_and_odd_values_are_dropped() {
        let m = Menu::new("EVIL=1\nMUTE=$(rm -rf ~)\nVICTORY_WARM=0\n", none);
        assert_eq!(m.conf(), "VICTORY_WARM=0\n");
    }

    #[test]
    fn selection_wraps() {
        let mut m = Menu::new("", none);
        m.up();
        assert_eq!(m.selected, SETTINGS.len() - 1);
        m.down();
        assert_eq!(m.selected, 0);
    }
}

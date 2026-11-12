//! Settings in SDL's pref folder (`settings.txt`, `key = value` lines).
//!
//! For now the passwords: the original makes them once, at random, when it
//! first writes "Quagmire Prefs" (seg1:0x4fbe: 9 x 7 letters `a` + rand(12)
//! - 1, so `a`..`l`), and each copy of the game keeps its own. The port does
//! the same: made on the first start, kept here.

use std::path::PathBuf;

const FOLDER: &str = "Ouro Quagmire";
const FILE: &str = "settings.txt";

pub struct Settings {
    /// The passwords of levels 5, 10, ..., 45 (Password Continue), shown in
    /// the status bar on levels 6, 12, 16, 21, 26, 31, 36, 41, 46.
    pub passwords: [String; 9],
}

fn path() -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("", FOLDER).ok().map(|d| d.join(FILE))
}

/// 9 passwords of 7 letters a..l from the clock.
fn new_passwords() -> [String; 9] {
    let mut x = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
    std::array::from_fn(|_| {
        (0..7)
            .map(|_| {
                // xorshift64*
                x ^= x >> 12;
                x ^= x << 25;
                x ^= x >> 27;
                let r = x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33;
                (b'a' + (r % 12) as u8) as char
            })
            .collect()
    })
}

fn valid(p: &str) -> bool {
    p.len() == 7 && p.bytes().all(|b| (b'a'..=b'l').contains(&b))
}

impl Settings {
    /// Read the settings; what is missing is made and written back.
    pub fn load() -> Settings {
        let text = path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let mut passwords = None;
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=')
                && k.trim() == "passwords"
            {
                let v: Vec<String> = v.split(',').map(|p| p.trim().to_string()).collect();
                if v.len() == 9 && v.iter().all(|p| valid(p)) {
                    passwords = Some(std::array::from_fn(|i| v[i].clone()));
                }
            }
        }
        let made = passwords.is_none();
        let s = Settings { passwords: passwords.unwrap_or_else(new_passwords) };
        if made {
            s.save();
        }
        s
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        let text = format!("passwords = {}\n", self.passwords.join(","));
        if let Err(e) = std::fs::write(&p, text) {
            eprintln!("{}: {e}", p.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_passwords_are_seven_letters_a_to_l() {
        assert!(new_passwords().iter().all(|p| valid(p)));
    }
}

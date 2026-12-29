//! The command line. Arguments needn't be Unicode (a file name on Linux is any bytes):
//! `std::env::args` panics on one that isn't, before there is a window to say so in.

use std::ffi::OsString;
use std::path::PathBuf;

/// What the command line asks for; the caller fills in what the environment says first.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub control_port: Option<u16>,
    pub read_root: Option<PathBuf>,
    pub write_root: Option<PathBuf>,
    pub in_window_menus: bool,
    pub version: bool,
    pub files: Vec<String>,
    /// Files whose names aren't Unicode, which can't be opened (as shown to the user).
    pub unreadable: Vec<String>,
}

const READ_ROOT: &str = "--automation-read-root";
const WRITE_ROOT: &str = "--automation-write-root";

impl Args {
    /// Read `args` (without the program's name) over what is set already. An error is an option
    /// that can't be understood and must not be ignored: a root that confines automation.
    pub fn read(mut self, args: impl Iterator<Item = OsString>) -> Result<Self, String> {
        let mut args = args;
        while let Some(a) = args.next() {
            let a = match a.into_string() {
                Ok(a) => a,
                Err(a) => {
                    let shown = a.to_string_lossy().into_owned();
                    if shown.starts_with("--") {
                        return Err(format!("`{shown}` isn't Unicode: give the folder as the next argument"));
                    }
                    self.unreadable.push(shown);
                    continue;
                }
            };
            match a.as_str() {
                "--control" => self.control_port = args.next().and_then(|p| p.to_str()?.parse().ok()),
                READ_ROOT => self.read_root = args.next().map(PathBuf::from),
                WRITE_ROOT => self.write_root = args.next().map(PathBuf::from),
                "--in-window-menus" => self.in_window_menus = true,
                "--version" => self.version = true,
                _ => match a.split_once('=') {
                    Some((READ_ROOT, d)) => self.read_root = Some(d.into()),
                    Some((WRITE_ROOT, d)) => self.write_root = Some(d.into()),
                    _ => self.files.push(a),
                },
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(args: &[&str]) -> Args {
        Args::default().read(args.iter().map(OsString::from)).unwrap()
    }

    #[test]
    fn options_and_files_are_told_apart() {
        let a = read(&["--control", "9000", "a.svg", "--automation-read-root", "/r", "--automation-write-root=/w=1", "b=c.png", "--in-window-menus"]);
        assert_eq!((a.control_port, a.in_window_menus, a.version), (Some(9000), true, false));
        assert_eq!((a.read_root, a.write_root), (Some("/r".into()), Some("/w=1".into())));
        assert_eq!(a.files, ["a.svg", "b=c.png"]);
        assert!(read(&["--version"]).version);
        // What the environment said stays unless an option replaces it.
        let env = Args { control_port: Some(1), read_root: Some("/env".into()), ..Default::default() };
        let a = env.read(["--control", "x"].iter().map(OsString::from)).unwrap();
        assert_eq!((a.control_port, a.read_root), (None, Some("/env".into())));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_name_that_is_not_unicode_is_told_not_a_crash() {
        use std::os::unix::ffi::OsStringExt;
        let bad = |s: &[u8]| OsString::from_vec(s.to_vec());
        let a = Args::default().read([bad(b"caf\xe9.svg"), "ok.svg".into()].into_iter()).unwrap();
        assert_eq!((a.files, a.unreadable), (vec!["ok.svg".to_string()], vec!["caf\u{fffd}.svg".to_string()]));
        // A root is used as it is, and one that would be lost stops the start.
        let a = Args::default().read([READ_ROOT.into(), bad(b"/r\xe9")].into_iter()).unwrap();
        assert_eq!(a.read_root, Some(PathBuf::from(bad(b"/r\xe9"))));
        assert!(Args::default().read([bad(b"--automation-write-root=/w\xe9")].into_iter()).is_err());
    }
}

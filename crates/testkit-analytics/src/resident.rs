use std::process::Command;

/// The memory the program holds now, as `ps` counts it.
pub fn resident_kib() -> u64 {
    let pid = std::process::id().to_string();
    let ps = Command::new("ps").args(["-o", "rss=", "-p", &pid]).output();
    let printed = String::from_utf8(ps.expect("ps ran").stdout).expect("text");
    printed.trim().parse().expect("a size")
}

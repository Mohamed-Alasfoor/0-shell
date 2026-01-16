use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::Action;

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};

pub fn run(argv: &[String]) -> Result<Action, String> {
    let mut show_all = false;
    let mut long = false;
    let mut classify = false;
    let mut paths = vec![];

    for a in argv.iter().skip(1) {
        if a.starts_with('-') && a.len() > 1 {
            for ch in a.chars().skip(1) {
                match ch {
                    'a' => show_all = true,
                    'l' => long = true,
                    'F' => classify = true,
                    _ => return Err(format!("ls: unsupported flag -{}", ch)),
                }
            }
        } else {
            paths.push(a.to_string());
        }
    }

    if paths.is_empty() {
        paths.push(".".into());
    }

    let multi = paths.len() > 1;

    for (i, p) in paths.iter().enumerate() {
        let path = Path::new(p);
        let md = fs::metadata(path).map_err(|e| format!("ls: {}: {}", p, e))?;

        if multi {
            println!("{}:", p);
        }

        if md.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .map_err(|e| format!("ls: {}: {}", p, e))?
                .filter_map(Result::ok)
                .collect();

            entries.sort_by_key(|e| e.file_name());

            let mut visible: Vec<(PathBuf, fs::Metadata, String)> = Vec::new();
            for entry in entries {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !show_all && name.starts_with('.') {
                    continue;
                }
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                visible.push((entry.path(), meta, name));
            }

            if long {
                let total = calc_total_blocks(&visible);
                println!("total {}", total);

                for (full_path, meta, name) in &visible {
                    print_long(meta, full_path, name, classify);
                }
            } else {
                let mut first = true;

                if show_all {
                    print!(".  ..");
                    first = false;
                }

                for (full_path, _meta, name) in &visible {
                    let name = decorated_name(full_path, name, classify);
                    if !first {
                        print!("  ");
                    }
                    print!("{}", name);
                    first = false;
                }
                println!();
            }
        } else {
            if long {
                print_long(&md, path, p, classify);
            } else {
                println!("{}", decorated_name(path, p, classify));
            }
        }

        if multi && i + 1 < paths.len() {
            println!();
        }
    }

    Ok(Action::Continue)
}

fn calc_total_blocks(entries: &[(PathBuf, fs::Metadata, String)]) -> u64 {
    let mut total_512 = 0u64;
    
    for (_, md, _) in entries {
        let size = md.len();
        let blocks = (size + 511) / 512;
        total_512 += if blocks > 0 { blocks } else { 2 };
    }
    
    (total_512 + 1) / 2
}

 fn decorated_name(path: &Path, name: &str, classify: bool) -> String {
    if !classify {
        return name.to_string();
    }

    match path.symlink_metadata() {
        Ok(md) => {
            let ft = md.file_type();
            if ft.is_dir() {
                format!("{}/", name)
            } else if ft.is_symlink() {
                format!("{}@", name)
            } else {
                format!("{}*", name)
            }
        }
        Err(_) => name.to_string(),
    }
}


fn print_long(md: &fs::Metadata, path: &Path, name: &str, classify: bool) {
    let perms = permission_string(md);
    let links = hard_link_count(md);
    let user = current_user();
    let size = md.len();
    let (month, day, time) = format_mtime(md.modified().ok());

    let name = decorated_name(path, name, classify);

    println!(
        "{} {} {:<6} {:>5} {} {:>2} {} {}",
        perms,
        links,
        user,
        size,
        month,
        day,
        time,
        name
    );
}

fn permission_string(md: &fs::Metadata) -> String {
    let mut s = String::with_capacity(10);
    let ftype = md.file_type();
    if ftype.is_dir() {
        s.push('d');
    } else if ftype.is_symlink() {
        s.push('l');
    } else {
        s.push('-');
    }

    #[cfg(unix)]
    {
        let mode = md.permissions().mode();
        let bits = [
            0o400, 0o200, 0o100,
            0o040, 0o020, 0o010,
            0o004, 0o002, 0o001,
        ];
        for (i, bit) in bits.iter().enumerate() {
            let c = match i % 3 {
                0 => 'r',
                1 => 'w',
                _ => 'x',
            };
            if mode & bit != 0 {
                s.push(c);
            } else {
                s.push('-');
            }
        }
    }

    #[cfg(not(unix))]
    {
        if md.is_dir() {
            s.push_str("rwxr-xr-x");
        } else {
            s.push_str("rw-r--r--");
        }
    }

    s
}

fn hard_link_count(_md: &fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        md.nlink() as u64
    }
    #[cfg(not(unix))]
    {
        1
    }
}

fn current_user() -> String {
    if let Ok(name) = env::var("USERNAME") {
        return name;
    }
    if let Ok(name) = env::var("USER") {
        return name;
    }
    "user".to_string()
}

fn format_mtime(mtime: Option<SystemTime>) -> (String, u32, String) {
    if let Some(t) = mtime {
        let dur = t.duration_since(UNIX_EPOCH).unwrap_or_default();
        let secs = dur.as_secs();

        let days = secs / 86_400;
        let day_of_year = (days % 365) as u32;

        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun",
            "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        const MONTH_DAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

        let mut m = 0;
        let mut d = day_of_year;
        while m < 11 && d >= MONTH_DAYS[m] {
            d -= MONTH_DAYS[m];
            m += 1;
        }
        let month = MONTHS[m].to_string();
        let day = d + 1;

        let rem = secs % 86_400;
        let hour = (rem / 3600) as u32;
        let min = ((rem % 3600) / 60) as u32;
        let time = format!("{:02}:{:02}", hour, min);

        (month, day, time)
    } else {
        ("---".into(), 0, "--:--".into())
    }
}

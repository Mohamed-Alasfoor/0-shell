use std::fs;
use std::path::Path;
use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    if argv.len() < 3 {
        return Err("mv: missing operand".into());
    }

    // Last argument is always the target
    let (sources, target_str) = argv[1..].split_at(argv.len() - 2);
    let target = Path::new(&target_str[0]);

    // If we have multiple sources, the target must be an existing directory
    if sources.len() > 1 {
        let md = fs::metadata(target)
            .map_err(|e| format!("mv: target {}: {}", target.display(), e))?;
        if !md.is_dir() {
            return Err(format!("mv: target {} is not a directory", target.display()));
        }

        for src_str in sources {
            let src = Path::new(src_str);
            let dest = target.join(
                src.file_name().unwrap_or_default()
            );
            move_one(src, &dest)?;
        }
    } else {
        // Single source
        let src = Path::new(&sources[0]);

        let dest = if target.is_dir() {
            target.join(src.file_name().unwrap_or_default())
        } else {
            target.to_path_buf()
        };

        move_one(src, &dest)?;
    }

    Ok(Action::Continue)
}


fn move_one(src: &Path, dest: &Path) -> Result<(), String> {
    match fs::rename(src, dest) {
        Ok(_) => Ok(()),
        Err(_e) => {
            // Fallback: copy then remove (dirs rely on rename; copy works for files)
            let md = fs::metadata(src)
                .map_err(|e| format!("mv: {}: {}", src.display(), e))?;

            if md.is_dir() {
                return Err(format!(
                    "mv: cannot move directory {} across filesystems",
                    src.display()
                ));
            }

            fs::copy(src, dest)
                .map_err(|e| format!("mv: copy {} -> {}: {}", src.display(), dest.display(), e))?;
            fs::remove_file(src)
                .or_else(|_| fs::remove_dir_all(src))
                .map_err(|e| format!("mv: remove {}: {}", src.display(), e))?;
            Ok(())
        }
    }
}

use std::fs;
use std::path::Path;
use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    if argv.len() < 3 {
        return Err("cp: missing operand".into());
    }
    let src = Path::new(&argv[1]);
    let dst = Path::new(&argv[2]);

    let src_md = fs::metadata(src).map_err(|e| format!("cp: {}: {}", src.display(), e))?;
    if src_md.is_dir() {
        return Err("cp: copying directories is not supported in this shell".into());
    }

    let target = if dst.is_dir() {
        dst.join(src.file_name().unwrap_or_default())
    } else {
        dst.to_path_buf()
    };

    fs::copy(src, &target)
        .map_err(|e| format!("cp: {} -> {}: {}", src.display(), target.display(), e))?;
    Ok(Action::Continue)
}

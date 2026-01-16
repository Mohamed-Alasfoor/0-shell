
pub fn split_argv_preserve_quotes(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut chars = line.chars();

    enum Mode { Normal, InSingle, InDouble }
    let mut mode = Mode::Normal;

    while let Some(c) = chars.next() {
        match mode {
            Mode::Normal => match c {
                ' ' | '\t' => {
                    if !buf.is_empty() {
                        out.push(std::mem::take(&mut buf));
                    }
                }
                '"' => mode = Mode::InDouble,
                '\'' => mode = Mode::InSingle,
                _ => buf.push(c),
            },
            Mode::InSingle => {
                if c == '\'' { mode = Mode::Normal; } else { buf.push(c); }
            }
            Mode::InDouble => {
                if c == '"' { mode = Mode::Normal; } else { buf.push(c); }
            }
        }
    }

    if !buf.is_empty() {
        out.push(buf);
    }

    match mode {
        Mode::Normal => Ok(out),
        Mode::InSingle => Err("Unclosed single quote".into()),
        Mode::InDouble => Err("Unclosed double quote".into()),
    }
}

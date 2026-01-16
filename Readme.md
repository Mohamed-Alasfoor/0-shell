# 0-Shell – Mini Unix Shell in Rust

This project is a **minimal Unix-like shell written entirely in Rust**, without using any external binaries.  
All commands (`cd`, `pwd`, `ls`, `cat`, `mkdir`, `rm`, `cp`, `mv`, `echo`, `exit`) are implemented **from scratch** using only the Rust standard library.

---

## 📌 Features

### ✔ Fully Custom Shell
- Custom REPL loop (`run.rs`)
- Custom command parser with support for:
  - single quotes `'...'`
  - double quotes `"...."`
  - whitespace separation
  - error detection for unclosed quotes

### ✔ Built-in Commands (All Implemented From Scratch)

| Command | Behavior |
|--------|----------|
| `cd` | Change directory (`env::set_current_dir`) |
| `pwd` | Print working directory |
| `echo` | Print arguments with spacing |
| `mkdir` | Create directories |
| `ls` | List files with flags `-l`, `-a`, `-F` |
| `cat` | Show file contents |
| `cp` | Copy files |
| `mv` | Move/rename files & folders |
| `rm` | Remove files or folders (with `-r`) |
| `exit` | Exit the shell with optional exit code |

Every command is located inside `src/builtins/`.

---

## 💡 No External Binaries

This shell does **not** call system utilities like `/bin/ls`, `/bin/cp`, `/bin/rm`, etc.

Instead, it uses:

### 👉 `std::fs`
File listing, copying, deletion, metadata, directory creation  
(e.g., `fs::read_dir`, `fs::metadata`, `fs::copy`, `fs::remove_file`, `fs::create_dir`)

### 👉 `std::env`
Directory navigation (`env::set_current_dir`, `env::current_dir`)

### 👉 `std::io`
Reading input, printing output, reading files (`read_to_end`, `stdout().write_all`)

This guarantees that **all behavior is internally implemented**, satisfying the project rules.

---

## 🚀 How to Run

```sh
cargo build
cargo run
```

or directly:

```sh
cargo run --bin zero_shell
```

---

## ✔ Example Usage

```
$ mkdir test
$ cd test
$ pwd
$ echo "Hello World"
$ ls -l -a -F
$ cat file.txt
$ cp file.txt copy.txt
$ mv copy.txt moved.txt
$ rm moved.txt
$ exit
```

---

## 📂 Project Structure

```
0-shell/
 ├── src/
 │   ├── builtins/
 │   │   ├── cat.rs
 │   │   ├── cd.rs
 │   │   ├── cp.rs
 │   │   ├── echo.rs
 │   │   ├── exit.rs
 │   │   ├── ls.rs
 │   │   ├── mkdir.rs
 │   │   ├── mod.rs
 │   │   ├── mv.rs
 │   │   ├── pwd.rs
 │   │   └── rm.rs
 │   ├── main.rs
 │   ├── parser.rs
 │   └── run.rs
 ├── Cargo.lock
 └── Cargo.toml
```

---



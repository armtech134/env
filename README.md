# env - Windows User Environment Variable CLI

A small Rust CLI for reading, creating, editing, appending to, and removing persistent **user-level** Windows environment variables.

## Commands

```powershell
env new NAME VALUE
env edit NAME VALUE
env append NAME VALUE
env get NAME
env rm NAME
env --version
```

A value of `.` is interpreted as the current working directory:

```powershell
env new PROJECT_DIR .
env append PATH .
```

`append` joins entries with a semicolon. It does not add a trailing semicolon. If the exact value is already a semicolon-separated entry in the variable, the command prints an error and leaves the variable unchanged.

`get` prints each semicolon-separated entry on its own line and, when there are multiple entries, prints `Displayed {numberOfValues} values.` afterward.

## Build

Requires Rust 1.85 or newer and Windows for persistent registry operations.

```powershell
cargo build --release
# Binary: target\release\env.exe
```

Put `env.exe` in a directory on your PATH to invoke it as `env`.

## Examples

```powershell
env new PROJECT_DIR "C:\Projects"
env edit PROJECT_DIR "D:\Development"
env append PATH "C:\Projects\bin"
env append PATH .
# If C:\Projects\bin is already an entry in PATH, append reports an error.
env get PROJECT_DIR
env rm PROJECT_DIR
env --version
env --help
```

## Notes

- Changes are written to `HKEY_CURRENT_USER\Environment`; they persist for the Windows user and do not require administrator privileges.
- Existing terminal processes do not have their environment refreshed. Open a new terminal to see updated values.
- `edit PATH` and `rm PATH` can disrupt commands that depend on PATH. Use them carefully.
- This implementation is intentionally Windows-specific. Other operating systems return an unsupported-platform error.
- `append` rejects values that exactly match an existing semicolon-separated entry; it does not add duplicates.

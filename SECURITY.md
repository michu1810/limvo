# Security policy

Limvo handles sign-in tokens of other applications, so security reports
get priority.

## Reporting a vulnerability

Please report privately through GitHub: open the **Security** tab of this
repository and choose **Report a vulnerability**. Do not open a public issue
for anything that could expose a credential.

Include the Limvo version, your Windows version, and the steps to
reproduce. You can expect a first answer within a week.

## What is in scope

- Any way a token could leave the machine other than in the usage request to
  the provider it belongs to.
- Tokens appearing in logs, settings, crash output or the interface.
- Ways for web content or another process to call Limvo's commands.
- Installer or update integrity, including the update feed and its signatures.
- Text from a session file or the saved status line reaching the terminal as
  control sequences, or conversation text being kept by Limvo.

## Design commitments

- Credentials are read only, kept in memory for one request, and never
  written, refreshed or logged.
- The interface has no direct access to the file system, the network or the
  credentials. It can only call the commands in `src-tauri/src/commands.rs`,
  under a strict content security policy.
- The folder of an extra account is picked in the system folder dialog,
  opened by the core. The interface names only the service and a label; no
  command accepts a path from it. The core checks that the folder holds the
  service's sign-in file without returning its contents.
- The only network destinations are the usage APIs of the signed-in services
  (`api.anthropic.com`, `chatgpt.com`, `api2.cursor.sh`,
  `cloudcode-pa.googleapis.com`), over HTTPS, each with its own token, and the
  update feed on GitHub Releases (`github.com`, served from
  `objects.githubusercontent.com`), which gets no token at all.
- Dependencies are checked against the published security advisories.
  Every pull request, every push to `develop` and `main`, and every release
  checks the Rust crates against the RustSec database (`cargo deny`:
  any vulnerable, unsound, unmaintained or yanked crate in the Windows build)
  and the npm packages against the npm advisories (any severity in the
  interface, high or critical in the build tools), and verifies the npm
  registry signatures. A release does not start while this check fails. Any
  ignored advisory is listed with its reason in `src-tauri/deny.toml`.
- Updates install only when their minisign signature matches the public key
  in `src-tauri/tauri.conf.json`. The private key lives only in the `release`
  environment of this repository, which serves `v*` tag runs after the
  maintainer approves them.
- The session files of Claude Code and Codex are read for token counts,
  models, times and working folders only. The conversation is skipped by the
  parser and never kept or logged, and only a project folder's name, not its
  path, reaches the interface.
- Claude Code's `settings.json` is written only when the user turns on the
  status line, and then only its `statusLine` key, with every other key kept
  in its order. A status line of the user's own is never replaced, a file
  that is not plain JSON is left alone, and the file is replaced in one move
  so Claude Code never reads half of it. The command it adds,
  `limvo.exe --statusline`, prints a saved line with control characters and
  invisible direction marks removed and exits without network access. The
  command holds only Limvo's own path, made of letters, digits and
  `/:._-+~`, quoted when it has a space or parentheses; a path with any
  character a shell could read as code (`$`, a backtick, `&`, `;`, quotes)
  is refused rather than written. The interface cannot name the command or
  a file, and what it hands over for the line is cut to a fixed size.
- Session files are read with bounds: a line over 64 MB is skipped without
  being held in memory, a Codex session file over 64 MB, compressed or not,
  is not opened, and no session is decompressed past 256 MB. Folders are walked without
  following links.
- Other apps' stores are opened read-only: Cursor's settings database with
  SQLite's read-only flags, the Credential Manager entries of Antigravity and
  the GitHub CLI with `CredReadW`, and the CLI's `hosts.yml` as plain text.
  Nothing is written back.

<!-- markdownlint-configure-file {
  "MD013": {
    "code_blocks": false,
    "tables": false
  },
  "MD033": false,
  "MD041": false
} -->

<div align="center">

# drako

[![crates.io](https://img.shields.io/crates/v/drako?logo=rust&logoColor=white&style=flat-square)](https://crates.io/crates/drako)

drako is a **better directory creation tool**.

drako creates directories with project initialization options, so you can set up
new projects in just a few keystrokes.<br />
drako works on all major operating systems and is written in Rust 🦀.

[Getting started](#getting-started) •
[Installation](#installation) •
[Configuration](#configuration) •
[Integrations](#third-party-integrations)

</div>

## Getting started

```sh
drako myproject                  # Create a simple directory
drako myproject --git            # Create a directory and initialize git
drako myproject --git --readme   # Create a directory with git and README.md
drako project1 project2 --npm    # Create multiple directories with npm init
drako myproject -755             # Create a directory with permissions set to 755
drako myproject --verbose        # Create a directory with verbose output
drako myproject --git --dry-run  # Preview what would happen, change nothing
drako myproject --cd             # Create and cd into it (needs shell integration)
drako myproject -l=apache        # Choose a license: mit, apache, gpl3, bsd3

# Use short flags for convenience
drako myproject -g -r            # Same as --git --readme
drako myproject -v -755          # Create with verbose output and permissions 755
```

Create an alias for even faster usage:

```sh
# Add to your shell config file (.bashrc, .zshrc, etc.)
alias dr='drako'
alias drv='drako -v'             # Always use verbose output

# Then use it like this:
dr newproject -g -r                # Create directory with git and README
drv newproject -g -755             # Create with git, verbose output and permissions 755
```

## Installation

### Using Cargo

```bash
cargo install drako
```

### Using Homebrew

```bash
brew install 0mykull/tap/drako
```

drako can be installed in a few easy steps:

1. **Install binary**

   drako runs on most major platforms. If your platform isn't listed below,
   please [open an issue](https://github.com/0mykull/drako/issues).

      <details>
      <summary>Linux / WSL</summary>

   > Using cargo:
   >
   > ```sh
   > cargo install drako --locked
   > ```
   >
   > Using Homebrew:
   >
   > ```sh
   > brew install 0mykull/tap/drako
   > ```
   >
   > Or, use the install script:
   >
   > ```sh
   > curl -sSfL https://raw.githubusercontent.com/0mykull/drako/master/install.sh | sh
   > ```

      </details>

      <details>
      <summary>macOS</summary>

   > Using Homebrew:
   >
   > ```sh
   > brew tap 0mykull/drako
   > brew install drako
   > ```
   >
   > Using cargo:
   >
   > ```sh
   > cargo install drako --locked
   > ```
   >
   > Or, use the install script:
   >
   > ```sh
   > curl -sSfL https://raw.githubusercontent.com/0mykull/drako/master/install.sh | sh
   > ```

      </details>

      <details>
      <summary>Windows</summary>

   > drako works with PowerShell, as well as shells running in Cygwin, Git
   > Bash, and MSYS2.
   >
   > The recommended way to install drako is via cargo:
   >
   > ```sh
   > cargo install drako --locked
   > ```
   >
   > If you're using Cygwin, Git Bash, or MSYS2, you can also use the install script:
   >
   > ```sh
   > curl -sSfL https://raw.githubusercontent.com/0mykull/drako/master/install.sh | sh
   > ```

      </details>

2. **Setup aliases** (optional)

   To make drako even more convenient, add aliases to your shell configuration.

   <details>
   <summary>Bash</summary>

   > Add this to your config file (usually `~/.bashrc`):
   >
   > ```sh
   > # Basic alias
   > alias md='drako'
   >
   > # Aliases with common options
   > alias mdg='drako --git'
   > alias mdr='drako --readme'
   > alias mdgr='drako --git --readme'
   >
   > # Shell completion
   > eval "$(drako --completions bash)"
   > eval "$(drako --init-shell bash)"   # enables --cd
   > ```

   </details>

   <details>
   <summary>Zsh</summary>

   > Add this to your config file (usually `~/.zshrc`):
   >
   > ```sh
   > # Basic alias
   > alias md='drako'
   >
   > # Aliases with common options
   > alias mdg='drako --git'
   > alias mdr='drako --readme'
   > alias mdgr='drako --git --readme'
   >
   > # Shell completion
   > eval "$(drako --completions zsh)"
   > eval "$(drako --init-shell zsh)"   # enables --cd
   > ```

   </details>

   <details>
   <summary>Fish</summary>

   > Add this to your config file (usually `~/.config/fish/config.fish`):
   >
   > ```sh
   > # Basic alias
   > alias md='drako'
   >
   > # Aliases with common options
   > alias mdg='drako --git'
   > alias mdr='drako --readme'
   > alias mdgr='drako --git --readme'
   >
   > # Shell completion
   > drako --completions fish | source
   > drako --init-shell fish | source   # enables --cd
   > ```

   </details>

   <details>
   <summary>PowerShell</summary>

   > Add this to your PowerShell profile (find it by running `echo $profile`):
   >
   > ```powershell
   > # Basic alias
   > Set-Alias -Name md -Value drako
   >
   > # Function aliases with common options
   > function mdg { drako --git $args }
   > function mdr { drako --readme $args }
   > function mdgr { drako --git --readme $args }
   > ```

   </details>

## Features

drako provides several project initialization options:

| Flag                | Short  | Description                                                       |
| ------------------- | ------ | ----------------------------------------------------------------- |
| `--git`             | `-g`   | Initialize a Git repository                                       |
| `--readme`          | `-r`   | Generate a template README.md file                                |
| `--license[=TYPE]`  | `-l`   | Generate a LICENSE (`mit` default, `apache`, `gpl3`, `bsd3`)      |
| `--docker`          | `-do`  | Generate a template Dockerfile                                    |
| `--go`              | `-go`  | Initialize a Go module (named after the directory)                |
| `--cargo`           | `-c`   | Initialize a Rust Cargo project                                   |
| `--npm`             | `-n`   | Initialize an npm project (package.json)                          |
| `--bun`             | `-b`   | Initialize a Bun project                                          |
| `--yarn`            | `-y`   | Initialize a Yarn project                                         |
| `--pnpm`            | `-p`   | Initialize a pnpm project                                         |
| `--deno`            | `-d`   | Initialize a Deno project                                         |
| `--python`          | `-P`   | `pyproject.toml` and a `.venv`                                    |
| `--typescript`      | `-t`   | `npm init`, `tsconfig.json` and `src/index.ts`                    |
| `--verbose`         | `-v`   | Show detailed output                                              |
| `--dry-run`         |        | Print what would be done without changing anything                |
| `--cd`              |        | Change into the first directory (needs `--init-shell` setup)      |
| `--completions SH`  |        | Print completions for bash, zsh, fish, elvish or powershell       |
| `--init-shell SH`   |        | Print the shell function that makes `--cd` work (bash, zsh, fish) |
|                     | `-###` | Set directory permissions (octal, e.g. `-700`, `-755`)            |

Existing files such as `README.md` or `LICENSE` are never overwritten. Colour is
disabled automatically when output is not a terminal or `NO_COLOR` is set.
Setting permissions is only supported on Unix.

## Configuration

### Custom aliases

You can create custom aliases with your most frequently used options:

```sh
# For bash/zsh/fish
alias mdweb='drako --git --readme --npm'
alias mdrust='drako --git --readme --cargo'
alias mdgo='drako --git --readme --go'

# For PowerShell
function mdweb { drako --git --readme --npm $args }
function mdrust { drako --git --readme --cargo $args }
function mdgo { drako --git --readme --go $args }
```

### Environment variables

- `NO_COLOR`: disable coloured output.
- `DRAKO_SHELL_INTEGRATION`: set by the `--init-shell` wrapper so `--cd` knows it can work.

## Third-party integrations

drako can be integrated with various tools and workflows:

| Application       | Description                       | Integration                 |
| ----------------- | --------------------------------- | --------------------------- |
| Git hooks         | Automatically initialize projects | Use in post-clone hooks     |
| CI/CD pipelines   | Create project structures         | Include in workflow scripts |
| Project templates | Standardize project setup         | Combine with template tools |

## Roadmap

### Done

- [x] Rename project from "makedir" to "drako"
- [x] Split the code into modules (`cli`, `app`, `ops`, `templates`, `messages`, `shell`) and standardize formatting
- [x] Comprehensive `--help`, shell completions (`--completions`) and man page (`--man`)
- [x] `--cd` via shell integration (`--init-shell`), covering the `mkdir -p "$1" && cd "$1"` pattern
- [x] `--dry-run`, `NO_COLOR` support, and no-overwrite protection for generated files
- [x] Project scaffolds: Git, Cargo, Go, npm, Yarn, pnpm, Bun, Deno, Python, TypeScript
- [x] Docker, README and license templates (MIT, Apache-2.0, GPL-3.0, BSD-3-Clause)

### Next (top priorities)

- [ ] **Become a true `mkdir` replacement:** add `-m MODE` and `-p/--parents` so `alias mkdir=drako` works in scripts (this means making pnpm long-only, `--pnpm`)
- [ ] **Ship it:** publish to crates.io, run the release workflow for the first tag, then add Homebrew
- [ ] **Directory trees:** create a whole layout in one command, e.g. `drako app --tree "src,tests,docs/api"`; add `--json` output for scripting

### Distribution

- [ ] Verify `install.sh` and the release workflow against a real GitHub release
- [ ] Submit a PR to homebrew-core and keep a Homebrew formula in the repo
- [ ] Automate releases with `cargo-dist`, `cargo-release` or `release-plz`
- [ ] Update the install sections of this README once the above exist

### Code quality

- [ ] Merge the three older integration test files into one with a shared helper
- [ ] Replace the `normalize_args` compatibility shim with strict parsing, deprecating legacy spellings (`-755`, `-go`, `-do`, `--mit`)
- [ ] Make the `--cd` wrapper robust (e.g. with `--mode` before the directory) and test the zsh and fish versions
- [ ] Add `#[non_exhaustive]` to `Error` and `Step`, and narrow `pub mod` to `pub(crate)` if no library API is wanted
- [ ] CI: `cargo-deny`, `cargo-audit`, Dependabot/Renovate and a `windows-latest` job
- [ ] Snapshot tests (`trycmd`/`insta`) for `--help` and `--dry-run`; property tests (`proptest`) for argument normalization

### Features and ideas

- [ ] Process multiple directories in parallel (needs per-directory output buffering)
- [ ] Replace the `curl | bash` pattern in the Dockerfile template
- [ ] Password protection for directories (under consideration)

## Contributing

Contributions are welcome! To contribute:

1. **Fork the repo.**
2. **Make your changes.**
3. **Test thoroughly.**
4. **Submit a Pull Request (PR).**

Feel free to open an issue for discussions or ideas.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

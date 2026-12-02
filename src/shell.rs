//! Shell integration: a wrapper function that makes `--cd` work, since a
//! child process cannot change its parent shell's directory.

use crate::cli::InitShell;

const POSIX: &str = r#"drako() {
  DRAKO_SHELL_INTEGRATION=1 command drako "$@" || return $?
  local want_cd=0 target="" a opts_done=0
  for a in "$@"; do
    if [ "$opts_done" = 1 ]; then
      [ -z "$target" ] && target=$a
      continue
    fi
    case "$a" in
      --) opts_done=1 ;;
      --cd) want_cd=1 ;;
      --dry-run) return 0 ;;
      -*) ;;
      *) [ -z "$target" ] && target=$a ;;
    esac
  done
  if [ "$want_cd" = 1 ] && [ -d "$target" ]; then
    cd -- "$target"
  fi
}
"#;

const FISH: &str = r#"function drako
    DRAKO_SHELL_INTEGRATION=1 command drako $argv
    or return $status
    set -l want_cd 0
    set -l target
    set -l opts_done 0
    for a in $argv
        if test $opts_done = 1
            test -z "$target"; and set target $a
            continue
        end
        switch $a
            case --
                set opts_done 1
            case --cd
                set want_cd 1
            case --dry-run
                return 0
            case '-*'
            case '*'
                test -z "$target"; and set target $a
        end
    end
    if test $want_cd = 1; and test -d "$target"
        cd -- $target
    end
end
"#;

pub fn init_script(shell: InitShell) -> &'static str {
    match shell {
        InitShell::Bash | InitShell::Zsh => POSIX,
        InitShell::Fish => FISH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_define_wrapper() {
        assert!(init_script(InitShell::Bash).starts_with("drako()"));
        assert!(init_script(InitShell::Zsh).contains("--cd"));
        assert!(init_script(InitShell::Fish).starts_with("function drako"));
    }
}

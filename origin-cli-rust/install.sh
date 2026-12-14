#!/usr/bin/env bash
set -euo pipefail

for program in git cargo; do
  command -v "$program" >/dev/null || { printf 'Install %s before running the Origin installer.\n' "$program" >&2; exit 1; }
done

repo=${ORIGIN_SOURCE_REPO:-https://github.com/Transductive/origin-cli.git}
ref=${ORIGIN_SOURCE_REF:-main}
install_root=${CARGO_HOME:-"$HOME/.cargo"}
source_dir=$(mktemp -d "${TMPDIR:-/tmp}/origin-install.XXXXXXXX")
trap 'rm -rf -- "$source_dir"' EXIT

git clone --depth 1 --filter=blob:none --sparse --branch "$ref" -- "$repo" "$source_dir/source"
git -C "$source_dir/source" sparse-checkout set origin-cli-rust
git -C "$source_dir/source" rev-parse --short HEAD
cargo install --locked --force --path "$source_dir/source/origin-cli-rust" --bin origin --root "$install_root"

bin_dir=$install_root/bin
"$bin_dir/origin" --version
case ":$PATH:" in
  *":$bin_dir:"*) ;;
  *)
    path_line='export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"'
    add_to_startup() {
      if ! grep -Fqx "$path_line" "$1" 2>/dev/null; then
        printf '\n%s\n' "$path_line" >> "$1"
      fi
    }
    shell=${SHELL:-}
    case "${shell##*/}" in
      zsh) add_to_startup "${ZDOTDIR:-$HOME}/.zshrc" ;;
      bash)
        add_to_startup "$HOME/.bashrc"
        for login_file in "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.profile"; do
          if [ -f "$login_file" ]; then break; fi
        done
        add_to_startup "$login_file" ;;
      sh|dash|ksh|ash) add_to_startup "$HOME/.profile" ;;
      fish) fish -c 'fish_add_path --universal -- $argv[1]' -- "$bin_dir" ;;
    esac
    printf 'Add %s to PATH in this session if your shell cannot yet find origin.\n' "$bin_dir"
    ;;
esac

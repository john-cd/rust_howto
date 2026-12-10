# Purpose: Set shared Cargo output and compiler-cache defaults for repository workspaces.
# Usage: Imported by each workspace justfile; use that workspace's just recipes.
#
# TODO Reviewed ??-??-2026.

# Storage-root overrides: CODE_REPOS_ROOT names the canonical checkout root for tools;
# CODE_TEMP_ROOT holds temporary files;
# CODE_PACKAGES_ROOT stores package-manager data; CODE_TOOLS_ROOT stores portable tools.
# CODE_TARGET_ROOT stores compiled artifacts, CODE_BUILD_ROOT stores intermediate Cargo files,
# and CODE_SCCACHE_ROOT selects the compiler cache.
# SCCACHE_DIR is retained as a fallback when CODE_SCCACHE_ROOT is unset.
build_repo := parent_directory(source_directory())
build_parent := parent_directory(build_repo)
build_slot := if build_parent =~ '^([A-Za-z]:)?[/\\]*$' { "main" } else if file_name(build_parent) == ".worktrees" { file_name(build_repo) } else { "main" }
build_cache_home := env("XDG_CACHE_HOME", join(home_directory(), ".cache"))
build_code_repos_root := env("CODE_REPOS_ROOT", if os_family() == "windows" { "D:/code" } else { join(home_directory(), "code") })
build_code_temp_root := env("CODE_TEMP_ROOT", if os_family() == "windows" { "C:/temp" } else { env("TMPDIR", "/tmp") })
build_code_packages_root := env("CODE_PACKAGES_ROOT", if os_family() == "windows" { "D:/packages" } else { join(home_directory(), ".local/share") })
build_code_tools_root := env("CODE_TOOLS_ROOT", if os_family() == "windows" { "C:/tools" } else { join(home_directory(), ".local/tools") })
build_code_target_root := env("CODE_TARGET_ROOT", if os_family() == "windows" { "D:/target" } else { join(build_cache_home, "cargo-target") })
build_code_build_root := env("CODE_BUILD_ROOT", if os_family() == "windows" { "D:/code_build" } else { join(build_cache_home, "cargo-build") })
build_code_sccache_root := env("CODE_SCCACHE_ROOT", env("SCCACHE_DIR", if os_family() == "windows" { "D:/cache/sccache" } else { join(build_cache_home, "sccache") }))
build_target_base := join(build_code_target_root, "rust_howto")
build_intermediate_base := join(build_code_build_root, "rust_howto")
build_inherited_target := env("CARGO_TARGET_DIR", "")
build_inherited_intermediate := env("CARGO_BUILD_BUILD_DIR", "")

build_target_dir := join(build_target_base, tooling_slot)
build_intermediate_dir := join(build_intermediate_base, tooling_slot)
# Native Just paths; validate slots before exporting build directories.
tooling_slot := if build_slot =~ '^(main|[abc])$' { build_slot } else { error("Invalid worktree slot: " + build_slot) }
tooling_main := if build_parent =~ '^([A-Za-z]:)?[/\\]*$' { build_repo } else if file_name(build_parent) == ".worktrees" { parent_directory(build_parent) } else { build_repo }
build_sccache_basedirs := trim(shell('''
set -euo pipefail
root=$1
printf '%s' "$root"
# Source-only builds, including the CI image, have no registered worktrees.
[[ -e "$root/.git" ]] || exit 0
if ! git -C "$root" -c core.fsmonitor=false rev-parse --show-toplevel >/dev/null 2>&1; then
    exit 0
fi
git -C "$root" -c core.fsmonitor=false worktree list --porcelain | while IFS= read -r line; do
    case "$line" in
        "worktree $root/.worktrees/"*)
            slot=${line#"worktree $root/.worktrees/"}
            if [[ $slot =~ ^[abc]$ ]]; then
                printf '%s%s/.worktrees/%s' "$2" "$root" "$slot"
            fi
            ;;
    esac
done
''', replace(tooling_main, "\\", "/"), if os() == "windows" { ";" } else { ":" }))

export CARGO_TARGET_DIR := build_target_dir
export CARGO_BUILD_TARGET_DIR := build_target_dir
build_setup_binary := join(build_target_dir, if os() == "windows" { "debug/setup-build.exe" } else { "debug/setup-build" })
export CARGO_TERM_QUIET := env("CARGO_TERM_QUIET", "true")
host_build_volume := if os() == "windows" { trim(shell('pwsh.exe -NoLogo -NoProfile -File "$1" -BuildRoot "$2"', join(build_repo, "scripts/cargo-host.ps1"), build_code_build_root)) } else { "ok" }
export CARGO_BUILD_BUILD_DIR := if host_build_volume == "ok" { build_intermediate_dir } else { error("Cargo build root must use NTFS or ReFS (Rust 1.100.0 or newer)") }
# Use direct rustc by default on Windows to avoid sccache's MSVC command-line limit.
build_wrapper_default := if os_family() == "windows" { "" } else { "sccache" }
export RUSTC_WRAPPER := env("RUSTC_WRAPPER", build_wrapper_default)
export CARGO_BUILD_RUSTC_WRAPPER := env("CARGO_BUILD_RUSTC_WRAPPER", build_wrapper_default)
# A configured compiler wrapper can reject incremental compilation.
build_incremental_default := if os_family() == "windows" { if RUSTC_WRAPPER + CARGO_BUILD_RUSTC_WRAPPER == "" { "1" } else { "0" } } else { "0" }
export CARGO_INCREMENTAL := env("CARGO_INCREMENTAL", build_incremental_default)
export SCCACHE_DIR := build_code_sccache_root
export SCCACHE_CACHE_SIZE := "45G"
export SCCACHE_BASEDIRS := build_sccache_basedirs
export TEMP := if os() == "windows" { build_code_temp_root } else { env("TEMP", "/tmp") }
export TMP := if os() == "windows" { build_code_temp_root } else { env("TMP", "/tmp") }
export TMPDIR := if os() == "windows" { build_code_temp_root } else { env("TMPDIR", "/tmp") }
export CODE_REPOS_ROOT := build_code_repos_root
export CODE_PACKAGES_ROOT := build_code_packages_root
export CODE_TOOLS_ROOT := build_code_tools_root
export CODE_TARGET_ROOT := build_code_target_root
export CODE_BUILD_ROOT := build_code_build_root
export CODE_TEMP_ROOT := build_code_temp_root
export CARGO_HOME := env("CARGO_HOME", if os() == "windows" { join(build_code_packages_root, "cargo") } else { join(home_directory(), ".cargo") })
export NUGET_PACKAGES := env("NUGET_PACKAGES", join(build_code_packages_root, "nuget"))
export npm_config_cache := env("npm_config_cache", join(build_code_packages_root, "npm"))

# ---- Build setup ------------------------------------------------------------

# ---- Cargo commands ---------------------------------------------------------

# Run an ad hoc Cargo command with this checkout's shared build environment.
[positional-arguments]
@cargo +args:
    @printf '[cargo] start: %s\n' "$*"
    cargo "$@"
    @printf '[cargo] done: %s\n' "$*"

# ---- Build directories and cache -------------------------------------------

# Connect direct Cargo commands to the same persistent directories as just.
build-setup:
    cargo build --manifest-path "{{ build_repo }}/tools/Cargo.toml" -p setup-build --bin setup-build
    {{ quote(build_setup_binary) }} --repo-root {{ quote(build_repo) }} setup

# Refresh the shared daemon's base directories while no Rust build is running.
cache-setup:
    cargo build --manifest-path "{{ build_repo }}/tools/Cargo.toml" -p setup-build --bin setup-build
    {{ quote(build_setup_binary) }} --repo-root {{ quote(build_repo) }} restart-cache

# Create a named branch in a known slot; existing slots are preserved for reuse.
worktree slot branch:
    cargo build --manifest-path "{{ build_repo }}/tools/Cargo.toml" -p setup-build --bin setup-build
    {{ quote(build_setup_binary) }} --repo-root {{ quote(build_repo) }} worktree --slot {{ quote(slot) }} --branch {{ quote(branch) }} --target-dir {{ quote(build_inherited_target) }} --build-dir {{ quote(build_inherited_intermediate) }}

# These operations use the same Rust command on Unix and Windows.
# ---- Environment diagnostics -----------------------------------------------

# Print the active worktree paths and compiler-cache configuration.
build-env:
    @printf 'WORKTREE_DIR=%s\n' {{ quote(build_repo) }}
    @printf 'WORKTREE_SLOT=%s\n' {{ quote(tooling_slot) }}
    @printf 'REPO_ROOT=%s\n' {{ quote(tooling_main) }}
    @printf 'CODE_TARGET_ROOT=%s\n' {{ quote(build_code_target_root) }}
    @printf 'CODE_BUILD_ROOT=%s\n' {{ quote(build_code_build_root) }}
    @printf 'CODE_SCCACHE_ROOT=%s\n' {{ quote(build_code_sccache_root) }}
    @printf 'CODE_TEMP_ROOT=%s\n' {{ quote(build_code_temp_root) }}
    @printf 'BRANCH=%s\n' "$(git -C {{ quote(build_repo) }} -c core.fsmonitor=false branch --show-current)"
    @if test -z "$(git -C {{ quote(build_repo) }} -c core.fsmonitor=false status --porcelain)"; then echo STATUS=clean; else echo STATUS=dirty; fi
    @printf 'CARGO_TARGET_DIR=%s\n' {{ quote(CARGO_TARGET_DIR) }}
    @printf 'CARGO_BUILD_TARGET_DIR=%s\n' {{ quote(CARGO_BUILD_TARGET_DIR) }}
    @printf 'CARGO_BUILD_BUILD_DIR=%s\n' {{ quote(CARGO_BUILD_BUILD_DIR) }}
    @printf 'RUSTC_WRAPPER=%s\n' {{ quote(RUSTC_WRAPPER) }}
    @printf 'CARGO_BUILD_RUSTC_WRAPPER=%s\n' {{ quote(CARGO_BUILD_RUSTC_WRAPPER) }}
    @printf 'CARGO_INCREMENTAL=%s\n' {{ quote(CARGO_INCREMENTAL) }}
    @printf 'CARGO_BUILD_JOBS=%s\n' {{ quote(env("CARGO_BUILD_JOBS", "")) }}
    @printf 'SCCACHE_DIR=%s\n' {{ quote(SCCACHE_DIR) }}
    @printf 'SCCACHE_CACHE_SIZE=%s\n' {{ quote(SCCACHE_CACHE_SIZE) }}
    @printf 'SCCACHE_BASEDIRS=%s\n' {{ quote(SCCACHE_BASEDIRS) }}
    @printf 'TEMP=%s\n' {{ quote(TEMP) }}
    @printf 'TMP=%s\n' {{ quote(TMP) }}
    @printf 'TMPDIR=%s\n' {{ quote(TMPDIR) }}

# Configure shared Cargo compiler defaults; checkout output slots remain separate.
configure-cargo-host:
    pwsh -NoLogo -NoProfile -File {{ quote(join(build_repo, "scripts/cargo-host.ps1")) }} -BuildRoot {{ quote(build_code_build_root) }} -ConfigureHost

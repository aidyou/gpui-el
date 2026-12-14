#!/usr/bin/env bash

# gpui-el Release Script
# Updates the crate version, commits it, creates a vX.Y.Z tag and pushes both.
# GitHub Actions publishes to crates.io when the tag is pushed.

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

ROOT_MANIFEST="Cargo.toml"
PACKAGE_NAME="gpui-el"
GITHUB_REPO_URL="https://github.com/aidyou/gpui-el"

print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Return the version without a leading "v", or exit on invalid SemVer.
validate_version() {
    local version=${1#v}

    if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.-]+)?$ ]]; then
        print_error "Invalid version format: $version"
        print_error "Expected format: x.y.z or x.y.z-prerelease (e.g., 0.1.0, 0.1.0-beta.1)"
        exit 1
    fi

    echo "$version"
}

# Read a field from the [package] table without matching dependency versions.
get_package_field() {
    awk -v key="$2" '
        /^\[package\]$/ { in_package = 1; next }
        /^\[/ { in_package = 0 }
        in_package && $0 ~ "^[[:space:]]*" key "[[:space:]]*=" {
            sub(/^[^=]*=[[:space:]]*"/, "")
            sub(/".*/, "")
            print
            exit
        }
    ' "$1"
}

get_current_version() {
    get_package_field "$ROOT_MANIFEST" version
}

# Read the root package version recorded in Cargo.lock.
get_lock_version() {
    awk -v package="$PACKAGE_NAME" '
        /^\[\[package\]\]$/ { in_package = 0; next }
        /^name = / { in_package = ($0 == "name = \"" package "\"") }
        in_package && /^version = / {
            sub(/^version = "/, "")
            sub(/".*/, "")
            print
            exit
        }
    ' Cargo.lock
}

update_cargo_toml() {
    local version=$1

    if [[ ! -f "$ROOT_MANIFEST" ]]; then
        print_error "File not found: $ROOT_MANIFEST"
        exit 1
    fi

    if [[ "$OSTYPE" == "darwin"* ]]; then
        sed -i '' "/^\[package\]$/,/^\[/ s/^version[[:space:]]*=[[:space:]]*\"[^\"]*\"/version = \"$version\"/" "$ROOT_MANIFEST"
    else
        sed -i "/^\[package\]$/,/^\[/ s/^version[[:space:]]*=[[:space:]]*\"[^\"]*\"/version = \"$version\"/" "$ROOT_MANIFEST"
    fi

    print_success "Updated version in $ROOT_MANIFEST to $version"
}

verify_version_update() {
    local expected_version=$1
    local actual_name actual_version locked_version

    if [[ ! -f "$ROOT_MANIFEST" ]]; then
        print_error "$ROOT_MANIFEST: missing release manifest"
        exit 1
    fi

    actual_name=$(get_package_field "$ROOT_MANIFEST" name)
    actual_version=$(get_package_field "$ROOT_MANIFEST" version)
    locked_version=""

    if [[ "$actual_name" != "$PACKAGE_NAME" ]]; then
        print_error "$ROOT_MANIFEST: expected package $PACKAGE_NAME, got ${actual_name:-missing}"
        exit 1
    fi

    if [[ "$actual_version" != "$expected_version" ]]; then
        print_error "$ROOT_MANIFEST: expected version $expected_version, got ${actual_version:-missing}"
        exit 1
    fi

    if [[ -f Cargo.lock ]]; then
        locked_version=$(get_lock_version)
    fi

    if [[ "$locked_version" != "$expected_version" ]]; then
        print_error "Cargo.lock ($PACKAGE_NAME): expected $expected_version, got ${locked_version:-missing}"
        exit 1
    fi

    print_success "Version verification passed: $expected_version"
}

ensure_clean_worktree() {
    if [[ -n "$(git status --porcelain --untracked-files=normal)" ]]; then
        print_error "Working tree is not clean. Commit or remove pending changes before releasing."
        git status --short
        exit 1
    fi
}

# Run every release gate on the current commit before changing the version.
run_check() {
    local label=$1
    shift

    print_info "Running $label..."
    if ! "$@"; then
        print_error "$label failed."
        print_error "Release aborted; no version commit, tag, or push was made."
        exit 1
    fi
}

run_checks() {
    run_check "format check" cargo fmt --check
    run_check "Clippy" cargo clippy --all-targets --locked -- -D warnings
    run_check "tests" cargo test --all-targets --locked
    run_check "documentation tests" cargo test --doc --locked
    run_check "example check" cargo check --examples --locked
    run_check "crates.io package dry run" cargo publish --dry-run --locked --registry crates-io
}

commit_version_changes() {
    local version=$1

    print_info "Updating Cargo.lock..."
    cargo metadata --format-version 1 > /dev/null
    verify_version_update "$version"

    if git diff --quiet -- "$ROOT_MANIFEST" Cargo.lock; then
        print_info "No version changes to commit"
        return
    fi

    print_info "Committing version changes..."
    git add -- "$ROOT_MANIFEST" Cargo.lock
    git commit -m "chore: bump version to $version"
    print_success "Committed version changes"
}

# Resolve the GitHub remote explicitly; this repository does not use another code host.
get_target_remote() {
    local remote url

    if git remote get-url github >/dev/null 2>&1; then
        echo "github"
        return
    fi

    if git remote get-url origin >/dev/null 2>&1; then
        remote="origin"
        url=$(git remote get-url "$remote")
        if [[ "$url" == *github.com* ]]; then
            echo "$remote"
            return
        fi
    fi

    for remote in $(git remote); do
        url=$(git remote get-url "$remote" 2>/dev/null || true)
        if [[ "$url" == *github.com* ]]; then
            echo "$remote"
            return
        fi
    done

    print_error "No GitHub remote found. Configure a GitHub remote named 'github' or 'origin'." >&2
    exit 1
}

create_and_push_tag() {
    local version=$1
    local tag="v$version"
    local remote tag_commit head_commit

    remote=$(get_target_remote)
    print_info "Target remote: $remote ($(git remote get-url "$remote"))"

    if git ls-remote --tags "$remote" "refs/tags/$tag" | grep -q .; then
        print_error "Remote tag $tag already exists."
        print_error "Published crate versions cannot be reused. Increment the version instead."
        exit 1
    fi

    if git tag -l | grep -qx "$tag"; then
        print_error "Local tag $tag already exists."
        print_error "Delete it only if it was never pushed: git tag -d $tag"
        exit 1
    fi

    print_info "Pushing version commit to $remote..."
    if ! git push "$remote" HEAD; then
        print_error "Failed to push the version commit to $remote"
        exit 1
    fi
    print_success "Pushed version commit"

    print_info "Creating tag $tag on current HEAD..."
    git tag "$tag" HEAD

    tag_commit=$(git rev-list -n 1 "$tag")
    head_commit=$(git rev-parse HEAD)
    if [[ "$tag_commit" != "$head_commit" ]]; then
        print_error "Tag $tag does not point to current HEAD"
        exit 1
    fi

    print_info "Pushing tag $tag to $remote..."
    if ! git push "$remote" "$tag"; then
        print_error "Failed to push tag $tag"
        print_info "You can retry manually: git push $remote $tag"
        exit 1
    fi
    print_success "Pushed tag $tag"
}

show_usage() {
    echo "Usage: $0 [version]"
    echo ""
    echo "Examples:"
    echo "  $0                 # Interactive mode"
    echo "  $0 0.1.0           # Release version 0.1.0"
    echo "  $0 v0.2.0-beta.1   # Release pre-release version"
    echo ""
    echo "The script will:"
    echo "  1. Verify the current Cargo.toml/Cargo.lock version"
    echo "  2. Run formatting, Clippy, tests, doctests, examples and package dry run"
    echo "  3. Update the crate version and Cargo.lock"
    echo "  4. Commit the version bump when needed"
    echo "  5. Push the current branch and tag v{version} to GitHub"
    echo ""
    echo "Any failed check aborts the release before a version commit or tag is created."
}

main() {
    local script_dir repo_root version current_version

    script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
    repo_root=$(git -C "$script_dir" rev-parse --show-toplevel 2>/dev/null || true)

    if [[ -z "$repo_root" ]]; then
        print_error "Not a Git repository"
        exit 1
    fi
    cd "$repo_root"

    if [[ ! -f "$ROOT_MANIFEST" ]]; then
        print_error "Please run this script from the gpui-el project root"
        exit 1
    fi

    if [[ $# -eq 1 && ( "$1" == "-h" || "$1" == "--help" ) ]]; then
        show_usage
        exit 0
    fi

    if [[ $# -gt 1 ]]; then
        print_error "Too many arguments"
        show_usage
        exit 1
    fi

    print_info "gpui-el Release Script"
    print_info "======================"

    ensure_clean_worktree

    current_version=$(get_current_version)
    if [[ -z "$current_version" ]]; then
        print_error "Could not read the package version from $ROOT_MANIFEST"
        exit 1
    fi

    if [[ $# -eq 0 ]]; then
        print_info "Current version: $current_version"
        echo -n "Enter new version (e.g., 0.1.0 or 0.2.0-beta.1): "
        read -r version
        if [[ -z "$version" ]]; then
            print_error "Version cannot be empty"
            exit 1
        fi
    else
        version=$1
    fi

    verify_version_update "$current_version"
    version=$(validate_version "$version")

    echo ""
    print_info "Release Summary:"
    print_info "  Current version: $current_version"
    print_info "  New version: $version"
    print_info "  Tag: v$version"
    print_info "  GitHub: $GITHUB_REPO_URL"
    echo ""

    read -p "Do you want to proceed with the release? (y/N): " -n 1 -r
    echo
    if [[ ! "$REPLY" =~ ^[Yy]$ ]]; then
        print_info "Release cancelled."
        exit 0
    fi

    print_info "Starting release process..."
    run_checks
    update_cargo_toml "$version"
    commit_version_changes "$version"
    create_and_push_tag "$version"

    echo ""
    print_success "Release $version completed."
    print_info "GitHub Actions will publish the crate after the tag push."
    print_info "Check progress at: $GITHUB_REPO_URL/actions"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    main "$@"
fi

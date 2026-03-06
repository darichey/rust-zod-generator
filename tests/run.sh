#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
CASES_DIR="$SCRIPT_DIR/cases"
BINARY="$PROJECT_ROOT/target/debug/rust-zod-generator"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
NC='\033[0m' # No Color

# Parse flags
UPDATE=false
for arg in "$@"; do
    case $arg in
        -u|--update)
            UPDATE=true
            ;;
    esac
done

# Build the generator first
echo "Building generator..."
cargo build --quiet

if [[ ! -x "$BINARY" ]]; then
    echo -e "${RED}Error: Binary not found at $BINARY${NC}"
    exit 1
fi

passed=0
failed=0
updated=0
total=0

# Find all .rs test files
for rs_file in "$CASES_DIR"/*.rs; do
    [[ -f "$rs_file" ]] || continue

    total=$((total + 1))
    base="${rs_file%.rs}"
    name="$(basename "$base")"
    ts_file="${base}.ts"

    # Run generator and capture output
    actual=$("$BINARY" "$rs_file" 2>&1) || {
        echo -e "${RED}FAIL${NC} $name (generator error)"
        echo "  Error: $actual"
        failed=$((failed + 1))
        continue
    }

    # Update mode: write actual output to expected file
    if [[ "$UPDATE" == true ]]; then
        echo "$actual" > "$ts_file"
        echo -e "${YELLOW}UPDATE${NC} $name"
        updated=$((updated + 1))
        continue
    fi

    # Check mode: compare against expected
    if [[ ! -f "$ts_file" ]]; then
        echo -e "${YELLOW}SKIP${NC} $name (no expected .ts file, run with -u to create)"
        continue
    fi

    expected=$(cat "$ts_file")

    if [[ "$actual" == "$expected" ]]; then
        echo -e "${GREEN}PASS${NC} $name"
        passed=$((passed + 1))
    else
        echo -e "${RED}FAIL${NC} $name"
        echo "  Expected:"
        echo "$expected" | sed 's/^/    /'
        echo "  Actual:"
        echo "$actual" | sed 's/^/    /'
        failed=$((failed + 1))
    fi
done

echo ""
if [[ "$UPDATE" == true ]]; then
    echo "Updated $updated snapshots"
else
    echo "Results: $passed passed, $failed failed, $total total"
    if [[ $failed -gt 0 ]]; then
        exit 1
    fi
fi

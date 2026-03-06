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

# Build the generator first
echo "Building generator..."
cargo build --quiet

if [[ ! -x "$BINARY" ]]; then
    echo -e "${RED}Error: Binary not found at $BINARY${NC}"
    exit 1
fi

passed=0
failed=0
total=0

# Find all .rs test files
for rs_file in "$CASES_DIR"/*.rs; do
    [[ -f "$rs_file" ]] || continue

    total=$((total + 1))
    base="${rs_file%.rs}"
    name="$(basename "$base")"
    ts_file="${base}.ts"

    if [[ ! -f "$ts_file" ]]; then
        echo -e "${YELLOW}SKIP${NC} $name (no expected .ts file)"
        continue
    fi

    # Run generator and capture output
    actual=$("$BINARY" "$rs_file" 2>&1) || {
        echo -e "${RED}FAIL${NC} $name (generator error)"
        echo "  Error: $actual"
        failed=$((failed + 1))
        continue
    }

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
echo "Results: $passed passed, $failed failed, $total total"

if [[ $failed -gt 0 ]]; then
    exit 1
fi

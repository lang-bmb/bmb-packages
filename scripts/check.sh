#!/usr/bin/env bash
# Checks every package under packages/ (or the packages named as arguments)
# with gotgan, the package manager:
#   gotgan check   normal form and checks of the units and the test units;
#   gotgan verify --no-cache
#                  a full proof of the package and the packages it depends on,
#                  taking nothing from an earlier run, with no escape hatch,
#                  no trusted definition, no unproved termination, and
#                  deps.std and deps.packages exactly what the package's
#                  units use;
#                  A function with no `ensures` is named, and ORIGIN.md says
#                  why it has none;
#   gotgan test    the test suites of package.json, run through their drivers;
#   gotgan compat  with the edition on $BASE (default: origin/main), when it has another one: a version
#                  that a package asking for the old one would take must be compatible with it.
# A named package brings the packages that depend on it, which a change of it can break.
# gotgan is $GOTGAN (default: `gotgan` on PATH) and the compiler $BMB (default:
# `bmb` on PATH; gotgan reads it too). Exits non-zero if any command fails for
# any package. The commands run one after another, never two proofs at once.
set -u

root=$(cd "$(dirname "$0")/.." && pwd)
export BMB=${BMB:-bmb}
gotgan=${GOTGAN:-gotgan}
if ! command -v "$BMB" > /dev/null 2>&1; then
    echo "check: compiler not found: $BMB (set BMB)" >&2
    exit 2
fi
if ! command -v "$gotgan" > /dev/null 2>&1; then
    echo "check: gotgan not found: $gotgan (set GOTGAN). To build it, in the gotgan" >&2
    echo "repository: \$BMB build src/*.bmb -o gotgan (see its README.md)" >&2
    exit 2
fi

if [ $# -gt 0 ]; then
    mapfile -t packages < <(python3 - "$root" "$@" <<'PY'
import json, pathlib, sys

root, named = pathlib.Path(sys.argv[1]) / 'packages', sys.argv[2:]
uses = {f.parent.name: json.loads(f.read_text(encoding='utf-8')).get('deps', {}).get('packages', {}) for f in sorted(root.glob('*/package.json'))}
for n in named:
    named += [d for d in uses if n in uses[d] and d not in named]
print('\n'.join(named))
PY
    )
    [ ${#packages[@]} -ge $# ] || exit 2
else
    packages=()
    for d in "$root"/packages/*/; do
        packages+=("$(basename "$d")")
    done
fi

summary_py=$(cat <<'PY'
import json, re, sys
name, command, origin = sys.argv[1], sys.argv[2], sys.argv[3]
silent = 0
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    try:
        row = json.loads(line)
    except ValueError:
        print(line, file=sys.stderr)
        continue
    if "code" in row:
        print(line, file=sys.stderr)
    elif row.get("command") != command:
        continue
    elif "file" in row:
        print(f"{name}: FAIL {row['file']}:{row['line']}: {row['args']}: expected {row['expected']}, "
              f"got {row['got']} (exit {row['status']}) {row['stderr']}", file=sys.stderr)
    elif command == "check":
        print(f"{name}: check: {row['units']} unit(s), {row['test_units']} test unit(s), "
              f"fmt {json.dumps(row['fmt'])}, check {json.dumps(row['check'])}")
    elif command == "verify":
        if row['std']:
            std = f"{row['std_defs']} of std::{', std::'.join(row['std'])}"
        elif row['std_defs']:
            std = f"{row['std_defs']} of std through the packages"
        else:
            std = "no std unit"
        pkgs = f"{row['dep_defs']} of {', '.join(row['packages'])}" if row['packages'] else "no package"
        print(f"{name}: verify: {row['defs']} definitions proved (and {pkgs}; {std}), "
              f"{row['obligations']} obligations, rlimit {row['rlimit']} "
              f"(largest query {row['rlimit_max']}); unproved {row['unproved']}, escapes {row['escapes']}, "
              f"trusted {row['trusted']}, termination unproved {row['termination_unproved']}")
        # A function with no `ensures` promises its caller nothing, and no other number here shows it.
        none = row.get('no_ensures', [])
        if none:
            print(f"{name}: verify: no ensures: {', '.join(none)}")
        lines = [x for x in open(origin, encoding='utf-8') if 'contract' in x] if none else []
        for d in none:
            f = d.split('::')[-1]
            if not any(re.search(rf"`(\w+::)*{f}`", x) for x in lines):
                print(f"{name}: FAIL {d} has no ensures and ORIGIN.md does not say why", file=sys.stderr)
                silent = 1
    elif command == "test":
        print(f"{name}: test {row.get('suite')}: built {json.dumps(row.get('built'))}, "
              f"{row.get('passed')} passed, {row.get('failed')} failed")
sys.exit(silent)
PY
)

# The summary of gotgan's JSON rows on standard input: one line per command,
# and the failing cases and the diagnostics in full on standard error.
summary() {
    python3 -c "$summary_py" "$1" "$2" "$3"
}

base=${BASE:-origin/main}
old=$(mktemp -d)
trap 'rm -rf "$old"' EXIT
git -C "$root" archive "$base" packages 2> /dev/null | tar -x -C "$old" 2> /dev/null

# A version that takes the place of the one on the base keeps its promises.
edition() {
    local name=$1 out
    [ -d "$old/packages/$name" ] || return 0
    # No package can depend on a program, so its editions promise nothing to one.
    python3 -c 'import json, sys; sys.exit(not json.load(open(sys.argv[1], encoding="utf-8")).get("bin"))' "$root/packages/$name/package.json" && return 0
    [ "$(git -C "$root" rev-parse -q --verify "$base:packages/$name/src")" = "$(cd "$root" && git rev-parse -q --verify "HEAD:packages/$name/src")" ] \
        && git -C "$root" diff --quiet HEAD -- "packages/$name" && return 0
    out=$("$gotgan" compat "$old/packages/$name" "$root/packages/$name" | tail -1)
    if ! printf '%s\n' "$out" | python3 -c '
import json, sys

r = json.loads(sys.stdin.read())
fits = r["ok"] or not r["in_range"]
print("{}: compat: {} to {}, in range {}, removed {}, weakened {}, undecided {}{}".format(r["package"], r["old"], r["new"], r["in_range"], r["removed"], r["weakened"], r["undecided"], "" if fits else ": raise the version"))
sys.exit(not fits)'; then
        return 1
    fi
}

failed=0
for name in "${packages[@]}"; do
    dir="$root/packages/$name"
    ok=1
    for command in check verify test; do
        flags=()
        [ "$command" = verify ] && flags=(--no-cache)
        out=$("$gotgan" --package "$dir" "$command" ${flags[@]+"${flags[@]}"})
        code=$?
        printf '%s\n' "$out" | summary "$name" "$command" "$dir/ORIGIN.md" || ok=0
        if [ $code -ne 0 ]; then
            echo "$name: gotgan $command failed (exit $code)" >&2
            ok=0
        fi
    done
    edition "$name" || ok=0
    if [ $ok -eq 1 ]; then
        echo "$name: ok"
    else
        echo "$name: FAILED"
        failed=1
    fi
done
exit $failed

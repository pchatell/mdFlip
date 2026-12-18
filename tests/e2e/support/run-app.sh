#!/usr/bin/env bash
# Launched by tauri-driver (through WebKitWebDriver) instead of the app, so
# that the steps can observe what WebDriver cannot: the app's stderr and its
# exit code. Files land in target/e2e-run/, next to the app binary's target/.
set -u
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
app="${MDFLIP_APP:-$root/target/release/mdflip}"
run="$root/target/e2e-run"
mkdir -p "$run"
rm -f "$run/exit-code" "$run/stderr"

"$app" "$@" 2>"$run/stderr" &
child=$!
echo "$child" >"$run/pid"
# Forward a stop request (end of a WebDriver session) to the app.
trap 'kill -TERM "$child" 2>/dev/null' TERM INT
wait "$child"
code=$?
# `wait` returns early when a trap fires: wait again for the real exit code.
if kill -0 "$child" 2>/dev/null; then
  wait "$child"
  code=$?
fi
echo "$code" >"$run/exit-code"
exit "$code"

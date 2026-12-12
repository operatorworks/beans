#!/bin/sh
# Check that a bn binary initializes a hub and serves the complete embedded UI.
#
# Usage: serve-check.sh <path-to-bn>
set -eu

work=
pid=

fail() {
  printf 'serve-check.sh: %s\n' "$1" >&2
  exit 1
}

cleanup() {
  if [ -n "$pid" ]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
  if [ -n "$work" ]; then
    rm -rf "$work"
  fi
}

main() {
  [ $# -eq 1 ] || fail "usage: serve-check.sh <path-to-bn>"
  case $1 in
    /*) bn=$1 ;;
    *) bn=$PWD/$1 ;;
  esac
  [ -x "$bn" ] || fail "$bn is not executable"
  command -v curl >/dev/null 2>&1 || fail "curl is required"
  command -v git >/dev/null 2>&1 || fail "git is required"

  trap cleanup EXIT
  trap 'exit 1' INT TERM HUP
  work=$(mktemp -d)

  umask 077
  mkdir "$work/home"
  # Pass a clean environment to both Git and bn, including the background listener.
  set -- env -i "PATH=$PATH" "HOME=$work/home" "BEANS_HOME=$work/beans" \
    GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_ALLOW_PROTOCOL=file \
    GIT_TERMINAL_PROMPT=0 BN_NO_UPDATE_CHECK=1 GIT_AUTHOR_NAME=serve-check \
    GIT_AUTHOR_EMAIL=serve-check@example.invalid GIT_COMMITTER_NAME=serve-check \
    GIT_COMMITTER_EMAIL=serve-check@example.invalid

  "$@" git init --quiet --bare --initial-branch=main "$work/remote.git"
  "$@" git init --quiet --initial-branch=main "$work/seed"
  printf 'base\n' >"$work/seed/data.txt"
  "$@" git -C "$work/seed" add -A
  "$@" git -C "$work/seed" commit --quiet -m seed
  "$@" git -C "$work/seed" push --quiet "$work/remote.git" main

  cd "$work"
  "$@" "$bn" init "$work/remote.git" >/dev/null || fail "bn init failed"

  # Port 0 lets the kernel choose; bn prints the bound address on stderr.
  "$@" "$bn" serve --port 0 --launch-url-file "$work/launch" 2>"$work/serve.log" &
  pid=$!
  ready=false
  deadline=$(( $(date +%s) + 20 ))
  while [ "$(date +%s)" -lt "$deadline" ]; do
    url=$(sed -n 's/^Serving //p' "$work/serve.log")
    if [ -n "$url" ] && [ -s "$work/launch" ]; then
      sed -n 's/^.*#bn-token=\([0-9a-f]\{64\}\)$/X-Bn-Token: \1/p' "$work/launch" >"$work/header"
      left=$(( deadline - $(date +%s) ))
      [ "$left" -gt 0 ] || break
      if curl -q --noproxy '*' -fsS --max-time "$left" -H "@$work/header" "$url/api/health" >/dev/null; then
        ready=true
        break
      fi
    fi
    kill -0 "$pid" 2>/dev/null || fail "bn serve exited"
    [ "$(date +%s)" -lt "$deadline" ] && sleep 1
  done

  [ "$ready" = true ] || fail "bn serve did not answer within 20 seconds"
  body=$(curl -q --noproxy '*' -fsS --max-time 3 "$url/") || fail "could not fetch UI shell"
  case $body in
    *"The UI has not been built into this binary"*)
      fail "the binary embeds the placeholder UI, not the built app"
      ;;
  esac
  module=$(printf '%s\n' "$body" | sed -n 's@.*<script[^>]*type="module"[^>]*src="\(/assets/[a-zA-Z0-9_.-]*\.js\)".*@\1@p')
  [ -n "$module" ] || fail "UI shell has no embedded application module"
  mime=$(curl -q --noproxy '*' -fsS --max-time 3 -o "$work/module.js" -w '%{content_type}' "$url$module") || fail "UI module is missing"
  case "$mime" in
    text/javascript*) [ -s "$work/module.js" ] || fail "UI module is empty" ;;
    *) fail "unexpected UI module media type" ;;
  esac
  styles=$(printf '%s\n' "$body" | sed -n 's@.*<link[^>]*rel="stylesheet"[^>]*href="\(/assets/[a-zA-Z0-9_.-]*\.css\)".*@\1@p')
  [ -n "$styles" ] || fail "UI shell has no embedded stylesheet"
  for style in $styles; do
    mime=$(curl -q --noproxy '*' -fsS --max-time 3 -o "$work/style.css" -w '%{content_type}' "$url$style") || fail "UI stylesheet is missing"
    case "$mime" in
      text/css*) [ -s "$work/style.css" ] || fail "UI stylesheet is empty" ;;
      *) fail "unexpected UI stylesheet media type" ;;
    esac
  done
  printf 'serve-check.sh: %s serves the embedded UI\n' "$bn"
}

main "$@"

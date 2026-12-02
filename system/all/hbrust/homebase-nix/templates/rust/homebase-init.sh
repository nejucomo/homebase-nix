#!/usr/bin/env bash

set -efuo pipefail

function hooks-init
{
  [ $# -eq 0 ] || fail "unexpect args: ${a[*]}"

  set -x
  rm "$0"
  pwd
  jj git init
  jj commit -m 'initial template'
  
  describe-script-outcome 'ambient cargo build' \
    'cargo build && cargo test && cargo doc'

  jj new
  
  describe-script-outcome 'nix build' \
    'nix build -L'

  jj new 'root()+' '@'
  jj bookmark set 'hacknow-initialization' -r '@'
  jj commit -m 'merge init script steps'
  jj log -r '::' --summary
}

function describe-script-outcome
{
  local -
  set +x

  [ $# -eq 2 ] || fail "$FUNC_NAME expected 2 args, found: $@"

  local msgfile="$(mktemp '.jj/commit-msg.XXX')"

  (
    echo "$1"
    set -efuxo pipefail
    eval "$2"
  ) 2>&1 | tee "$msgfile"

  cat "$msgfile" | jj describe --stdin
  rm "$msgfile"
}

function fail
{
  echo "$*"
  exit 1
}

hooks-init "$@"

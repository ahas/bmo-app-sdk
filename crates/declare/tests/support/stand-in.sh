#!/bin/sh
# Stands in for a command a generated script calls: it records the call and succeeds. A home holding
# `old-host` has a tool host that knows no `extension` noun.
echo "${0##*/} $*" >>"$STAND_IN_CALLS"
# What a request is handed on standard input is kept apart from its command line.
if [ "${0##*/}" = curl ]; then cat >>"$STAND_IN_CALLS.input"; fi
if [ "${0##*/} $*" = "bmo-pocket extension --help" ] && [ -e "$HOME/old-host" ]; then
  exit 2
fi

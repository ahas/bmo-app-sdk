#!/bin/sh
# Stands in for a command a generated script calls: it records the call and succeeds. A home holding
# `old-host` has a tool host that knows no `extension` noun.
echo "${0##*/} $*" >>"$STAND_IN_CALLS"
if [ "${0##*/} $*" = "bmo-pocket extension --help" ] && [ -e "$HOME/old-host" ]; then
  exit 2
fi

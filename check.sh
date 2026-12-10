#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# rhc8-9105

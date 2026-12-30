#!/bin/sh
# @raycast.schemaVersion 1
# @raycast.title Zen: Work
# @raycast.description Open the Work profile, optionally with URLs
# @raycast.packageName Zen
# @raycast.mode silent
# @raycast.icon zen.png
# @raycast.argument1 { "type": "text", "placeholder": "URLs", "optional": true }
#
# One Raycast script command for one Zen profile. Put it in a folder you've
# added under Raycast's Settings > Extensions > Script Commands, once per
# profile, and change the title and the profile name. To write one per profile
# automatically, see zen-raycast-sync.zsh.
#
# The icon is zen.png in the same folder as this script (Raycast reads icon
# paths relative to the script, and needs a PNG or JPEG, not an SVG). For a
# different icon per profile, point the raycast.icon line above at another
# image.
#
# Raycast passes the whole URL field as one argument, even when it's empty.
# Leaving $1 unquoted splits it on spaces, so you can type several URLs, and an
# empty field becomes no arguments at all. set -f stops the shell treating
# ? and * in URLs as filename patterns.
#
# Raycast doesn't use your shell's PATH, so call zendo by its absolute path.
# Run `which zendo` to find yours (e.g. homebrew: /opt/homebrew/bin/zendo).

set -f
exec "$HOME/.cargo/bin/zendo" -p "Work" $1

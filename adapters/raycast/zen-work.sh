#!/bin/sh
# @raycast.schemaVersion 1
# @raycast.title Zen: Work
# @raycast.description Open the Work profile, optionally with a URL
# @raycast.packageName Zen
# @raycast.mode silent
# @raycast.icon zen.png
# @raycast.argument1 { "type": "text", "placeholder": "URL", "optional": true }
#
# One Raycast script command for one Zen profile. Put it in a folder you've
# added under Raycast's Settings > Extensions > Script Commands, once per
# profile, and change the title and the profile name. To write one per profile
# automatically, see zen-raycast-sync.zsh.
#
# The icon is zen.png in the same folder as this script (Raycast reads icon
# paths relative to the script). For a different icon per profile, point the
# raycast.icon line above at another image.
#
# Raycast passes the URL field even when you leave it empty, and zendo rejects
# an empty URL, so ${1:+"$1"} passes it on only when there is one.
#
# Raycast doesn't use your shell's PATH, so call zendo by its absolute path.

exec "$HOME/.cargo/bin/zendo" -p "Work" ${1:+"$1"}

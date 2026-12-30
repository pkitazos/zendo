#!/bin/sh
# @tuna.name Zen: Work
# @tuna.subtitle Open the Work profile, optionally with a URL
# @tuna.input arguments
# @tuna.icon bundle-id:app.zen-browser.zen
#
# One Tuna entry for one Zen profile. Copy it into ~/Library/Scripts, once per
# profile, and change the name. To write one per profile automatically, see
# zen-tuna-sync.zsh.
#
# Here we're just reusing Zen's icon. For a different icon per profile, point the tuna.icon
# line above at an image instead, for example file:~/Pictures/zen-work.png.
#
# Tuna may not inherit your PATH, so call zendo by its absolute path.
# Run `which zendo` to find yours (e.g. homebrew: /opt/homebrew/bin/zendo).

exec "$HOME/.cargo/bin/zendo" -p "Work" "$@"

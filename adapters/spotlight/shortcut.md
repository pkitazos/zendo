### Spotlight

1. In Shortcuts, go to Settings → Advanced and turn on "Allow Running Scripts".
2. Make a new shortcut named something like `Zen: Work` with one "Run Shell Script" action:

   ```sh
   "$HOME/.cargo/bin/zendo" -p "Work"
   ```
   Use the path `which zendo` prints if yours is different (e.g. homebrew: `/opt/homebrew/bin/zendo`).

3. Search for the shortcut's name in Spotlight. It opens the profile, or brings it to the front if it's already running. Passing URLs this way isn't supported for now.

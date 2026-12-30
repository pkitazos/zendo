# Zendo

A tiny CLI for opening and switching between [Zen browser](https://zen-browser.app) profiles, made to be plugged into the launcher you already use.

- open a profile, or switch to it if it's already running (on Linux that opens a new window)
- send links straight to the profile you want
- list your profiles and see which are running

## installation

```sh
cargo install zendo
# or
brew install pkitazos/tap/zendo
# or
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/pkitazos/zendo/releases/latest/download/zendo-installer.sh | sh
```

It works on macOS and Linux (see [platforms](#platforms)).

## examples

```sh
zendo                                                 # open the default profile
zendo -p work                                         # open the "work" profile
zendo -p work https://github.com                      # open a URL in the "work" profile
zendo -p work https://github.com https://example.com  # open several URLs
zendo --dry-run -p work                               # show what would run, without running it
zendo list                                            # show your profiles, the default, and which are running
```

URLs need a scheme, so for example `github.com` on its own won't work.

You can also of course just run `--help` to see more details.

## opening a profile

- if the profile is not running, Zen starts with that profile and any URLs open in the new window
- if the profile is running and you pass in URLs, they are given to the running instance

and in both cases Zen's own link routing then takes over within a profile.

- if the profile is running and you pass in no URLs,
    - on macOS the window comes to the front
    - on linux a new window opens for that profile. GNOME does raise it, but ymmv. I think focusing is probably your WM's responsibility on Linux, and I haven't figured out a nice way to do it more generically.

if the window is minimised on macOS, it stays minimised (zendo still exits successfully). Un-minimising it would potentially require messing around with some accessibility settings.

## listing profiles

when the output is printed to the terminal, you get additional info

```console
$ zendo list
personal   default
work       running
uni
```

when it's piped, it's just the bare names

```console
$ zendo list | cat
personal
work
uni
```

to see all info use the --json flag

```console
$ zendo list --json
[
  {
    "name": "personal",
    "path": "/home/you/.config/zen/abc123.personal",
    "default": true,
    "running": false,
    "pid": null
  },
  {
    "name": "work",
    "path": "/home/you/.config/zen/def456.work",
    "default": false,
    "running": true,
    "pid": 4242
  },
  {
    "name": "uni",
    "path": "/home/you/.config/zen/ghi789.uni",
    "default": false,
    "running": false,
    "pid": null
  }
]
```

## why

The main thing I miss in Zen coming from Arc is the ability to switch between profiles easily within the same window. Directly solving that would probably require a much bigger change to upstream Firefox, so that's probably not happening any time soon.

In the meantime, I want my launcher to open and switch to the profile of my choice. Doing it by hand was always tedious: I'd end up in `about:profiles`, because running the Zen app would just open the default profile (or the last opened one?).

Sometimes the "new" profile picker would open instead, but that's an added step I don't want when I already know which profile I'm after. It also gets bypassed when opening an external link. I wanted to hand a link to the right profile and let Zen's own link routing take over from there.

So zendo is very minimal on purpose. It's not a separate app that takes over managing your profiles, just a tiny lil utility you can plug into your existing setup. I use Tuna as my Mac launcher and fuzzel on Linux, and there are examples for those and a few others in [adapters](#adapters).

## adapters

The main way you probably should use zendo is by building a small "adapter" script and hooking that into your launcher or your DE config or something. I've made and tested _some_ adapters as examples (you can see them [here](https://github.com/pkitazos/zendo/tree/main/adapters)) but they're just meant to be examples and you can build whatever you want around them.

- fuzzel (Linux): pick a profile, optionally with a URL
- xdg (Linux): sends links clicked in other apps through the fuzzel picker (see [setting up Zen](#setting-up-zen))
- Tuna (macOS): one entry per profile and a generator that re-writes them for you
- Raycast (macOS): also one entry per profile and a generator, and you can type several URLs separated by spaces
- Spotlight (macOS): no script to download, just a shortcut (see [here](https://github.com/pkitazos/zendo/tree/main/adapters/spotlight/shortcut.md))

In your adapter scripts you probably ought to call zendo by its full path, because launchers (at least the ones I tested) don't use your shell's `PATH`. Run `which zendo` to find it: it's usually `~/.cargo/bin/zendo` if you used cargo or the install script, and `/opt/homebrew/bin/zendo` if you used Homebrew.

If you use Alfred or sway or something else, you would probably need to write your own adapter. In which case you're more than welcome to open a PR and share with others who might have a similar setup.

## platforms

I use zendo every day on:

- macOS
- Fedora, with Zen from Flathub

I also tested it in throwaway containers with a few other ways of installing Zen on Linux (Zen 1.27.1b):

| install                 | works out of the box?                                                    |
| ----------------------- | ------------------------------------------------------------------------ |
| AUR (`zen-browser-bin`) | yes                                                                      |
| official tarball script | yes                                                                      |
| AppImage                | needs `ZEN_CMD` and `ZEN_PROFILES_DIR` (see [finding Zen](#finding-zen)) |

## finding Zen

On macOS it looks for an app bundle in `/Applications/Zen.app` and then `~/Applications/Zen.app`, and reads `profiles.ini` from `~/Library/Application Support/zen`.

On Linux it looks for a native install on your `PATH` first (`zen` or `zen-browser`), then for the Flatpak. For a native install it reads `profiles.ini` from `~/.zen` or, failing that, `~/.config/zen`. For the Flatpak it reads it from `~/.var/app/app.zen_browser.zen/.zen`.

If zendo can't find your install, for example an AppImage (which usually isn't on your `PATH`), you need to point it in the right direction:

```sh
export ZEN_CMD="$HOME/Applications/zen.AppImage"
export ZEN_PROFILES_DIR="$HOME/.config/zen"
```

You always have to set both together.

Putting those `export`s in your `.zshrc` or `.bashrc` only helps when you run zendo from a terminal. Launchers, keyboard shortcuts and `.desktop` files don't read your shell config, so zendo never sees the variables and can't find Zen.

For a one-off command, like a GNOME custom shortcut or a launcher entry, you can put the variables in front with `env`. These don't go through a shell, so `$HOME` and `~` won't work and you need to write out the full paths:

```sh
env ZEN_CMD=/home/you/Applications/zen.AppImage ZEN_PROFILES_DIR=/home/you/.config/zen /home/you/.cargo/bin/zendo -p work
```

If you need it in more than one place, a small wrapper script is probably the best:

```sh
#!/bin/sh
# ~/.local/bin/zen-work
export ZEN_CMD="$HOME/Applications/zen.AppImage"
export ZEN_PROFILES_DIR="$HOME/.config/zen"
exec "$HOME/.cargo/bin/zendo" -p work "$@"
```

`"$@"` passes along any URLs the launcher hands over. Use the full path to zendo here too (yours might be different, check with `which zendo`), because launchers often don't have the full `PATH` that your shell does.

## setting up Zen

If you use the xdg handler on Linux, turn off Zen's default-browser check, otherwise Zen will take the http/https handler back.

If you want links opened directly in the same window, you need to turn off "Links from other apps open in Little Zen" in each profile.

You need to have launched Zen at least once. zendo won't create or modify the `profiles.ini` file.

I don't use or have a windows machine, so no support for windows I'm afraid.

## exit codes

| code | meaning                                                                                                 |
| ---- | ------------------------------------------------------------------------------------------------------- |
| 0    | success                                                                                                 |
| 1    | something unexpected went wrong (file read errors, couldn't launch Zen)                                 |
| 2    | bad input: unknown profile, no default profile, invalid `ZEN_CMD`, or only one of the two variables set |
| 3    | Zen not found, or found but never run                                                                   |
| 4    | profile is running but `zendo` couldn't hand over the URLs (or, on macOS, focus the window)             |

## name

Read it as "Zendō" or "Zen, do". I like both.

## license

[MIT](https://github.com/pkitazos/zendo/blob/main/LICENSE)

zendo is not affiliated with or endorsed by Zen

## AI Usage

Labels follow the [0rwx framework](https://www.namtao.com/0rwx/).

- **Core tool: `AI:r`.** I wrote all the Rust code by hand. I used Claude for research (like finding the right library for focusing windows on macOS) and to talk through certain design decisions.
- **Adapter scripts (`adapters/`): `AI:w`.** These were generated by Claude under my direction. I read and tested them, and rewrote the parts I thought were confusing or bad. They're included as examples and aren't part of the core tool, so I didn't think it was necessary to hand-code them.

If that's a deal breaker, then I'm sorry.

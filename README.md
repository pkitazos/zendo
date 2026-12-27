# Zendo

It's a tiny cli tool for focusing and running zen profiles. There are two main operations you can perform. You can list your existing profiles and see which are running and which is set as your default with `zendo list` and you can open a profile with `zendo --profile`.

That's basically it, it's very minimal on purpose because I think you should just plug this into your existing launcher or config.

The main thing I miss in Zen coming from Arc is the ability to switch between profiles easily within the same window. Directly solving that issue would probably require a much bigger change to upstream Firefox, so that's probably not happening any time soon.

In the meantime, I want to try and have my launcher handle opening and switching to the profile of my choice. Opening the profile I wanted was also always so tedious. Maybe there's a better way but I would always end up having to go to `about:profiles` to launch the other profile and running the Zen app would just open in the default profile (or the last opened profile?).

Sometimes the "new" profile picker would open instead but that is also very ugly. There is a project that adds a nicer looking little native app for selecting a profile, not unlike the profile picker some other browsers have like Chrome and Firefox, but that's an added step I don't always want to deal with if I know exactly what profile I want to go into and it also either doesn't get respected or gets bypassed when opening an external link.

What I wanted is a way to also be able to handover a link that I want opened to the right profile and let the in-profile link routing take over from there.

The tool as is currently does almost everything I want on my two machines:

- mac
- fedora (installed via flathub)

but I also tested this using distrobox with a couple more configurations see [platforms](#platforms)

## examples

```sh
zendo                               # opens the default profile
zendo -p work                       # opens the "work" profile
zendo --dry-run -p work             # shows what would run without running it

# opens the provided url in the "work" profile
zendo -p work https://github.com
# also works with multiple urls
zendo -p work https://github.com https://example.com
# URLs need a scheme, so github.com wouldn't work

# shows your profiles, the default, and which are running
zendo list
```

You can also of course just run `--help` to see more details.

```
Open Zen browser profiles, and URLs in a chosen profile, from any launcher

Usage: zendo [OPTIONS] [URL]...
       zendo <COMMAND>

Commands:
  list  Lists available profiles and marks the default and any that are running
  help  Print this message or the help of the given subcommand(s)

Arguments:
  [URL]...  URLs to open (optional)

Options:
  -p, --profile <NAME>  Profile to open (default: the profile Zen marks as default) [alias: -P]
      --dry-run         Print the actions and argv that would run, without running them
  -v, --verbose         Print diagnostics to stderr
  -h, --help            Print help
  -V, --version         Print version

Environment variables:
  ZEN_CMD           Command that launches Zen, e.g. "flatpak run app.zen_browser.zen"
  ZEN_PROFILES_DIR  Directory containing Zen's profiles.ini

Set both to skip install detection; setting only one is an error.
```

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

## philosophy

This is not a separate app that takes over managing profiles, it's just a small utility that you can hopefully plug into your existing setup. I use Tuna as my Mac launcher and fuzzel as my linux launcher and there are examples for how you would wire `zendo` with those (plus a couple others I could think of) in [adapters](#adapters).


## adapters

The main way you probably should use zendo is by building a small "adapter" script and hooking that into your launcher or your DE config or something. I've made and tested _some_ adapters as examples (you can see them [here](https://github.com/pkitazos/zendo/tree/main/adapters)) but they're just meant to be examples and you can build whatever you want around them.

- fuzzel (Linux): pick a profile, optionally with a URL
- xdg (Linux): sends links clicked in other apps through the fuzzel picker (see [setting up Zen](#setting-up-zen))
- Tuna (macOS): one entry per profile and a generator that re-writes them for you
- Raycast (macOS): the same pair, and you can type several URLs separated by spaces
- Spotlight (macOS): no script to download, just a shortcut (see [here](https://github.com/pkitazos/zendo/tree/main/adapters/spotlight/shortcut.md))

In your adapter scripts you probably ought to call zendo by its full path, because launchers (at least the ones I tested) don't use your shell's `PATH` (see [finding Zen](#finding-zen)).

If you use Alfred or sway or something else, you would probably need to write your own adapter. In which case you're more than welcome to open a PR and share with others who might have a similar setup.


## installation

```sh
cargo install zendo
# or
brew install pkitazos/tap/zendo
```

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

For a one-off command, like a GNOME custom shortcut or a launcher entry, you can put the variables in front with `env`:

```sh
env ZEN_CMD="$HOME/Applications/zen.AppImage" ZEN_PROFILES_DIR="$HOME/.config/zen" zendo -p work
```

If you need it in more than one place, a small wrapper script is probably the best:

```sh
#!/bin/sh
# ~/.local/bin/zen-work
export ZEN_CMD="$HOME/Applications/zen.AppImage"
export ZEN_PROFILES_DIR="$HOME/.config/zen"
exec "$HOME/.cargo/bin/zendo" -p work "$@"
```

`"$@"` passes along any URLs the launcher hands over. Use the full path to zendo here, because launchers often don't have the full `PATH` that your shell does.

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

Read as "Zendō" or "Zen, do" I like both.

## license

[MIT](https://github.com/pkitazos/zendo/blob/main/LICENSE)

zendo is not affiliated with or endorsed by Zen

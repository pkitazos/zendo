# Zendo

It's a tiny cli tool for focusing and running zen profiles. There are two main operations you can perform. You can list your existing profiles and see which are running and which is set as your default with `zendo list` and you can open a profile with `zendo --profile`.

That's basically it, it's very minimal on purpose because I think you should just plug this into your existing launcher or config.

The main thing I miss in Zen coming from Arc is the ability to switch between profiles easily within the same window. Directly solving that issue would probably require a much bigger change to upstream Firefox, so that's probably not happening any time soon.

In the meantime, I want to try and have my launcher handle opening and switching to the profile of my choice. Opening the profile I wanted was also always so tedious. Maybe there's a better way but I would always end up having to go to `about:profiles` to launch the other profile and running the Zen app would just open in the default profile (or the last opened profile?).

Sometimes the "new" profile picker would open isntead but that is also very ugly. There is a project that adds a nicer looking little native app for selecting a profile, not unlike the profile picker some other browsers have like Chrome and Firefox, but that's an added step I don't always want to deal with if I know exactly what profile I want to go into and it also either doesn't get respected or gets bypassed when opening an external link.

What I wanted is a way to also be able to handover a link that I want opened to the right profile and the let the in-profile link routing take over from there.

The tool as is currently does almost everything I want on my two machines:

- mac
- fedora (installed via flathub)

but I also tested this using distrobox with a couple more configurations see [platforms]

## philosophy

This is not a separate app that takes over managing profiles, it's just a small utility that you can hopefully plug into your existing setup. I use Tuna as my Mac launcher and fuzzel as my linux launcher and I have examples for how you would wire `zendo` with those (plus a couple others I could think of) in the `adapters` folder.


## installation

```sh
cargo install zendo 
# or
brew install pkitazos/tap/zendo
```

## usage

<!--maybe just paste the `zendo --help` output-->

## platforms

I've tested this with zen from

- aur
- app image
- official tarball

## name

Read as "Zendō" or "Zen, do" I like both.

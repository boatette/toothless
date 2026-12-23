# toothless

Small dragons that live on your Wayland desktop and react to how your computer is doing.

| Dragon | |
| --- | --- |
| `juniper` | a shaggy forest drake with twig antlers and wings of leaves; the default |
| `marzipan` | a snail-shelled dragon that floats on its own steam |
| `halyard` | a ribbon-bodied dragon that swims through the air |
| `tansy` | a moth dragon with feathery antennae and patterned wings |
| `flint` | a tall wading dragon with a lantern on its tail |
| `toothless` | the original pixel sprite |

| When | They |
| --- | --- |
| CPU under 10% | curl up asleep |
| 10–50% | sit up, look around and wander along the edge of the screen |
| 50–85% | hop and flap, faster the busier it gets |
| over 85% | show off: a whirl of leaves, a boiling shell, a glowing knot, bright dust, sparks |
| CPU over 90° | pant and fan themselves |
| battery under 20% | droop, until you plug it in |
| memory over 90%, or programs stuck waiting for it | look overstuffed |

The worst trouble wins: heat, then battery, then memory, then the CPU. Anything your computer doesn't have a sensor for is left out.

They are ordinary Wayland clients on wlr-layer-shell, so they run on umbriel, aion, Hyprland, sway, niri and anything else that implements it. By default they sit on the `bottom` layer: above the wallpaper, behind your windows.

## Playing with them

| | |
| --- | --- |
| point | they watch the pointer while it's over them |
| left click | a pat |
| left drag | pick one up; let go and it glides back down |
| middle click | a berry |
| right click | CPU, memory, temperature and battery, for five seconds |
| scroll | swap it for the next dragon, remembered in `~/.local/state/toothless/` |

Or from a script or a keybind:

```sh
toothless list
toothless msg dragon next        # or prev, or a name
toothless msg say "build done"
toothless msg go centre          # or left, right
toothless msg trick              # or feed, sleep, wake
toothless msg status             # JSON
```

With several out, `dragon`, `say` and `go` are for the first; the rest are for all of them.

## Building

```sh
nix develop   # cargo, clippy, rust-analyzer
cargo test
cargo run     # in a running Wayland session

nix build     # or build the package outright
```

The dragons are drawn in code, one file each in [`src/dragon/`](src/dragon/), all from the same `Pose` in `src/rig.rs`. The pixel sprite is text grids in [`sprites/`](sprites/), one character per pixel. To look at them without a compositor:

```sh
cargo run --example preview -- sheet.png             # every dragon in every mood
cargo run --example preview -- sheet.png juniper 3   # one of them, three times the size
cargo run --example preview -- sheet.png bubbles     # the speech bubbles
```

## Configuration

`~/.config/toothless/config.toml`. Every key is optional; see [`config.example.toml`](config.example.toml) for all of them and their defaults. The colours are Rosé Pine until you change them in `[colors]`, which recolours every dragon but the pixel one.

## Home Manager

```nix
{
  inputs.toothless = {
    url = "git+file:///home/boatette/Projects/toothless";
    inputs.nixpkgs.follows = "nixpkgs";
  };
}
```

```nix
{ inputs, ... }:
{
  imports = [ inputs.toothless.homeModules.default ];

  programs.toothless = {
    enable = true;
    settings = {
      dragons = "juniper";
      corner = "bottom-right";
    };
  };
}
```

This installs them and starts them from a systemd user service bound to `graphical-session.target`.

Toothless and *How to Train Your Dragon* belong to DreamWorks Animation. The pixel sprite is personal fan art; the other dragons are original and nothing to do with it.

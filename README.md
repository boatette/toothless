# toothless

Small dragons that live on your Wayland desktop and react to how your computer is doing.

| Dragon | |
| --- | --- |
| `nightfury` | a sleek Night Fury with wide ear-plates and a red prosthetic tailfin; the default |
| `nadder` | a Deadly Nadder with a fanned crown of spines and a nasal horn |
| `nightmare` | a Monstrous Nightmare with sweeping horns and a fiery temper |
| `gronckle` | a plump Gronckle with pebbled hide and buzzy little wings |

| When | They |
| --- | --- |
| CPU under 10% | curl up asleep |
| 10–50% | sit up, look around and wander along the edge of the screen |
| 50–85% | hop and flap, faster the busier it gets |
| over 85% | show off: plasma sparks, flying spines, rising flames, spitting lava |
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

They have a few habits that aren't listed here. If one ever goes up in smoke, that was toothless itself quitting and nothing else; the Home Manager service has it back a second later.

## Building

```sh
nix develop   # cargo, clippy, rust-analyzer
cargo test
cargo run     # in a running Wayland session

nix build     # or build the package outright
```

The dragons are drawn in code, one file each in [`src/dragon/`](src/dragon/), all from the same `Pose` in `src/rig.rs`. To look at them without a compositor:

```sh
cargo run --example preview -- sheet.png               # every dragon in every mood
cargo run --example preview -- sheet.png nightfury 3   # one of them, three times the size
cargo run --example preview -- sheet.png bubbles       # the speech bubbles
cargo run --example preview -- sheet.png eggs          # spoilers
```

## Configuration

`~/.config/toothless/config.toml`. Every key is optional; see [`config.example.toml`](config.example.toml) for all of them and their defaults. The colours are Rosé Pine until you change them in `[colors]`, which recolours every dragon.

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
      dragons = "nightfury";
      corner = "bottom-right";
    };
  };
}
```

This installs them and starts them from a systemd user service bound to `graphical-session.target`.

Toothless and *How to Train Your Dragon* belong to DreamWorks Animation. These dragons are personal fan art.

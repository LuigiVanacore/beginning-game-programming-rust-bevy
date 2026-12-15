# Dustfall

[![Build](https://github.com/LuigiVanacore/beginning-game-programming-rust-bevy/actions/workflows/ci.yml/badge.svg)](https://github.com/LuigiVanacore/beginning-game-programming-rust-bevy/actions/workflows/ci.yml)

> 📖 **This is the companion code of the book [*Beginning Game Programming in Rust with Bevy*](https://leanpub.com/beginninggameprogramminginrustwithbevy)**, by Luigi Vanacore, available on Leanpub.
>
> The book teaches game programming in Rust by building Dustfall step by step, from an empty `cargo new` to a release for Windows, Linux and macOS. In 25 chapters and four parts it covers Bevy's Entity Component System, sprites and the tile map, the camera and input, selection and pathfinding, combat and data-driven stats, the economy and production, a full user interface, construction, a computer opponent, menus and game states, a team-color shader, the fog of war, sound and visual effects, performance work for more than a thousand units, and release builds. From Chapter 3 on, every chapter ends with a game that runs, and the chapters come with exercises, solved in an appendix.
>
> It is written for programmers who know some Rust and want to make games, and for game developers who want to try Rust and Bevy.

**Dustfall** is a small real-time strategy game written in Rust with the [Bevy](https://bevyengine.org) engine. Two colonies have landed on a dusty red planet, and both want its crystals. You command the blue colony; the computer commands the red one. Gather crystals, build a base, train an army, and destroy every enemy structure before the enemy destroys yours.

![Dustfall: red troopers raid the blue base, under the fog of war](screenshots/intro-dustfall.png)

| | |
|---|---|
| ![The main menu, with the difficulty buttons](screenshots/ch23-menu.png) | ![The finished look: team colors, shadows and the fog of war](screenshots/ch24-polish.png) |
| The main menu | Team colors, shadows and the fog of war |
| ![The interface: top bar, minimap, selection panel and command card](screenshots/ch18-interface.png) | ![A lab under construction north of the command center](screenshots/ch20-construction.png) |
| The interface | A lab under construction |
| ![The red computer player's base, with its army gathering](screenshots/ch22-skirmish.png) | ![The stress benchmark: two armies of 150 units clash at the center of the map](screenshots/ch25-stress.png) |
| The computer player's base | The benchmark: 300 units fighting |

The game has:

- a 48 by 48 tile map, with canals that only hovering units can cross;
- six unit types, from workers to hovertanks, and six structures, from the command center to defensive turrets;
- selection with clicks, boxes and control groups, and pathfinding for single units and whole crowds;
- combat with weapons, projectiles, armor types and explosions;
- an economy with harvesting, supply, production queues and construction;
- an interface with a top bar, a command card, a selection panel and a minimap;
- a computer opponent that manages its economy, builds an army and attacks in waves, at three difficulty levels;
- menus, pause, victory and defeat;
- fog of war, team colors drawn by a shader, generated sound effects and visual effects;
- enough speed for more than a thousand units fighting at once, and release scripts for Windows, Linux and macOS.

## About this repository

This is the code of [*Beginning Game Programming in Rust with Bevy*](https://leanpub.com/beginninggameprogramminginrustwithbevy), by Luigi Vanacore, a book that teaches game programming in Rust and Bevy by building Dustfall, from an empty project to a release. The book explains every line of it; this repository holds the program as it stands at the end of each chapter, so you can compare it with your own, or start a chapter from the code of the previous one.

The code needs **Rust 1.97.1 or later** (edition 2024) and uses **Bevy 0.20.1**, pinned to that exact version because Bevy's API changes between releases.

## Structure

The repository is a Cargo workspace with one crate per chapter, or per group of chapters that build one version of the game together. Every folder is a complete, self-contained version of the game, with its own `assets`: the code of a chapter is the code of the previous one, plus the additions and changes that the chapter explains.

| Folder | Chapters |
|---|---|
| `ch03-hello-bevy` | 3. Hello, Bevy |
| `ch04-making-it-move` | 4. Making It Move |
| `ch05-sprites-and-plugins` | 5. Sprites, the Atlas, and Plugins |
| `ch06-the-map` | 6. The Map: Data and Tiles |
| `ch07-camera-and-input` | 7. Camera and Input |
| `ch08-units-and-selection` | 8. Units and Selection |
| `ch09-pathfinding` | 9. Pathfinding and Movement |
| `ch10-orders-and-targets` | 10. Orders and Targets |
| `ch11-firing-and-damage` | 11. Firing and Damage |
| `ch12-data-driven` | 12. Data-Driven Design, 13. Structures |
| `ch14-economy-and-production` | 14. The Economy, 15. Production |
| `ch16-user-interface` | 16. Bevy UI and the Top Bar, 17. The Command Card, 18. The Selection Panel and the Minimap |
| `ch19-construction` | 19. Placing Structures, 20. Building, Turrets, and Requirements |
| `ch21-computer-player` | 21. The Computer Player: Economy, 22. The Computer Player: Army |
| `ch23-game-states` | 23. Game States |
| `ch24-polish` | 24. Polish: Fog, Shaders, Sound, and Effects |
| `ch25-release` | 25. Performance and Release: the finished game |

Chapters 1 and 2 introduce Bevy and its Entity Component System and have no project of their own.

Inside each folder:

- `src/` holds the game. From Chapter 5 on, it is a library, `dustfall`, plus a small `main.rs` that runs it.
- `examples/` holds small programs that set up one situation, such as a battle, an economy or a skirmish against the computer, to try a feature without playing a whole match.
- `assets/` holds the sprite sheet, the map, the game data in RON files and, from Chapter 24, the shader.
- `README.md` lists the commands that run the chapter's game and examples.
- `ch25-release/tools/` holds the scripts that package the release for Windows, Linux and macOS.

## Running the game

On Linux, Bevy needs a few system libraries first. On Debian and Ubuntu:

```sh
sudo apt-get install g++ pkg-config libx11-dev libasound2-dev \
    libudev-dev libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev
```

On Fedora:

```sh
sudo dnf install gcc-c++ libX11-devel alsa-lib-devel systemd-devel \
    wayland-devel libxkbcommon-devel
```

Then run a chapter from the root of the repository, by its folder name:

```sh
cargo run -p ch25-release
cargo run -p ch25-release --example skirmish
```

or with `cargo run` inside the chapter's folder. All the chapters share one `target` folder, so Bevy is compiled only once; the first build takes a few minutes, the following ones a few seconds. For the smoothest game, run the finished version in release mode:

```sh
cargo run -p ch25-release --release
```

Build one chapter at a time, with `-p`, rather than the whole workspace at once: several chapters have examples with the same name, and their files would overwrite each other in the shared `target` folder.

## Controls

| Input | Action |
|---|---|
| Left click, or drag a box | Select units and structures |
| Right click | Move, attack, harvest, or set a rally point |
| Arrow keys, mouse at the screen's edges, or middle-button drag | Scroll the camera |
| Mouse wheel | Zoom |
| Ctrl + 0-9 / Shift + 0-9 / 0-9 | Save a control group / add to it / select it again |
| Q W E / A S D / Z X C | The buttons of the command card |
| Shift while placing a structure | Place several in a row |
| Escape | Cancel a command, or go back on the command card |
| P | Pause |

## License

The code is dual-licensed under either of:

- the MIT license ([LICENSE-MIT](LICENSE-MIT));
- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE));

at your option. This is the same license as Bevy and most of the Rust ecosystem.

The art comes from the [RTS Pack: Sci-Fi](https://kenney.nl) by Kenney, released under the CC0 license (public domain); see `assets/License.txt` in each chapter. The sounds are generated by the game's code.

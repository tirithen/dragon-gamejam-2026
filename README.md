# Dragonfire

Be a tiny pencil-drawn dragon. Burn down every last tree on the page.

[![Play in Browser on itch.io](https://img.shields.io/badge/Play_in_Browser-itch.io-FA5C5C?style=for-the-badge&logo=itchdotio&logoColor=white)](https://tirithen.itch.io/dragonfire)

[![Built with Bevy 0.20](https://img.shields.io/badge/Bevy-0.20-232326?style=flat-square&logo=bevy&logoColor=white)](https://bevyengine.org/)
[![Rust Edition 2024](https://img.shields.io/badge/Rust-Edition_2024-232326?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Code: GPL-3.0-or-later](https://img.shields.io/badge/Code-GPLv3-333333?style=flat-square)](LICENSE)
[![Art: CC BY-SA 4.0](https://img.shields.io/badge/Art-CC_BY--SA_4.0-333333?style=flat-square&logo=creativecommons&logoColor=white)](https://creativecommons.org/licenses/by-sa/4.0/)

[![Play Dragonfire on itch.io](gameplay.webp)](https://tirithen.itch.io/dragonfire)
*Click the animation above to play directly in your browser — built in 48 hours for [Dragon's Christmas Jam 2026](https://itch.io/jam/dragons-christmas-jam-2026).*

Hop across a sheet of paper, breathe sketchy flames into the treetops, and watch a single spark turn a quiet woodland into a chain reaction. Smoke drifts up off the page, leafy canopies burn down to bare black twigs, and once every last tree is toast, you get a storybook ending.

## Real Paper, Real Pencil

Every visual in Dragonfire is 100% handmade on physical paper. Adela drew each dragon, tree, rock, flame, smoke cloud, and charred trunk with graphite pencil and ink pen, then scanned every sheet. Nothing was digitally repainted or retouched—the drawings were simply masked out from the paper and dropped straight into the game, layered over a real scanned sheet of paper tiling endlessly beneath your feet.

## Controls

Move with `WASD`, the Arrow keys, or a gamepad left stick. Hold `Space` (or the bottom face button on a controller) to breathe fire. Press `F11` for fullscreen, and `Esc` to return to a window.

## How It Works

Dragonfire is a small 48-hour build in Rust and Bevy 0.20 with three direct dependencies (`bevy`, `fastrand`, and `rstar`).

### Coordinate spaces and physical proportions
Every sprite passes through three coordinate spaces: raw 1200 DPI scan pixels, world-space meters (`SPRITE_PIXELS_PER_METER`), and the orthographic camera viewport. Because all drawings share the same scan density and anchor at bottom-center ground contact, anything drawn twice as tall on paper shows up twice as tall in the forest.

### Fixed-step 2.5D movement and procedural hops
Movement and fire logic run in a locked 60 Hz fixed loop over a lightweight 2.5D representation (`Position` on the ground plane plus `Altitude` above it), projected with continuous depth sorting and interpolated between ticks for smooth motion at any screen refresh rate. The dragon uses a bounce system that launches the static cutout along parabolic arcs scaled by sprite height and ground speed. All of that is to get the paper cutout estetic that we are after, as how children would play with paper cutouts.

### Spreading wildfire
Flame particles carry heat and query spherical tree-crown colliders stored in an `rstar` R-Tree. Heating a tree faster than it cools pushes it past a randomized ignition threshold, turning that tree into a new flame emitter that can ignite neighboring canopies until its fuel burns out and swaps the sprite to a charred skeleton.

### Jam tradeoffs
Early on, running single-threaded in WASM made a custom SoA / `simd128` path tempting. Stress-testing ~6,000 live entities on an integrated-GPU laptop alongside a discrete desktop GPU showed the CPU mostly idle while the iGPU hit memory and compute limits, so I dropped the low-level CPU optimization and stuck with straightforward Bevy ECS to finish on time. Similarly, the web build targets WebGL2 over WebGPU for wider browser reach, and raw textures were left uncompressed/unatlased to spend the jam hours on getting more artwork in rather than asset-pipeline tuning.

## Running Locally

Requires a recent stable Rust toolchain (Edition 2024).

```sh
cargo run
```

To inspect the simulation live (FPS, velocity vectors, altitude tethers, collider rings, and tree canopies shifting from green to red as they heat up), run with the `dev` feature:

```sh
cargo run --features dev
```

Or build an optimized release binary with `cargo run --release`.

## Credits

* **Fredrik** — architecture, Bevy development, and code (a mix of hand-written Rust and AI-assisted code, all reviewed and edited by hand)
* **Adela** — all illustrations and paper-cutout artwork (100% hand-drawn on paper and scanned at 1200 DPI)

## License

Code and artwork use separate open licenses so you can learn from, remix, and share the project as long as you give credit and share your changes back under the same terms:

* **Source code:** GNU General Public License v3.0 or later ([LICENSE](LICENSE) / https://www.gnu.org/licenses/gpl-3.0.en.html), Copyright © 2026 Fredrik.
* **Artwork and illustrations (`assets/`):** Creative Commons Attribution-ShareAlike 4.0 International (https://creativecommons.org/licenses/by-sa/4.0/), Copyright © 2026 Adela.

Contributions are welcome. Unless you state otherwise, code contributions fall under GPL-3.0-or-later and artwork contributions fall under CC BY-SA 4.0.

### No AI Training on the Artwork

Pursuant to Article 4(3) of EU Directive 2019/790 and applicable copyright law, all rights are expressly reserved against Text and Data Mining (TDM) and AI/machine learning training for the artwork in `assets/`. Do not scrape, collect, or use Adela's illustrations to train, fine-tune, or evaluate AI models.


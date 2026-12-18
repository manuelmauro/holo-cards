# Holo Cards

A proof of concept of holographic trading cards in [Bevy](https://bevy.org) 0.20,
inspired by [simeydotme/pokemon-cards-css](https://github.com/simeydotme/pokemon-cards-css).

**[Try it in the browser](https://manuelmauro.github.io/holo-cards/)** (WebGL2, about 10 MB to download).

The CSS project fakes depth with stacked gradients, blend modes and a pointer-driven
tilt. Here the cards are real 3D quads, and one fragment shader
(`assets/shaders/holo_card.wesl`) builds the same layers procedurally: the rainbow
"sunpillar" bands, glitter, shine bands, glare, color-dodge and overlay blending.
The foil moves with the actual view direction in card space, so tilting, flipping
and the camera all change it, as on a real card.

Six foils: Regular Holo, Reverse Holo, Cosmos, Rainbow Rare, Secret Gold and Radiant.
The art is drawn procedurally in the shader, so there are no image assets. The text
(names, attacks, flavour text) is laid out with Bevy UI and drawn once at startup into
a texture that the shader prints as ink, so the foil plays around it rather than over it.

## Run

```sh
cargo run --release
```

- **Hover** a card: it tilts toward the pointer and the glare follows.
- **Click**: inspect it up close (click again or press **Esc** to put it back).
- **Right-click** or **F**: flip it over.

On a touch screen:

- **Drag** a card: it turns with your finger, as if you had picked it up. Drag or
  flick it far enough and it lands on its other side.
- **Tap**: inspect it up close (tap again to put it back).

## Web build

The live demo is built and deployed to GitHub Pages by `.github/workflows/pages.yml`
on every push to `master`. To build it locally:

```sh
cargo build --profile web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir site --out-name holo-cards \
  target/wasm32-unknown-unknown/web/holo-cards.wasm
cp web/index.html site/ && cp -R assets site/assets
python3 -m http.server -d site
```

## Screenshots without a mouse

`src/dev/capture.rs` renders offscreen and saves a PNG, for checking the look from a script:

```sh
HOLO_CAPTURE=shot.png HOLO_FOCUS=0 HOLO_POINTER=0,0.85,0.2 cargo run
```

`HOLO_POINTER=i,u,v` puts a fake pointer on card `i` at UV `(u, v)`. `HOLO_FOCUS=i`
inspects card `i`. `HOLO_FLIP=i` flips card `i`.

## Benchmark

`src/dev/bench.rs` runs without a window, renders offscreen, sweeps a fake pointer and
prints frame-time statistics (it waits for the GPU each frame, so they include its work):

```sh
HOLO_BENCH=grid HOLO_BENCH_SIZE=3840x2160 cargo run --release
```

`HOLO_BENCH` is `idle`, `grid` or `focus` (`HOLO_BENCH_CARD=i` picks the card).
`HOLO_BENCH_OFF=bloom,materials` switches those off to see what they cost.

## Layout

Each module is a Bevy plugin for one part of the app, and every frame runs through the
stages in `AppSystems` (`src/main.rs`) in order: layout, input, picking, gestures,
animation, then presenting the result.

```
src/
├── main.rs            app setup, plugins and the order of a frame's stages
├── camera.rs          camera, tonemapping, bloom (dropped on phones)
├── layout.rs          grid and camera distance for the viewport's shape
├── ui.rs              card name and controls hint
├── card/
│   ├── mod.rs         the Card component, spawning, animation
│   ├── foil.rs        the six foils: names, colours, shader ids
│   ├── material.rs    the shader material and its per-frame uniforms
│   ├── spring.rs      damped springs for all motion
│   └── text/
│       ├── mod.rs     the printed text: layout, drawn once into a texture
│       ├── content.rs what each card says
│       └── mipmap.rs  mipmaps for the text texture
├── input/
│   ├── mod.rs         CardFocus: hovered, inspected and held cards
│   ├── pointer.rs     mouse and touch as one pointer
│   ├── picking.rs     the card under the pointer
│   └── gestures.rs    clicks, keys, taps, and turning a card with a finger
└── dev/
    ├── bench.rs       HOLO_BENCH frame-time benchmark
    └── capture.rs     HOLO_CAPTURE screenshots
assets/shaders/holo_card.wesl   card art and the foil effects, one `case` per foil
assets/fonts/                   Barlow Semi Condensed (SIL Open Font License, see OFL.txt)
```

`cargo test` covers the pure parts: the grid layout, springs, picking UVs, how a
held card turns and settles, and the text mipmaps.

# Holo Cards

Holographic trading cards for [Bevy](https://bevy.org) 0.20 games, after
[simeydotme/pokemon-cards-css](https://github.com/simeydotme/pokemon-cards-css).

**[Try the gallery in the browser](https://nutsandbolts.dev/holo-cards/)** (WebGL2, about 10 MB to download).

The CSS project fakes depth with stacked gradients, blend modes and a pointer-driven
tilt. Here one fragment shader builds the same layers procedurally: the rainbow
"sunpillar" bands, glitter, shine bands, glare, color-dodge and overlay blending. The
foil moves with the direction the card is really seen from, so tilting and flipping it
change it, as on a real card.

This repository has two crates:

| | |
|---|---|
| `holo-cards` | The library: foils, printed text and motion, for a layout and art of your own. |
| [`gallery`](gallery) | Six cards to play with, drawn with it; the demo above. |

## Use

```toml
holo-cards = { git = "https://github.com/nuts-and-bolts-dev/holo-cards", rev = "..." }
```

A card's face is a component of your game. It names a WESL shader that draws the art,
and says how the card looks now:

```rust
/// The layout, for the text and the shader alike: from the card's centre, y down.
const LAYOUT: [Area; 2] = [
    Area::around(0.0, -44.0, 109.0, 82.0), // the art
    Area::new(-105.0, 60.0, 105.0, 160.0), // the text
];
const SIZE: Vec2 = Vec2::new(250.0, 350.0);

#[derive(Component, Clone, TypePath)]
struct Knight {
    ready: bool,
}

impl Face for Knight {
    /// Anything more the shader needs.
    type Data = Vec4;

    fn shader() -> ShaderRef {
        "shaders/knight.wesl".into()
    }

    fn look(&self) -> Look {
        Look {
            design: Some(SIZE),
            radius: 13.0,
            regions: &LAYOUT,
            sheet: Some(SheetId(0)),
            hue: Color::srgb(0.3, 0.6, 1.0),
            // Shines while it matters, and fades when it doesn't.
            foil: Foil::new(Pattern::Cosmos).amount(if self.ready { 1.0 } else { 0.0 }),
            ..default()
        }
    }

    fn data(&self) -> Vec4 {
        Vec4::ZERO
    }
}

fn plugin(app: &mut App) {
    app.add_plugins(UiCardPlugin::<Knight>::default());
}

fn setup(mut commands: Commands, mut atlas: ResMut<Atlas>, assets: Res<AssetServer>) {
    let font = assets.load("fonts/body.ttf");
    let text = Line::new(LAYOUT[1], &font, 16.0, "Hold the line.").centered();
    atlas.print(SheetId(0), Sheet::new(SIZE, 2.8).line(text));

    commands
        .spawn(Node { width: px(250), height: px(350), ..default() })
        .with_child(ui_card(Knight { ready: true }, Motion::default()));
}
```

The shader draws on a `Surface` between `begin` and `finish`:

```wgsl
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import holo_cards::{foil, shape::{fill, sd_round_box}, ui_card::{begin, card, finish}};

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    var p = begin(in);
    let art = card.regions[0];
    p.art = fill(sd_round_box(p.q - art.xy, art.zw, 4.0), p.aa);
    p.color = mix(card.hue.rgb * 0.3, card.hue.rgb, p.art);
    p.color = mix(p.color, vec3<f32>(1.0), p.text);
    p.ink = p.text;
    return finish(in, foil::apply(card, p));
}
```

- **Foils.** `Pattern` has `Pillars`, `Brushed`, `Cosmos`, `Rainbow`, `Diamonds` and
  `Gold`; `Reach` says whether it lies over the art, the frame, around the art or
  everywhere. `amount`, `density`, `bands` and `gilding` do the rest. For a foil of your
  own, draw it on the `Surface` before, after or instead of `foil::apply`.
- **Text** is laid out with Bevy UI and drawn once into a texture that shaders print as
  ink, so the foil plays around it rather than over it. Print more sheets at any time.
- **Motion.** In the UI a card turns to the pointer, and `Motion` can `flourish`, `hit`
  or be `inspected`. A card at rest asks for no more frames, so a game that redraws only
  when it has to stays asleep.
- **3D.** With the feature `mesh`, `MeshCardPlugin` draws cards on quads in a scene; the
  shader imports `holo_cards::mesh_card` instead, and the game turns the quads.

Foils dodge and overlay what is printed, which leaves pure black and white as they are:
keep the art in the middle tones.

# The gallery

Six foils: Regular Holo, Reverse Holo, Cosmos, Rainbow Rare, Secret Gold and Radiant.
The art is drawn procedurally in the shader, so there are no image assets.

## Run

```sh
cargo run -p gallery --release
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
on every push to `main`. To build it locally:

```sh
cargo build -p gallery --profile web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir site --out-name holo-cards \
  target/wasm32-unknown-unknown/web/gallery.wasm
cp web/index.html site/ && cp -R gallery/assets site/assets
python3 -m http.server -d site
```

## Screenshots without a mouse

`gallery/src/dev/capture.rs` renders offscreen and saves a PNG, for checking the look from a script:

```sh
HOLO_CAPTURE=shot.png HOLO_FOCUS=0 HOLO_POINTER=0,0.85,0.2 cargo run -p gallery
```

`HOLO_POINTER=i,u,v` puts a fake pointer on card `i` at UV `(u, v)`. `HOLO_FOCUS=i`
inspects card `i`. `HOLO_FLIP=i` flips card `i`.

## Benchmark

`gallery/src/dev/bench.rs` runs without a window, renders offscreen, sweeps a fake pointer and
prints frame-time statistics (it waits for the GPU each frame, so they include its work):

```sh
HOLO_BENCH=grid HOLO_BENCH_SIZE=3840x2160 cargo run -p gallery --release
```

`HOLO_BENCH` is `idle`, `grid` or `focus` (`HOLO_BENCH_CARD=i` picks the card).
`HOLO_BENCH_OFF=bloom,materials` switches those off to see what they cost.

# Layout of the repository

```
src/                   the library
├── look.rs            Face, Look and Area: what a game says about a card
├── foil.rs, foil.wesl the foils
├── print.rs           the text: sheets, packed on pages, each drawn once
├── motion.rs          how a card in the UI moves, and comes to rest
├── material.rs        the material, and the UI and mesh front ends
├── ui_card.wesl       a card in the UI, for shaders
├── mesh_card.wesl     a card in a 3D scene, for shaders
└── noise.wesl, blend.wesl, shape.wesl, surface.wesl, edge.wesl
gallery/src/           the gallery
├── main.rs            app setup, and the order of a frame's stages
├── card/              the six cards: shader, foils, layout and text
├── input/             mouse and touch, picking, gestures
├── layout.rs, camera.rs, ui.rs
└── dev/               HOLO_BENCH and HOLO_CAPTURE
```

`cargo test --workspace --all-features` covers what can be tested without a screen.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual
licensed as above, without any additional terms or conditions.

The gallery's font, Barlow Semi Condensed, is under the SIL Open Font License
(`gallery/assets/fonts/OFL.txt`).

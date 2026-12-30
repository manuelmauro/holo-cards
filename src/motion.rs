//! How a card in the UI moves: it turns to the pointer, makes a flourish or
//! takes a knock when the game says so, and comes to rest. At rest it asks
//! for no more frames, so a still table isn't drawn again.

use bevy::{prelude::*, window::PrimaryWindow, window::RequestRedraw};

use crate::{Face, Spring};

/// The crate's systems, in `PostUpdate`. Change faces and [`Motion`]s
/// before them.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardSystems {
    /// Moves the cards in the UI.
    Animate,
    /// Writes what has changed to their materials.
    Sync,
}

/// How a card is held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Grip {
    /// It lies there, and turns to a pointer over it.
    #[default]
    Free,
    /// It is up close, and turns with a pointer that is elsewhere, from
    /// where that was at first.
    Inspected { from: Option<Vec2> },
}

/// How a card in the UI is turned, and what it is doing.
#[derive(Component, Debug)]
pub struct Motion {
    /// Radians around the y and x axes.
    tilt: Spring<Vec2>,
    /// The pointer on the card, from 0 to 1 on each axis.
    pointer: Spring<Vec2>,
    /// 1 under the pointer.
    hover: f32,
    grip: Grip,
    /// Seconds until it starts to turn by itself, below 0 once it has.
    until: f32,
    /// Seconds it goes on turning for.
    sway: f32,
    /// How much of the foil shows, on its way to what the face says; none
    /// before the card is first drawn.
    foil: Option<f32>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            tilt: Spring::new(Vec2::ZERO, Vec2::ZERO),
            pointer: Spring::new(Vec2::splat(0.5), Vec2::ZERO),
            hover: 0.0,
            grip: Grip::Free,
            until: 0.0,
            sway: 0.0,
            foil: None,
        }
    }
}

/// The furthest a card turns to a pointer, in radians.
const MAX_TILT: Vec2 = Vec2::new(0.34, 0.28);
/// How long a flourish is.
const FLOURISH: f32 = 1.3;
/// How fast a foil comes and goes: most of the way in a third of a second.
const FADE: f32 = 9.0;

impl Motion {
    /// A card up close: it sways by itself, for the foil to play, turns
    /// with the pointer wherever that is, and never rests.
    pub fn inspected() -> Self {
        Self {
            // Turned away as it comes, so it is seen to swing round.
            tilt: Spring::new(Vec2::new(-0.7, 0.2), Vec2::ZERO),
            grip: Grip::Inspected { from: None },
            ..Self::default()
        }
    }

    /// The way it is turned: x right, y down, z towards the eye.
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.tilt.value.x) * Quat::from_rotation_x(self.tilt.value.y)
    }

    /// Where the light is on it, from 0 to 1.
    pub(crate) fn pointer(&self) -> Vec2 {
        self.pointer.value
    }

    pub(crate) fn hover(&self) -> f32 {
        self.hover
    }

    /// How much of its foil shows now, on its way to `amount`.
    pub(crate) fn foil(&self, amount: f32) -> f32 {
        self.foil.unwrap_or(amount)
    }

    /// Eases the foil towards `amount`. Returns whether it has yet to
    /// arrive.
    fn fade(&mut self, amount: f32, dt: f32) -> bool {
        let shown = self.foil(amount);
        let next = shown + (amount - shown) * (1.0 - (-dt * FADE).exp());
        let there = (amount - next).abs() < 0.004;
        self.foil = Some(if there { amount } else { next });
        !there
    }

    /// One turn in the light, `after` this many seconds.
    pub fn flourish(&mut self, after: f32) {
        self.until = after;
        self.sway = FLOURISH;
    }

    /// Knocks the card back.
    pub fn hit(&mut self) {
        self.tilt.velocity += Vec2::new(3.0, -5.0);
    }

    /// Whether it moves, or is about to.
    pub fn moving(&self) -> bool {
        self.sway > 0.0
            || self.grip != Grip::Free
            || self.tilt.velocity.length() > 0.01
            || self.pointer.velocity.length() > 0.01
    }
}

/// Where the finger is, or the mouse, in physical pixels.
fn pointer(touches: &Touches, window: &Window) -> Option<Vec2> {
    let at = match touches.iter().next() {
        Some(touch) => touch.position(),
        None => window.cursor_position()?,
    };
    Some(at * window.scale_factor())
}

type Moving<F> = (
    &'static F,
    &'static mut Motion,
    &'static ComputedNode,
    &'static UiGlobalTransform,
);

pub(crate) fn animate<F: Face>(
    time: Res<Time<Real>>,
    touches: Res<Touches>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut faces: Query<Moving<F>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    // Clamped, so a hitch can't make the springs explode.
    let dt = time.delta_secs().min(1.0 / 30.0);
    let t = time.elapsed_secs();
    let pointer = window.and_then(|window| pointer(&touches, *window));
    for (face, mut motion, node, transform) in &mut faces {
        let look = face.look();
        if motion.foil != Some(look.foil.amount) && motion.fade(look.foil.amount, dt) {
            redraw.write(RequestRedraw);
        }
        // Where the pointer is on the card itself, from -0.5 to 0.5.
        let on_card = pointer.and_then(|at| {
            let size = node.size() * node.inverse_scale_factor();
            let card = (size - 2.0 * look.bleed).max(Vec2::ONE);
            Some(node.normalize_point(*transform, at)? * size / card)
        });
        let over = on_card.filter(|at| at.abs().max_element() <= 0.5);
        // At rest, not only at the turn of a swing.
        let flat = motion.tilt.value == Vec2::ZERO && motion.hover == 0.0;
        if over.is_none() && flat && !motion.moving() {
            continue;
        }

        let (mut tilt, mut light, mut lit) = match over {
            Some(at) => (at * 2.0 * MAX_TILT, at + 0.5, 1.0),
            None => (Vec2::ZERO, motion.pointer.value, 0.0),
        };
        if motion.sway > 0.0 {
            motion.until -= dt;
            if motion.until <= 0.0 {
                let done = 1.0 - motion.sway / FLOURISH;
                let swing = (done * std::f32::consts::TAU).sin();
                tilt += Vec2::new(0.42, 0.14) * swing * (1.0 - done);
                motion.sway -= dt;
            }
        }
        if let Grip::Inspected { from } = motion.grip {
            // It sways by itself, for the foil to play, and follows the
            // finger that holds it.
            let sway = Vec2::new((t * 0.9).sin(), (t * 1.15).cos());
            let from = from.or(pointer);
            motion.grip = Grip::Inspected { from };
            let drag = match (pointer, from) {
                (Some(at), Some(from)) => {
                    let reach = 160.0 / node.inverse_scale_factor();
                    ((at - from) / reach).clamp(Vec2::splat(-1.0), Vec2::ONE)
                }
                _ => Vec2::ZERO,
            };
            tilt = sway * Vec2::new(0.20, 0.10) + drag * Vec2::new(0.55, 0.45);
            light = 0.5 + 0.3 * sway + 0.4 * drag;
            lit = 0.7;
        }

        motion.tilt.step(tilt, 140.0, 15.0, dt);
        motion.pointer.step(light, 260.0, 26.0, dt);
        motion.hover += (lit - motion.hover) * (1.0 - (-dt * 8.0).exp());
        let settled = !motion.moving()
            && (motion.tilt.value - tilt).length() < 0.002
            && (motion.hover - lit).abs() < 0.01;
        if settled {
            motion.tilt = Spring::new(tilt, Vec2::ZERO);
            motion.pointer = Spring::new(light, Vec2::ZERO);
            motion.hover = lit;
        } else {
            redraw.write(RequestRedraw);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::{reflect::TypePath, shader::ShaderRef};

    use super::*;
    use crate::{Foil, Look, Pattern};

    #[derive(Component, Clone, TypePath)]
    struct Plain {
        foil: f32,
    }

    impl Face for Plain {
        type Data = Vec4;

        fn shader() -> ShaderRef {
            ShaderRef::Default
        }

        fn look(&self) -> Look {
            Look {
                foil: Foil::new(Pattern::Cosmos).amount(self.foil),
                ..default()
            }
        }

        fn data(&self) -> Vec4 {
            Vec4::ZERO
        }
    }

    /// Runs a card's motion for this many seconds, with no pointer, and
    /// says how far it turned at most.
    fn run(app: &mut App, card: Entity, seconds: f32) -> f32 {
        let mut most: f32 = 0.0;
        for _ in 0..(seconds * 60.0) as usize {
            let step = std::time::Duration::from_secs_f32(1.0 / 60.0);
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(step);
            app.update();
            let motion = app.world().get::<Motion>(card).unwrap();
            most = most.max(motion.tilt.value.length());
        }
        most
    }

    fn table() -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default())
            .init_resource::<Touches>()
            .add_message::<RequestRedraw>()
            .add_systems(Update, animate::<Plain>);
        let card = crate::ui_card(Plain { foil: 1.0 }, Motion::default());
        let card = app.world_mut().spawn(card).id();
        (app, card)
    }

    #[test]
    fn a_flourish_ends_and_the_card_asks_for_no_more_frames() {
        let (mut app, card) = table();
        let mut motion = app.world_mut().get_mut::<Motion>(card).unwrap();
        motion.flourish(0.2);
        motion.hit();
        assert!(run(&mut app, card, 5.0) > 0.1);
        let motion = app.world().get::<Motion>(card).unwrap();
        assert!(!motion.moving());
        assert_eq!(motion.tilt.value, Vec2::ZERO);
        // Whatever was asked for while it moved.
        let mut asked = app.world_mut().resource_mut::<Messages<RequestRedraw>>();
        asked.clear();
        run(&mut app, card, 0.5);
        assert!(app.world().resource::<Messages<RequestRedraw>>().is_empty());
    }

    #[test]
    fn a_card_left_alone_does_not_move() {
        let (mut app, card) = table();
        assert_eq!(run(&mut app, card, 0.5), 0.0);
    }

    /// Whether a frame was asked for in the next `seconds`.
    fn asks(app: &mut App, card: Entity, seconds: f32) -> bool {
        let mut asked = app.world_mut().resource_mut::<Messages<RequestRedraw>>();
        asked.clear();
        run(app, card, seconds);
        !app.world().resource::<Messages<RequestRedraw>>().is_empty()
    }

    /// A foil starts out as the face has it, fades to what the face says
    /// next, and then asks for no more frames.
    #[test]
    fn a_foil_fades_and_then_rests() {
        let (mut app, card) = table();
        let shown = |app: &App| app.world().get::<Motion>(card).unwrap().foil;
        run(&mut app, card, 0.05);
        assert_eq!(shown(&app), Some(1.0));
        app.world_mut().get_mut::<Plain>(card).unwrap().foil = 0.0;
        assert!(asks(&mut app, card, 0.1));
        let halfway = shown(&app).unwrap();
        assert!(halfway > 0.1 && halfway < 0.9, "{halfway}");
        run(&mut app, card, 2.0);
        assert_eq!(shown(&app), Some(0.0));
        assert!(!asks(&mut app, card, 0.2));
    }

    #[test]
    fn an_inspected_card_never_rests() {
        let (mut app, card) = table();
        app.world_mut().entity_mut(card).insert(Motion::inspected());
        run(&mut app, card, 3.0);
        assert!(asks(&mut app, card, 0.2));
    }
}

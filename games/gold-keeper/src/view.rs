//! The play view as a pure function of the rules state (G4 spec, sections 1 and 3 to 7).
//! `view_state` reads a match and never changes it; the renderer only draws what it returns.

use crate::rules::{Match, Phase};
use crate::sheet::{ClipId, Rig, P2};
use crate::{HOMEWARD_TICKS, LOST_TICKS, MATCH_TICKS, OUTBOUND_TICKS, RECALL_TICKS};

/// Virtual screen size.
pub const SCREEN_W: f64 = 1280.0;
pub const SCREEN_H: f64 = 720.0;
/// Screen centre, the point a zoom scales around.
pub const SCREEN_CENTRE: P2 = P2::new(640.0, 360.0);
/// World px to screen px.
pub const K: f64 = 0.766;
/// The world point at the top-left of the screen.
pub const VIEW_ORIGIN: P2 = P2::new(419.0, 133.0);
/// The scout's camp spot S (world).
pub const CAMP_S: P2 = P2::new(1050.0, 700.0);
/// The world rectangle of the background picture: x, y, w, h.
pub const BG_WORLD: (f64, f64, f64, f64) = (-297.1, 6.667, 2514.3, 2514.3 * 1344.0 / 3168.0);
/// How far the view starts shifted right in Outbound (world px).
pub const OUTBOUND_SHIFT: f64 = 127.0;
/// How far from S the hunter stops (world px).
pub const HUNTER_STOP_DIST: f64 = 383.0;
/// The hunter's glow starts to change within this distance of its stop point (world px).
pub const GLOW_RANGE: f64 = 700.0;
/// Hunter clip frame counts used by the rules of section 4.
pub const HUNTER_RUN_FRAMES: i64 = 64;
pub const HUNTER_STOP_FRAMES: u32 = 10;
pub const HUNTER_REACH_TICKS: u32 = 6;
/// Ticks of a hold (Lost, near miss) and the zoom during it.
pub const HOLD_TICKS: u32 = 6;
pub const HOLD_ZOOM: f64 = 1.06;
/// Ticks for the zoom to ease back to 1.0 after a hold.
pub const HOLD_EASE_TICKS: u32 = 12;
/// A near miss: the hunter would have arrived this many ticks or less after Recall ended.
pub const NEAR_MISS_TICKS: u32 = 12;

/// Rectangles of the panels on the virtual screen: x, y, w, h.
pub mod layout {
    pub const HEX_CENTRE: (f64, f64) = (640.0, 59.0);
    pub const HEX_SIZE: (f64, f64) = (296.0, 86.0);
    pub const HEX_LABEL: (f64, f64, f64, f64) = (580.0, 20.0, 120.0, 22.0);
    pub const SCORE_SIZE: f64 = 56.0;
    pub const SCORE_CENTRE_Y: f64 = 72.0;
    pub const TIME_BAR: (f64, f64, f64, f64) = (490.0, 110.0, 300.0, 6.0);
    /// The time text is right-aligned this far left of the bar.
    pub const TIME_GAP: f64 = 12.0;
    pub const TIME_SIZE: f64 = 22.0;
    pub const TIME_SIZE_BIG: f64 = 34.0;
    pub const BANK: (f64, f64, f64, f64) = (24.0, 552.0, 399.0, 144.0);
    pub const BANK_LABEL: (f64, f64, f64, f64) = (93.5, 574.0, 260.0, 54.0);
    pub const BANK_HINT: (f64, f64, f64, f64) = (153.5, 642.0, 140.0, 16.0);
    pub const BANK_BAR: (f64, f64, f64, f64) = (24.0, 702.0, 399.0, 8.0);
    pub const MAP_BOX: (f64, f64, f64, f64) = (1018.0, 430.0, 240.0, 268.0);
    pub const MAP_LABEL: (f64, f64, f64, f64) = (1088.0, 436.0, 100.0, 14.0);
    pub const MAP_CENTRE: (f64, f64) = (1138.0, 578.0);
    pub const MAP_RADIUS: f64 = 110.0;
    pub const MAP_BASE: (f64, f64) = (-57.0, 47.0);
    pub const MAP_BASE_RADIUS: f64 = 13.0;
    pub const MAP_CAMP: (f64, f64) = (37.0, -30.0);
    pub const MAP_CAMP_RADIUS: f64 = 35.0;
    pub const MAP_HUNTER_START: f64 = 52.0;
    pub const CARRIED_SIZE: f64 = 60.0;
    pub const CAMP_SPOT_WORLD: (f64, f64) = (260.0, 86.0);
    /// The cyan Recall column (G5 section 10.2): width, and height at full Recall progress.
    pub const COLUMN_SIZE: (f64, f64) = (180.0, 360.0);
    /// Its brightest alpha, at its foot in the middle.
    pub const COLUMN_ALPHA: f64 = 0.45;
    /// Height of a ground ellipse as a part of its width (the ground arc and the ring).
    pub const GROUND_FLAT: f64 = 0.42;
    /// Coins of the carried gold (G5 section 10.4): half width and half height of one coin,
    /// the rise from one coin to the next in a pile, the most coins in a pile, the gap
    /// between piles, and the highest y a coin may reach while the scout is in Camp or Recall.
    pub const COIN_HALF: (f64, f64) = (13.0, 5.0);
    pub const COIN_RISE: f64 = 5.0;
    pub const PILE_MAX: u32 = 5;
    pub const PILE_GAP: f64 = 2.0;
    pub const COIN_TOP_LIMIT: f64 = 130.0;
    /// The first pile stands this far left of the carried-gold text, its lowest coin this far
    /// above the text's base line.
    pub const COIN_LEFT: f64 = 18.0;
    pub const COIN_DROP: f64 = 8.0;

    /// The box of the time text at a size: right-aligned TIME_GAP left of the bar, as wide as
    /// `width`, one em high and centred on the bar.
    pub fn time_text_box(width: f64, size: f64) -> (f64, f64, f64, f64) {
        let right = TIME_BAR.0 - TIME_GAP;
        let cy = TIME_BAR.1 + TIME_BAR.3 / 2.0;
        (right - width, cy - size / 2.0, width, size)
    }

    /// Every fixed panel rectangle, with a name.
    pub fn panels() -> Vec<(&'static str, (f64, f64, f64, f64))> {
        let hex = (
            HEX_CENTRE.0 - HEX_SIZE.0 / 2.0,
            HEX_CENTRE.1 - HEX_SIZE.1 / 2.0,
            HEX_SIZE.0,
            HEX_SIZE.1,
        );
        let time_text = (
            TIME_BAR.0 - TIME_GAP - 90.0,
            TIME_BAR.1 + TIME_BAR.3 / 2.0 - TIME_SIZE_BIG / 2.0,
            90.0,
            TIME_SIZE_BIG,
        );
        vec![
            ("kept gold hexagon", hex),
            ("kept gold label", HEX_LABEL),
            ("time bar", TIME_BAR),
            ("time text", time_text),
            ("bank button", BANK),
            ("bank label", BANK_LABEL),
            ("bank key hint", BANK_HINT),
            ("bank bar", BANK_BAR),
            ("map box", MAP_BOX),
            ("map label", MAP_LABEL),
            (
                "map circle",
                (
                    MAP_CENTRE.0 - MAP_RADIUS,
                    MAP_CENTRE.1 - MAP_RADIUS,
                    2.0 * MAP_RADIUS,
                    2.0 * MAP_RADIUS,
                ),
            ),
        ]
    }
}

/// One character frame to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteDraw {
    pub clip: ClipId,
    pub frame: usize,
    /// World point of the clip's ground origin.
    pub at: P2,
    pub flip: bool,
    pub alpha: f64,
}

/// The hunter's lantern and eye glow, by distance only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HunterGlow {
    /// 0.0 far away (orange) .. 1.0 at the stop point (red).
    pub near: f64,
    pub pool_scale: f64,
    pub eye_scale: f64,
}

/// The always-on warning signs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warning {
    pub progress: f64,
    pub danger: f64,
    pub pulse: f64,
    /// Strength of the red edge band, 0..1.
    pub edge: f64,
    /// Ground arc radius (world px) and its alpha.
    pub arc_radius: f64,
    pub arc_alpha: f64,
}

/// The colour of the time text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeColour {
    Normal,
    White,
    Orange,
}

/// Carried gold over the scout's head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    pub gold: u32,
    pub coins: u32,
    /// 0.0 at the scout .. 1.0 at the kept-gold hexagon (Homeward).
    pub fly: f64,
}

/// Everything the renderer draws for one tick.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewState {
    /// World point at the top-left of the screen before zoom.
    pub cam: P2,
    pub zoom: f64,
    /// Whether the picture is held (Lost, near miss).
    pub hold: bool,
    pub scout: Option<SpriteDraw>,
    /// Red light on the scout (Lost), 0..1.
    pub scout_red: f64,
    pub hunter: Option<SpriteDraw>,
    pub hunter_glow: Option<HunterGlow>,
    /// Hunter run frame rule value (t - T + 2) mod 64 while it runs.
    pub hunter_t: Option<i64>,
    pub warning: Option<Warning>,
    /// Recall progress 0..1 for the cyan column behind the scout.
    pub recall_column: Option<f64>,
    /// Fill of the cyan bar under the bank button, 0..1.
    pub bank_bar: f64,
    pub bank_lit: bool,
    /// Cyan flash alpha (first ticks of Homeward).
    pub flash: f64,
    /// Ring from the scout's feet: radius in screen px and alpha.
    pub ring: Option<(f64, f64)>,
    pub score: u32,
    pub score_scale: f64,
    /// Time text, its size in px and colour; `None` on the result screen.
    pub time_text: Option<(String, f64, TimeColour)>,
    pub time_fraction: f64,
    pub carried: Option<Carried>,
    /// Map: the scout dot (screen) and, after the warning, the red dot and its ring pulse.
    pub map_scout: P2,
    pub map_hunter: Option<(P2, f64)>,
    /// Foot point G (world): the centre of the camp-spot ellipse, the ground arc, the Recall
    /// column and the Homeward ring (G5 section 10.1).
    pub ground: P2,
    /// Centre of the scout's soft shadow (world), when the scout is drawn.
    pub scout_shadow: Option<P2>,
}

/// Map a world point to the virtual screen.
pub fn to_screen(world: P2, cam: P2, zoom: f64) -> P2 {
    let p = world.sub(cam).scale(K);
    SCREEN_CENTRE.add(p.sub(SCREEN_CENTRE).scale(zoom))
}

/// Screen rectangle (x, y, w, h) of a frame cell drawn with its ground origin at `s.at`.
pub fn cell_dest(rig: &Rig, s: &SpriteDraw, cam: P2, zoom: f64) -> (f64, f64, f64, f64) {
    let d = rig.clip(s.clip);
    let a = to_screen(s.at, cam, zoom);
    let off = d.crop.sub(rig.origin(s.clip)).scale(d.bake * zoom);
    let (w, h) = (f64::from(d.cell.0) * zoom, f64::from(d.cell.1) * zoom);
    if s.flip {
        (a.x - off.x - w, a.y + off.y, w, h)
    } else {
        (a.x + off.x, a.y + off.y, w, h)
    }
}

pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Geometry derived from the frame data once.
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub rig: Rig,
    /// Ground origin of the scout's stop clip for each Outbound tick 0..59 (world).
    pub outbound: Vec<P2>,
    /// Ground origin of the standing clips (idle, pick, look) at the camp (section 3.1).
    pub camp_spot: P2,
    /// Unit direction the hunter moves in.
    pub hunter_dir: P2,
    /// Hunter pace, world px per tick.
    pub hunter_pace: f64,
    /// Where the hunter stops.
    pub hunter_stop: P2,
    /// Foot point G (world): the middle of the two ground points of the last stop frame drawn
    /// at S (G5 section 10), worked out from the foot data.
    pub ground: P2,
}

impl Stage {
    pub fn new(rig: Rig) -> Self {
        let stop = rig.clip(ClipId::ScoutStop);
        let last_stop = stop.frames - 1;
        let board = stop.board;
        // Stop frames: the last one stands at S; earlier ones are shifted back by the pushes
        // (x negated: the scout is drawn flipped).
        let stop_origin =
            |j: usize| CAMP_S.sub(stop.push_between(j, last_stop).flip_x().scale(board));
        let run_step = stop.run_step.unwrap_or_else(|| rig.step(ClipId::ScoutRun));
        let run_board = rig.clip(ClipId::ScoutRun).board;
        let run_ticks = OUTBOUND_TICKS as usize - stop.frames;
        let mut outbound = Vec::new();
        for t in 0..run_ticks {
            let back = run_step
                .flip_x()
                .scale(run_board * 3.0 * (run_ticks - t) as f64);
            outbound.push(stop_origin(0).sub(back));
        }
        for j in 0..stop.frames {
            outbound.push(stop_origin(j));
        }
        let f_stop = stop.feet[last_stop];
        let rel_stop = f_stop
            .left
            .mid(f_stop.right)
            .sub(rig.origin(ClipId::ScoutStop))
            .scale(board)
            .flip_x();
        let ground = CAMP_S.add(rel_stop);
        let camp_spot = {
            let f_idle = rig.clip(ClipId::ScoutIdle).feet[0];
            let rel_idle = f_idle
                .left
                .mid(f_idle.right)
                .sub(rig.origin(ClipId::ScoutIdle))
                .scale(rig.clip(ClipId::ScoutIdle).board)
                .flip_x();
            CAMP_S.add(rel_stop).sub(rel_idle)
        };
        let step = rig.step(ClipId::HunterRun);
        let hunter_dir = step.unit();
        let hunter_pace = step.len() * rig.clip(ClipId::HunterRun).board;
        let hunter_stop = CAMP_S.sub(hunter_dir.scale(HUNTER_STOP_DIST));
        Self {
            rig,
            outbound,
            camp_spot,
            hunter_dir,
            hunter_pace,
            hunter_stop,
            ground,
        }
    }

    /// Where the carried gold sits (screen): above the head of the last stop frame at S.
    pub fn carried_anchor(&self, cam: P2, zoom: f64) -> P2 {
        let s = self.last_stop(1.0);
        let (x, y, w, _) = cell_dest(&self.rig, &s, cam, zoom);
        P2::new(x + w / 2.0, y - 8.0)
    }

    /// The scout drawn at the camp with a standing clip.
    fn standing(&self, clip: ClipId, frame: usize, alpha: f64) -> SpriteDraw {
        SpriteDraw {
            clip,
            frame,
            at: self.camp_spot,
            flip: true,
            alpha,
        }
    }

    /// The last stop frame, standing at S.
    fn last_stop(&self, alpha: f64) -> SpriteDraw {
        SpriteDraw {
            clip: ClipId::ScoutStop,
            frame: self.rig.clip(ClipId::ScoutStop).frames - 1,
            at: CAMP_S,
            flip: true,
            alpha,
        }
    }

    /// The scout in Outbound tick `t` (0..59).
    pub fn outbound_scout(&self, t: u32) -> SpriteDraw {
        let run = self.rig.clip(ClipId::ScoutRun);
        let run_ticks = self.outbound.len() - self.rig.clip(ClipId::ScoutStop).frames;
        let t = (t as usize).min(self.outbound.len() - 1);
        let (clip, frame) = if t < run_ticks {
            (ClipId::ScoutRun, (3 * t) % run.frames)
        } else {
            (ClipId::ScoutStop, t - run_ticks)
        };
        SpriteDraw {
            clip,
            frame,
            at: self.outbound[t],
            flip: true,
            alpha: 1.0,
        }
    }

    /// The hunter `t` ticks after the warning, with `big_t` approach ticks.
    pub fn hunter_at(&self, t: u32, big_t: u32) -> (SpriteDraw, f64) {
        let (clip, frame, dist) = if t + HUNTER_STOP_FRAMES < big_t {
            let f = (i64::from(t) - i64::from(big_t) + 2).rem_euclid(HUNTER_RUN_FRAMES);
            (ClipId::HunterRun, f as usize, self.hunter_pace * f64::from(big_t - t))
        } else if t < big_t {
            (
                ClipId::HunterStop,
                (t + HUNTER_STOP_FRAMES - big_t) as usize,
                self.hunter_pace * f64::from(big_t - t),
            )
        } else if t < big_t + HUNTER_REACH_TICKS {
            (ClipId::HunterReach, 0, 0.0)
        } else {
            let last = self.rig.clip(ClipId::HunterLost).frames - 1;
            let f = ((t - big_t - HUNTER_REACH_TICKS) as usize).min(last);
            (ClipId::HunterLost, f, 0.0)
        };
        let at = self.hunter_stop.sub(self.hunter_dir.scale(dist));
        let fade_in = (f64::from(t + 1) / 9.0).min(1.0);
        (
            SpriteDraw {
                clip,
                frame,
                at,
                flip: false,
                alpha: fade_in,
            },
            dist,
        )
    }
}

fn glow(dist: f64) -> HunterGlow {
    let near = (1.0 - dist / GLOW_RANGE).clamp(0.0, 1.0);
    HunterGlow {
        near,
        pool_scale: 1.0 + 0.3 * near,
        eye_scale: 1.0 + 0.5 * near,
    }
}

/// Pulse of the warning: cos^2 of a phase that moves with the match clock; its period
/// shrinks from 0.8 s to 0.4 s as danger rises. Summed tick by tick from the warning.
fn pulse(t: u32, big_t: u32, strength: f64) -> f64 {
    let mut phase = 0.0;
    for k in 0..=t {
        let p = (f64::from(k) / f64::from(big_t)).min(1.0);
        let danger = smoothstep(0.15, 1.0, p) * strength;
        let period = 0.8 - 0.4 * danger;
        phase += 1.0 / (60.0 * period);
    }
    let c = (std::f64::consts::PI * phase).cos();
    c * c
}

fn zoom_after_hold(ticks_since_hold: u32) -> f64 {
    if ticks_since_hold < HOLD_TICKS {
        HOLD_ZOOM
    } else if ticks_since_hold < HOLD_TICKS + HOLD_EASE_TICKS {
        let u = f64::from(ticks_since_hold - HOLD_TICKS) / f64::from(HOLD_EASE_TICKS);
        1.0 + (HOLD_ZOOM - 1.0) * (1.0 - u) * (1.0 - u)
    } else {
        1.0
    }
}

/// Map path point at u (0 = base, 1 = camp): a wavy line.
pub fn map_path(u: f64) -> P2 {
    let c = P2::new(layout::MAP_CENTRE.0, layout::MAP_CENTRE.1);
    let base = c.add(P2::new(layout::MAP_BASE.0, layout::MAP_BASE.1));
    let camp = c.add(P2::new(layout::MAP_CAMP.0, layout::MAP_CAMP.1));
    let d = camp.sub(base);
    let normal = P2::new(-d.y, d.x).unit();
    base.add(d.scale(u))
        .add(normal.scale(8.0 * (u * std::f64::consts::TAU * 2.0).sin()))
}

/// Time left as m:ss (whole seconds, rounded up).
pub fn time_text(ticks_left: u32) -> String {
    let s = ticks_left.div_ceil(60);
    format!("{}:{:02}", s / 60, s % 60)
}

/// The drawing state of one tick. A pure function of the match: the same state gives the
/// same result, and the match is only read.
pub fn view_state(m: &Match, stage: &Stage) -> ViewState {
    let phase = m.phase();
    let pt = m.phase_timer();
    let plan = m.current_plan().copied();
    let mut v = ViewState {
        cam: VIEW_ORIGIN,
        zoom: 1.0,
        hold: false,
        scout: None,
        scout_red: 0.0,
        hunter: None,
        hunter_glow: None,
        hunter_t: None,
        warning: None,
        recall_column: None,
        bank_bar: 0.0,
        bank_lit: false,
        flash: 0.0,
        ring: None,
        score: m.score(),
        score_scale: 1.0,
        time_text: None,
        time_fraction: m.seconds_left() / 45.0,
        carried: None,
        map_scout: map_path(0.0),
        map_hunter: None,
        ground: stage.ground,
        scout_shadow: None,
    };
    // The clock that animations follow; it stands still during a hold.
    let mut anim_clock = m.clock();

    // The hunter, when its plan is fixed: ticks since the warning and the approach.
    let hunter_t = |ct: u32| plan.and_then(|p| ct.checked_sub(p.warning).map(|t| (t, p.approach)));

    match phase {
        Phase::Ready => {
            let n = stage.rig.clip(ClipId::ScoutIdle).frames;
            v.scout = Some(stage.standing(ClipId::ScoutIdle, m.clock() as usize % n, 1.0));
        }
        Phase::Over => {
            let n = stage.rig.clip(ClipId::ScoutIdle).frames;
            v.scout = Some(stage.standing(ClipId::ScoutIdle, m.clock() as usize % n, 1.0));
        }
        Phase::Outbound => {
            let u = f64::from(pt) / f64::from(OUTBOUND_TICKS - 1);
            v.cam = VIEW_ORIGIN.add(P2::new(OUTBOUND_SHIFT * (1.0 - u) * (1.0 - u), 0.0));
            v.scout = Some(stage.outbound_scout(pt));
            v.map_scout = map_path((f64::from(pt) / f64::from(OUTBOUND_TICKS)).min(1.0));
        }
        Phase::Camp | Phase::Recall => {
            let p = plan.expect("plan in camp");
            let ct = m.camp_timer();
            v.map_scout = map_path(1.0);
            if phase == Phase::Recall {
                v.scout = Some(stage.last_stop(1.0));
                let u = f64::from(pt) / f64::from(RECALL_TICKS);
                v.recall_column = Some(u);
                v.bank_bar = u;
                v.bank_lit = true;
            } else if ct >= p.warning {
                let look = stage.rig.clip(ClipId::ScoutLook).frames;
                let f = ((ct - p.warning) as usize).min(look - 1);
                v.scout = Some(stage.standing(ClipId::ScoutLook, f, 1.0));
            } else {
                let pick = stage.rig.clip(ClipId::ScoutPick).frames;
                let idle = stage.rig.clip(ClipId::ScoutIdle).frames;
                let f = ct as usize % (pick + idle);
                v.scout = Some(if f < pick {
                    stage.standing(ClipId::ScoutPick, f, 1.0)
                } else {
                    stage.standing(ClipId::ScoutIdle, f - pick, 1.0)
                });
            }
            if let Some((t, big_t)) = hunter_t(ct) {
                let (h, dist) = stage.hunter_at(t, big_t);
                v.hunter = Some(h);
                v.hunter_glow = Some(glow(dist));
                v.hunter_t = Some(i64::from(t));
                let progress = (f64::from(t) / f64::from(big_t)).min(1.0);
                let danger = smoothstep(0.15, 1.0, progress) * p.strength;
                let pl = pulse(t, big_t, p.strength);
                v.warning = Some(Warning {
                    progress,
                    danger,
                    pulse: pl,
                    edge: danger * (0.6 + 0.4 * pl) * 0.55,
                    arc_radius: (46.0 + 230.0 * (1.0 - progress)) * 1.5,
                    arc_alpha: 0.85 * p.strength,
                });
                let side = stage.hunter_dir.scale(-1.0);
                let d = layout::MAP_HUNTER_START * (1.0 - progress);
                v.map_hunter = Some((v.map_scout.add(side.scale(d)), pl));
            }
        }
        Phase::Homeward => {
            let p = plan.expect("plan in homeward");
            let ct = m.camp_timer();
            // Near miss: the hunter would have arrived NEAR_MISS_TICKS or less after the
            // end of Recall. The picture holds when it reaches the empty spot.
            let recall_end = m
                .recalls()
                .last()
                .filter(|r| r.sortie == m.sortie())
                .map(|r| r.camp_timer + RECALL_TICKS);
            let near_miss =
                recall_end.is_some_and(|e| p.arrival >= e && p.arrival - e <= NEAR_MISS_TICKS);
            let (ct_draw, pt_draw) = if near_miss && ct >= p.arrival {
                let since = ct - p.arrival;
                v.zoom = zoom_after_hold(since);
                if since < HOLD_TICKS {
                    v.hold = true;
                    anim_clock -= since;
                    (p.arrival, pt - since)
                } else {
                    (ct, pt)
                }
            } else {
                (ct, pt)
            };
            let fade = 1.0 - f64::from(pt_draw) / 18.0;
            if fade > 0.0 {
                v.scout = Some(stage.last_stop(fade));
                v.flash = 0.5 * fade;
                v.ring = Some((20.0 + 220.0 * (1.0 - fade), fade));
            }
            v.bank_lit = pt_draw < 24;
            v.bank_bar = 1.0;
            v.map_scout = map_path(1.0 - f64::from(pt_draw) / f64::from(HOMEWARD_TICKS));
            if let Some((t, big_t)) = hunter_t(ct_draw) {
                let (h, dist) = stage.hunter_at(t, big_t);
                v.hunter = Some(h);
                v.hunter_glow = Some(glow(dist));
                v.hunter_t = Some(i64::from(t));
            }
            let gold = m.carried_gold();
            if gold > 0 {
                v.carried = Some(Carried {
                    gold,
                    coins: (gold / 10).clamp(1, 14),
                    fly: f64::from(pt_draw) / f64::from(HOMEWARD_TICKS),
                });
            }
        }
        Phase::Lost => {
            let p = plan.expect("plan in lost");
            v.zoom = zoom_after_hold(pt);
            if pt < HOLD_TICKS {
                v.hold = true;
                anim_clock -= pt;
            }
            let scout_alpha = if pt < 6 {
                1.0
            } else {
                (1.0 - f64::from(pt - 6) / 24.0).max(0.0)
            };
            if scout_alpha > 0.0 {
                v.scout = Some(stage.last_stop(scout_alpha));
            }
            v.scout_red = (1.0 - f64::from(pt) / 24.0).max(0.0);
            v.map_scout = map_path(1.0);
            let (mut h, _) = stage.hunter_at(p.approach + pt, p.approach);
            let left = LOST_TICKS.saturating_sub(pt);
            h.alpha = (f64::from(left) / 24.0).min(1.0);
            v.hunter = Some(h);
            v.hunter_glow = Some(glow(0.0));
            v.hunter_t = Some(i64::from(p.approach + pt));
            v.map_hunter = Some((v.map_scout, 1.0));
        }
    }

    if matches!(phase, Phase::Camp | Phase::Recall) {
        let gold = m.carried_gold();
        if gold > 0 {
            v.carried = Some(Carried {
                gold,
                coins: (gold / 10).clamp(1, 14),
                fly: 0.0,
            });
        }
    }

    // Kept gold grows by 24% when it rises and settles in 0.5 s.
    if let Some((tick, _)) = m
        .events()
        .iter()
        .rev()
        .find(|(_, e)| matches!(e, crate::rules::Event::Kept { .. }))
    {
        let since = anim_clock.saturating_sub(*tick);
        if since < 30 {
            let u = f64::from(since) / 30.0;
            v.score_scale = 1.0 + 0.24 * (1.0 - u) * (1.0 - u);
        }
    }

    // Time left: hidden on the result screen; big and blinking in the last 10 s.
    if phase != Phase::Over {
        let left = MATCH_TICKS.saturating_sub(m.clock());
        let text = time_text(left);
        v.time_text = Some(if left <= 600 && phase != Phase::Ready {
            let c = if (anim_clock / 15) % 2 == 0 {
                TimeColour::White
            } else {
                TimeColour::Orange
            };
            (text, layout::TIME_SIZE_BIG, c)
        } else {
            (text, layout::TIME_SIZE, TimeColour::Normal)
        });
    }

    // The scout's soft shadow lies at G while it stands at the camp spot or at S; in Outbound
    // at the clip's ground origin plus (G - S), so it comes to G without a jump.
    v.scout_shadow = v.scout.map(|s| {
        if phase == Phase::Outbound {
            s.at.add(stage.ground.sub(CAMP_S))
        } else {
            stage.ground
        }
    });
    v
}

/// The coins of the carried gold (G5 section 10.4), as screen centres: one coin per 10 gold,
/// 1 to 14, in piles of at most 5. The first pile stands COIN_LEFT left of the text's left
/// edge `text_left`, its lowest coin COIN_DROP above the base line; each further pile stands
/// PILE_GAP to the left of the one before. `scale` shrinks everything (the flight to the
/// hexagon in Homeward).
pub fn coin_centres(text_left: f64, baseline: f64, coins: u32, scale: f64) -> Vec<P2> {
    let (hw, _) = layout::COIN_HALF;
    (0..coins)
        .map(|i| {
            let pile = i / layout::PILE_MAX;
            let level = i % layout::PILE_MAX;
            let x = text_left
                - layout::COIN_LEFT * scale
                - f64::from(pile) * (2.0 * hw + layout::PILE_GAP) * scale;
            let y = baseline - layout::COIN_DROP * scale - f64::from(level) * layout::COIN_RISE * scale;
            P2::new(x, y)
        })
        .collect()
}

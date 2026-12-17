//! Frontline Swap: the rules of one match (docs/spec/G7_frontline_swap_rules.md), with no
//! drawing, sound or window.
//!
//! Two units walk in a line, BIG and SMALL. Each hit lands on the unit in front; the unit
//! behind heals. One button swaps the two, which starts a crossing of 18 steps in which nobody
//! walks and a landing hit strikes both. A unit with no HP left is down for 180 steps. A match
//! is 2700 steps; the score is the distance walked with both units standing.
//!
//! All numbers are whole numbers: HP in tenths, distance in millimetres.

pub mod autoplay;
// G8: the match in a window. These files only use the rules; they change none.
pub mod board;
pub mod control;
pub mod window;

pub use autoplay::{play, play_with, Autoplayer};

/// Steps in a match (45 s at 60 steps a second).
pub const MATCH_STEPS: u32 = 2700;
/// Healing of the unit behind per step, in tenths of HP.
pub const HEAL: i32 = 2;
/// Distance walked per step, in mm.
pub const WALK_MM: u64 = 60;
/// Steps of a crossing (a swap).
pub const CROSSING_STEPS: u32 = 18;
/// Steps a fallen unit is down.
pub const DOWN_STEPS: u32 = 180;
/// Steps a hit is in view before it lands.
pub const VIEW_STEPS: u32 = 96;
/// The clock of the first hit (medium).
pub const FIRST_HIT_CLOCK: u32 = 90;
/// Where the cursor of the hit list starts.
pub const CURSOR_START: u32 = 216;
/// Every match has a big hit landing in this range of clocks.
pub const SURE_BIG_FROM: u32 = 480;
pub const SURE_BIG_TO: u32 = 600;
/// The clock of the extra big hit when the cursor jumps past `SURE_BIG_TO`.
pub const EXTRA_BIG_CLOCK: u32 = 540;

/// The default seed of this game (G7 check 11; a test keeps it fixed).
pub const DEFAULT_SEED: u64 = 2026;

/// One of the two units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unit {
    Big,
    Small,
}

impl Unit {
    /// Both units, BIG first.
    pub const BOTH: [Unit; 2] = [Unit::Big, Unit::Small];

    /// The other unit.
    pub fn other(self) -> Unit {
        match self {
            Unit::Big => Unit::Small,
            Unit::Small => Unit::Big,
        }
    }

    /// Full HP in tenths.
    pub fn full_hp(self) -> i32 {
        match self {
            Unit::Big => 1200,
            Unit::Small => 800,
        }
    }

    /// HP in tenths when the unit stands up again after a fall.
    pub fn stand_hp(self) -> i32 {
        match self {
            Unit::Big => 480,
            Unit::Small => 320,
        }
    }

    /// The name used in the reference file.
    pub fn name(self) -> &'static str {
        match self {
            Unit::Big => "BIG",
            Unit::Small => "SMALL",
        }
    }

    fn index(self) -> usize {
        match self {
            Unit::Big => 0,
            Unit::Small => 1,
        }
    }
}

/// The size of a hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HitSize {
    Small,
    Medium,
    Big,
}

impl HitSize {
    /// Damage in tenths of HP.
    pub fn damage(self) -> i32 {
        match self {
            HitSize::Small => 60,
            HitSize::Medium => 160,
            HitSize::Big => 380,
        }
    }
}

/// A hit and the clock at which it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hit {
    pub clock: u32,
    pub size: HitSize,
}

/// The phase of a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Walking,
    Over,
}

/// A fall, as noted when it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    pub clock: u32,
    pub unit: Unit,
    pub damage: i32,
    /// HP of the unit just before the hit.
    pub hp_before: i32,
    /// HP of the other unit at that moment, `None` when it is down.
    pub other_hp: Option<i32>,
    /// Whether a crossing was on.
    pub crossing: bool,
}

impl Fall {
    /// The spare of section 8: the other unit's HP minus the damage, if that is above 0.
    pub fn spare(&self) -> Option<i32> {
        self.other_hp.map(|hp| hp - self.damage).filter(|s| *s > 0)
    }
}

/// What happened, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Swapped,
    WastedPress,
    Landed { unit: Unit, damage: i32, crossing: bool },
    Blocked { unit: Unit, damage: i32 },
    Fell { unit: Unit },
    StoodUp { unit: Unit },
    MatchOver,
}

/// The small seeded generator of this part (SplitMix64).
#[derive(Clone, Debug)]
pub struct Generator {
    state: u64,
}

impl Generator {
    pub fn new(seed: u64) -> Generator {
        Generator { state: seed }
    }

    /// The next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number drawn evenly from 0..n (n > 0): values from the uneven top of the 64-bit range
    /// are drawn again.
    pub fn below(&mut self, n: u64) -> u64 {
        let limit = u64::MAX - u64::MAX % n;
        loop {
            let x = self.next_u64();
            if x < limit {
                return x % n;
            }
        }
    }
}

/// The hits of a match, made from its seed before it starts (section 6), by landing clock.
pub fn hits_for_seed(seed: u64) -> Vec<Hit> {
    let mut g = Generator::new(seed);
    let mut hits = vec![Hit {
        clock: FIRST_HIT_CLOCK,
        size: HitSize::Medium,
    }];
    let mut t = CURSOR_START;
    let mut sure_big_done = false;
    while t < MATCH_STEPS {
        let f = t * 1000 / MATCH_STEPS;
        let n = g.below(1000) as u32;
        let a = 90 + f * 260 / 1000;
        let b = a + 260 + f * 100 / 1000;
        let mut size = if n < a {
            HitSize::Big
        } else if n < b {
            HitSize::Medium
        } else {
            HitSize::Small
        };
        if !sure_big_done && t >= SURE_BIG_FROM {
            sure_big_done = true;
            if t <= SURE_BIG_TO {
                size = HitSize::Big;
            } else {
                hits.push(Hit {
                    clock: EXTRA_BIG_CLOCK,
                    size: HitSize::Big,
                });
            }
        }
        hits.push(Hit { clock: t, size });
        let step = g.below(30) as u32;
        t += 100 - f * 62 / 1000 + step;
    }
    hits
}

/// The counts a match keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub swaps: u32,
    pub wasted: u32,
    pub blocked: u32,
    /// Big hits taken in front with no crossing: BIG, SMALL.
    pub big_taken: [u32; 2],
}

/// What `Match::by_hand` sets up (G8 section 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandSetUp {
    pub seed: u64,
    pub clock: u32,
    pub front: Unit,
    /// HP in tenths, BIG first.
    pub hp: [i32; 2],
    /// The whole hit list; landing clocks rise strictly, from `clock` on.
    pub hits: Vec<Hit>,
}

/// One match of Frontline Swap.
#[derive(Clone, Debug)]
pub struct Match {
    seed: u64,
    phase: Phase,
    clock: u32,
    front: Unit,
    hp: [i32; 2],
    down: [u32; 2],
    crossing: u32,
    distance: u64,
    counts: Counts,
    falls: Vec<Fall>,
    hits: Vec<Hit>,
    next_hit: usize,
    /// Events since the last step: the presses before it and the step itself.
    events: Vec<Event>,
    /// Every event of the match with the clock at which it came.
    log: Vec<(u32, Event)>,
    clear_events: bool,
}

impl Match {
    /// A match in Ready with the hits of `seed`.
    pub fn new(seed: u64) -> Match {
        Match::with_hits(seed, hits_for_seed(seed))
    }

    /// A match in Ready with a given hit list (for tests of the edges). The landing clocks
    /// must rise strictly.
    pub fn with_hits(seed: u64, hits: Vec<Hit>) -> Match {
        assert!(
            hits.windows(2).all(|w| w[0].clock < w[1].clock),
            "landing clocks rise strictly"
        );
        Match {
            seed,
            phase: Phase::Ready,
            clock: 0,
            front: Unit::Small,
            hp: [Unit::Big.full_hp(), Unit::Small.full_hp()],
            down: [0, 0],
            crossing: 0,
            distance: 0,
            counts: Counts::default(),
            falls: Vec::new(),
            hits,
            next_hit: 0,
            events: Vec::new(),
            log: Vec::new(),
            clear_events: false,
        }
    }

    /// A match set up by hand (G8 section 4: the preview before the first match): in Walking
    /// at the clock of the set-up, both units standing with the HP of the set-up, the unit of
    /// the set-up in front, no crossing, counts and distance 0, and only the hits of the set-up.
    /// The normal start of a match (`Match::new` and the start press) never gives this; the
    /// rules after it are the same rules.
    pub fn by_hand(set_up: HandSetUp) -> Match {
        let HandSetUp {
            seed,
            clock,
            front,
            hp,
            hits,
        } = set_up;
        assert!(clock < MATCH_STEPS, "the clock of a set-up lies inside the match");
        for (unit, hp) in Unit::BOTH.into_iter().zip(hp) {
            assert!((1..=unit.full_hp()).contains(&hp), "a set-up unit stands with 1 to full HP");
        }
        assert!(
            hits.iter().all(|h| h.clock >= clock && h.clock < MATCH_STEPS),
            "the hits of a set-up land at its clock or later, inside the match"
        );
        let mut m = Match::with_hits(seed, hits);
        m.phase = Phase::Walking;
        m.clock = clock;
        m.front = front;
        m.hp = hp;
        m
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn clock(&self) -> u32 {
        self.clock
    }

    /// Steps left in the match.
    pub fn steps_left(&self) -> u32 {
        MATCH_STEPS - self.clock
    }

    pub fn front(&self) -> Unit {
        self.front
    }

    pub fn behind(&self) -> Unit {
        self.front.other()
    }

    pub fn hp(&self, unit: Unit) -> i32 {
        self.hp[unit.index()]
    }

    /// Steps the unit is still down (0 when it stands).
    pub fn down_time(&self, unit: Unit) -> u32 {
        self.down[unit.index()]
    }

    pub fn stands(&self, unit: Unit) -> bool {
        self.down[unit.index()] == 0
    }

    pub fn both_stand(&self) -> bool {
        self.stands(Unit::Big) && self.stands(Unit::Small)
    }

    /// Steps left of the crossing (0: no crossing).
    pub fn crossing(&self) -> u32 {
        self.crossing
    }

    /// Distance walked with both units standing, in mm.
    pub fn distance(&self) -> u64 {
        self.distance
    }

    pub fn counts(&self) -> Counts {
        self.counts
    }

    pub fn falls(&self) -> &[Fall] {
        &self.falls
    }

    /// The whole hit list of the match.
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    /// The hits in view: not landed yet and landing at clock + 96 or earlier, nearest first.
    pub fn hits_in_view(&self) -> &[Hit] {
        let rest = &self.hits[self.next_hit..];
        let n = rest
            .iter()
            .take_while(|h| h.clock <= self.clock + VIEW_STEPS)
            .count();
        &rest[..n]
    }

    /// Events since the last step, in order (the presses before it and the step).
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Every event of the match with the clock at which it came (a press counts at the clock
    /// of the step after it).
    pub fn log(&self) -> &[(u32, Event)] {
        &self.log
    }

    fn note(&mut self, e: Event) {
        if self.clear_events {
            self.events.clear();
            self.clear_events = false;
        }
        self.events.push(e);
        self.log.push((self.clock, e));
    }

    fn begin(&mut self) {
        if self.clear_events {
            self.events.clear();
            self.clear_events = false;
        }
    }

    fn swap(&mut self) {
        self.front = self.front.other();
        self.counts.swaps += 1;
        self.crossing = CROSSING_STEPS;
        self.note(Event::Swapped);
    }

    /// The one button (section 3).
    pub fn press(&mut self) {
        self.begin();
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Walking;
                // SMALL is in front in Ready, so the first swap puts BIG in front.
                self.swap();
            }
            Phase::Walking => {
                if self.both_stand() {
                    self.swap();
                } else {
                    self.counts.wasted += 1;
                    self.note(Event::WastedPress);
                }
            }
            Phase::Over => {}
        }
    }

    /// Strike one unit with a hit's damage (section 5).
    fn strike(&mut self, unit: Unit, damage: i32, crossing: bool, big: bool) {
        let i = unit.index();
        let before = self.hp[i];
        let other = unit.other();
        let other_hp = self.stands(other).then(|| self.hp[other.index()]);
        self.hp[i] -= damage;
        self.note(Event::Landed {
            unit,
            damage,
            crossing,
        });
        if !crossing && big {
            self.counts.big_taken[i] += 1;
        }
        if self.hp[i] <= 0 {
            self.hp[i] = 0;
            self.down[i] = DOWN_STEPS;
            self.falls.push(Fall {
                clock: self.clock,
                unit,
                damage,
                hp_before: before,
                other_hp,
                crossing,
            });
            self.note(Event::Fell { unit });
        } else if !crossing && big {
            self.counts.blocked += 1;
            self.note(Event::Blocked { unit, damage });
        }
    }

    /// One step (section 4). Does nothing in Ready or Over.
    pub fn step(&mut self) {
        self.begin();
        if self.phase != Phase::Walking {
            return;
        }
        let c = self.clock;
        // 1. A crossing is noted, then 1 is taken off its steps left.
        let crossing = self.crossing > 0;
        if crossing {
            self.crossing -= 1;
        }
        // 2. Down times; at 0 the unit stands up.
        for unit in Unit::BOTH {
            let i = unit.index();
            if self.down[i] > 0 {
                self.down[i] -= 1;
                if self.down[i] == 0 {
                    self.hp[i] = unit.stand_hp();
                    self.note(Event::StoodUp { unit });
                }
            }
        }
        // 3. The one behind takes the front when the front unit is down.
        if !self.stands(self.front) && self.stands(self.behind()) {
            self.front = self.behind();
        }
        // 4. The unit behind heals.
        let behind = self.behind();
        if self.stands(behind) && !crossing {
            let i = behind.index();
            self.hp[i] = (self.hp[i] + HEAL).min(behind.full_hp());
        }
        // 5. The hit landing at c.
        if let Some(hit) = self.hits.get(self.next_hit).copied() {
            if hit.clock == c {
                self.next_hit += 1;
                let damage = hit.size.damage();
                let big = hit.size == HitSize::Big;
                if crossing {
                    for unit in Unit::BOTH {
                        if self.stands(unit) {
                            self.strike(unit, damage, true, big);
                        }
                    }
                } else if self.stands(self.front) {
                    self.strike(self.front, damage, false, big);
                }
            }
        }
        // 6. Walking.
        if self.both_stand() && !crossing {
            self.distance += WALK_MM;
        }
        // 7. The clock.
        self.clock = c + 1;
        if self.clock == MATCH_STEPS {
            self.phase = Phase::Over;
            self.note(Event::MatchOver);
        }
        self.clear_events = true;
    }
}

/// What the result screen says about the falls (section 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixLine {
    /// Case 1: the hit landed in the middle of a swap.
    Crossing(Fall),
    /// Case 2: the other unit could have taken it.
    Other(Fall),
    /// Case 3: nobody could take it.
    Nobody(Fall),
    /// No fall: both walked the whole way.
    NoFall,
}

impl FixLine {
    /// The `fix` field of the reference file: kind, unit, damage, clock.
    pub fn code(&self) -> String {
        match self {
            FixLine::Crossing(f) => format!("crossing:{}:{}:{}", f.unit.name(), f.damage, f.clock),
            FixLine::Other(f) => format!("other:{}:{}:{}", f.unit.name(), f.damage, f.clock),
            FixLine::Nobody(f) => format!("nobody:{}:{}:{}", f.unit.name(), f.damage, f.clock),
            FixLine::NoFall => "none:-:0:0".to_string(),
        }
    }
}

/// The fall to show: the one with the largest spare; on equal spares, or when no fall has a
/// spare, the earlier one.
pub fn shown_fall(falls: &[Fall]) -> Option<Fall> {
    let mut best: Option<(Fall, Option<i32>)> = None;
    for f in falls {
        let s = f.spare();
        best = match best {
            None => Some((*f, s)),
            Some((bf, bs)) => {
                if s.is_some() && s > bs {
                    Some((*f, s))
                } else {
                    Some((bf, bs))
                }
            }
        };
    }
    best.map(|(f, _)| f)
}

/// The fix line of a match (section 8).
pub fn fix_line(m: &Match) -> FixLine {
    match shown_fall(m.falls()) {
        None => FixLine::NoFall,
        Some(f) if f.crossing => FixLine::Crossing(f),
        Some(f) if f.spare().is_some() => FixLine::Other(f),
        Some(f) => FixLine::Nobody(f),
    }
}

/// The "to the best" line (section 8): the distance against the best earlier distance for
/// the same seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BestLine {
    FirstMatch,
    NewBest { by: u64 },
    Same,
    Below { by: u64 },
}

pub fn best_line(distance: u64, best_before: Option<u64>) -> BestLine {
    match best_before {
        None => BestLine::FirstMatch,
        Some(b) if distance > b => BestLine::NewBest { by: distance - b },
        Some(b) if distance == b => BestLine::Same,
        Some(b) => BestLine::Below { by: b - distance },
    }
}

/// The default seed rule of check 11: 2026 if 10 x Mash < Idle < Planner holds on it
/// (distances), else the smallest seed in 2027..=3026 where it holds.
pub fn choose_default_seed() -> Option<u64> {
    let holds = |seed: u64| {
        let idle = play(seed, Autoplayer::Idle).distance();
        let mash = play(seed, Autoplayer::Mash).distance();
        let planner = play(seed, Autoplayer::Planner).distance();
        10 * mash < idle && idle < planner
    };
    std::iter::once(2026).chain(2027..=3026).find(|&s| holds(s))
}

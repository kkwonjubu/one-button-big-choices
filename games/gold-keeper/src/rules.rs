//! One Gold Keeper match: phases, ticks, gold, the end of the match and what it reports.

use crate::plan::{gold_at, Plan};
use crate::{
    HOMEWARD_TICKS, LOST_TICKS, MATCH_TICKS, OUTBOUND_TICKS, RECALL_TICKS, TICKS_PER_SECOND,
};

/// The phase of the match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Outbound,
    Camp,
    Recall,
    Homeward,
    Lost,
    Over,
}

/// Something that happened, with the tick of the match clock it happened on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Gold reached the base and was added to the score.
    Kept { sortie: u32, gold: u32 },
    /// The hunter reached the scout; the gold is lost.
    Reached { sortie: u32, gold: u32 },
    /// A press that did nothing (Outbound, Recall, Homeward or Lost).
    WastedPress,
    /// Gold carried when the match ended; it is not kept.
    Expired { sortie: u32, gold: u32 },
    /// The match has ended.
    MatchOver,
}

/// A press, with the clock when its step began and the phase at that moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press {
    pub tick: u32,
    pub phase: Phase,
}

/// How a recall ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Still on the way when this was read.
    Pending,
    Kept,
    Reached,
    Expired,
}

/// One recall press in the camp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recall {
    pub sortie: u32,
    /// Match clock when the press came.
    pub press_tick: u32,
    /// Camp timer at the press.
    pub camp_timer: u32,
    pub strength: f64,
    /// Ticks since the warning, or `None` if the press came before the warning.
    pub since_warning: Option<u32>,
    /// Gold fixed at the press.
    pub gold: u32,
    /// Ticks from the press to the hunter's arrival.
    pub to_arrival: u32,
    pub outcome: Outcome,
}

/// Whether a loss came from the hunter or from the end of the match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossKind {
    Reached,
    Expired,
}

/// How long after the warning the press came, or the hunter arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossTiming {
    /// A recall was pressed this many ticks after the warning (negative: before it).
    Press { after_warning: i64 },
    /// No recall; the hunter arrived this many ticks after the warning.
    Hunter { after_warning: u32 },
    /// No recall and no hunter: the gold expired in the camp.
    None,
}

/// The single largest loss of the match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorstLoss {
    pub tick: u32,
    pub sortie: u32,
    pub gold: u32,
    pub kind: LossKind,
    pub recall_pressed: bool,
    pub timing: LossTiming,
}

/// The counts of a match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub sorties: u32,
    pub kept: u32,
    /// The hunter reached the scout (in Camp or Recall). Expiry is not counted here.
    pub reached: u32,
    /// 1 if gold was carried when the match ended, else 0.
    pub expired: u32,
    pub wasted: u32,
    /// The biggest single loss in gold (reached or expired).
    pub biggest_loss: u32,
}

impl Counts {
    /// Total losses: reached + expired.
    pub fn losses(&self) -> u32 {
        self.reached + self.expired
    }
}

/// One match of Gold Keeper.
#[derive(Clone, Debug)]
pub struct Match {
    seed: u64,
    phase: Phase,
    clock: u32,
    waited: u32,
    phase_timer: u32,
    camp_timer: u32,
    sortie: u32,
    plan: Option<Plan>,
    fixed_gold: u32,
    score: u32,
    events: Vec<(u32, Event)>,
    presses: Vec<Press>,
    recalls: Vec<Recall>,
    counts: Counts,
    worst: Option<WorstLoss>,
    end_phase: Option<Phase>,
}

impl Match {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            phase: Phase::Ready,
            clock: 0,
            waited: 0,
            phase_timer: 0,
            camp_timer: 0,
            sortie: 0,
            plan: None,
            fixed_gold: 0,
            score: 0,
            events: Vec::new(),
            presses: Vec::new(),
            recalls: Vec::new(),
            counts: Counts::default(),
            worst: None,
            end_phase: None,
        }
    }

    /// Advance the match by one step. `pressed` says whether the button was pressed in this
    /// tick. The press is handled first, then time moves on (section 2.1 of the spec).
    pub fn step(&mut self, pressed: bool) {
        match self.phase {
            Phase::Over => return,
            Phase::Ready => {
                if pressed {
                    // The start press: it begins the first sortie and does not move the clock.
                    self.presses.push(Press {
                        tick: self.clock,
                        phase: Phase::Ready,
                    });
                    self.start_sortie();
                } else {
                    self.waited += 1;
                }
                return;
            }
            _ => {}
        }

        // 1. The press, in the phase the step began in.
        if pressed {
            self.presses.push(Press {
                tick: self.clock,
                phase: self.phase,
            });
            if self.phase == Phase::Camp {
                self.recall();
            } else {
                self.counts.wasted += 1;
                self.events.push((self.clock, Event::WastedPress));
            }
        }

        // 2. The clock and the phase timers move on by one tick.
        self.clock += 1;
        self.phase_timer += 1;
        if matches!(self.phase, Phase::Camp | Phase::Recall | Phase::Homeward) {
            // In Homeward the camp timer runs on for the drawing only.
            self.camp_timer += 1;
        }

        // 3. The phase is checked.
        match self.phase {
            Phase::Outbound => {
                if self.phase_timer >= OUTBOUND_TICKS {
                    self.plan = Some(Plan::new(self.seed, self.sortie));
                    self.phase = Phase::Camp;
                    self.phase_timer = 0;
                    self.camp_timer = 0;
                }
            }
            Phase::Camp => {
                let arrival = self.plan().arrival;
                if self.camp_timer >= arrival {
                    let gold = gold_at(self.camp_timer);
                    let approach = self.plan().approach;
                    self.hunter_reaches(gold, false, LossTiming::Hunter { after_warning: approach });
                }
            }
            Phase::Recall => {
                let arrival = self.plan().arrival;
                if self.camp_timer >= arrival {
                    let gold = self.fixed_gold;
                    let timing = self.press_timing();
                    self.set_last_recall_outcome(Outcome::Reached);
                    self.hunter_reaches(gold, true, timing);
                } else if self.phase_timer >= RECALL_TICKS {
                    self.phase = Phase::Homeward;
                    self.phase_timer = 0;
                }
            }
            Phase::Homeward => {
                if self.phase_timer >= HOMEWARD_TICKS {
                    let gold = self.fixed_gold;
                    self.score += gold;
                    self.counts.kept += 1;
                    self.events.push((
                        self.clock,
                        Event::Kept {
                            sortie: self.sortie,
                            gold,
                        },
                    ));
                    self.set_last_recall_outcome(Outcome::Kept);
                    self.fixed_gold = 0;
                    self.next_sortie();
                }
            }
            Phase::Lost => {
                if self.phase_timer >= LOST_TICKS {
                    self.next_sortie();
                }
            }
            Phase::Ready | Phase::Over => {}
        }

        // 4. The end of the match.
        if self.clock >= MATCH_TICKS {
            self.end_match();
        }
    }

    fn start_sortie(&mut self) {
        self.sortie += 1;
        self.counts.sorties += 1;
        self.phase = Phase::Outbound;
        self.phase_timer = 0;
        self.camp_timer = 0;
        self.fixed_gold = 0;
        self.plan = None;
    }

    fn next_sortie(&mut self) {
        if self.clock < MATCH_TICKS {
            self.start_sortie();
        } else {
            // The match ends on this tick; no new sortie starts.
            self.phase = Phase::Outbound;
            self.plan = None;
            self.fixed_gold = 0;
        }
    }

    fn recall(&mut self) {
        let plan = *self.plan();
        let gold = gold_at(self.camp_timer);
        self.fixed_gold = gold;
        self.recalls.push(Recall {
            sortie: self.sortie,
            press_tick: self.clock,
            camp_timer: self.camp_timer,
            strength: plan.strength,
            since_warning: self.camp_timer.checked_sub(plan.warning),
            gold,
            to_arrival: plan.arrival - self.camp_timer,
            outcome: Outcome::Pending,
        });
        self.phase = Phase::Recall;
        self.phase_timer = 0;
    }

    fn press_timing(&self) -> LossTiming {
        let plan = self.plan();
        let recall = self.recalls.last().expect("a recall was pressed");
        LossTiming::Press {
            after_warning: i64::from(recall.camp_timer) - i64::from(plan.warning),
        }
    }

    fn set_last_recall_outcome(&mut self, outcome: Outcome) {
        if let Some(r) = self.recalls.last_mut() {
            if r.sortie == self.sortie {
                r.outcome = outcome;
            }
        }
    }

    fn hunter_reaches(&mut self, gold: u32, recall_pressed: bool, timing: LossTiming) {
        self.counts.reached += 1;
        self.events.push((
            self.clock,
            Event::Reached {
                sortie: self.sortie,
                gold,
            },
        ));
        self.note_loss(gold, LossKind::Reached, recall_pressed, timing);
        self.fixed_gold = 0;
        self.phase = Phase::Lost;
        self.phase_timer = 0;
    }

    fn note_loss(&mut self, gold: u32, kind: LossKind, recall_pressed: bool, timing: LossTiming) {
        self.counts.biggest_loss = self.counts.biggest_loss.max(gold);
        let bigger = match self.worst {
            None => true,
            // If two are equal, the earlier one stays.
            Some(w) => gold > w.gold,
        };
        if bigger {
            self.worst = Some(WorstLoss {
                tick: self.clock,
                sortie: self.sortie,
                gold,
                kind,
                recall_pressed,
                timing,
            });
        }
    }

    fn end_match(&mut self) {
        self.end_phase = Some(self.phase);
        let recall_pressed = matches!(self.phase, Phase::Recall | Phase::Homeward);
        if recall_pressed {
            // No recall stays Pending after the match: one still on the way expires, also
            // with 0 gold. Only gold above 0 is an expiry event, a count and a loss.
            self.set_last_recall_outcome(Outcome::Expired);
        }
        let carried = self.carried_gold();
        if carried > 0 {
            let timing = if recall_pressed {
                self.press_timing()
            } else {
                LossTiming::None
            };
            self.counts.expired = 1;
            self.events.push((
                self.clock,
                Event::Expired {
                    sortie: self.sortie,
                    gold: carried,
                },
            ));
            self.note_loss(carried, LossKind::Expired, recall_pressed, timing);
        }
        self.fixed_gold = 0;
        self.phase = Phase::Over;
        self.phase_timer = 0;
        self.events.push((self.clock, Event::MatchOver));
    }

    fn plan(&self) -> &Plan {
        self.plan.as_ref().expect("the plan is fixed in the camp")
    }

    // ---- What the match reports ----

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn is_over(&self) -> bool {
        self.phase == Phase::Over
    }

    /// Ticks of match clock since the start press.
    pub fn clock(&self) -> u32 {
        self.clock
    }

    /// Ticks waited before the start press.
    pub fn waited(&self) -> u32 {
        self.waited
    }

    /// Ticks spent in the current phase.
    pub fn phase_timer(&self) -> u32 {
        self.phase_timer
    }

    /// Camp timer of the current sortie (it keeps running through Recall and Homeward).
    pub fn camp_timer(&self) -> u32 {
        self.camp_timer
    }

    /// The current sortie number (0 before the start press).
    pub fn sortie(&self) -> u32 {
        self.sortie
    }

    /// The plan of the current sortie, once it is fixed at the end of Outbound.
    pub fn current_plan(&self) -> Option<&Plan> {
        self.plan.as_ref()
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn events(&self) -> &[(u32, Event)] {
        &self.events
    }

    pub fn presses(&self) -> &[Press] {
        &self.presses
    }

    /// Presses after the start press, while the match clock runs.
    pub fn match_presses(&self) -> usize {
        self.presses.iter().filter(|p| p.phase != Phase::Ready).count()
    }

    pub fn recalls(&self) -> &[Recall] {
        &self.recalls
    }

    pub fn counts(&self) -> Counts {
        self.counts
    }

    pub fn worst_loss(&self) -> Option<WorstLoss> {
        self.worst
    }

    /// The phase the match was in on its last tick, before it became Over.
    pub fn end_phase(&self) -> Option<Phase> {
        self.end_phase
    }

    /// Seconds left in the match.
    pub fn seconds_left(&self) -> f64 {
        f64::from(MATCH_TICKS.saturating_sub(self.clock)) / f64::from(TICKS_PER_SECOND)
    }

    /// Gold carried now: the formula in Camp, the fixed gold in Recall and Homeward.
    pub fn carried_gold(&self) -> u32 {
        match self.phase {
            Phase::Camp => gold_at(self.camp_timer),
            Phase::Recall | Phase::Homeward => self.fixed_gold,
            _ => 0,
        }
    }

    /// Whether the warning shows now (Camp or Recall, at or after the warning tick).
    pub fn warning_shown(&self) -> bool {
        match (self.phase, self.plan.as_ref()) {
            (Phase::Camp | Phase::Recall, Some(p)) => self.camp_timer >= p.warning,
            _ => false,
        }
    }

    /// The hunter's progress from 0.0 (warning) to 1.0 (arrival), in Camp or Recall after the
    /// warning. In Homeward the same progress runs on for the drawing only; it changes nothing.
    pub fn hunter_progress(&self) -> Option<f64> {
        let plan = self.plan.as_ref()?;
        match self.phase {
            Phase::Camp | Phase::Recall | Phase::Homeward if self.camp_timer >= plan.warning => {
                let p = f64::from(self.camp_timer - plan.warning) / f64::from(plan.approach);
                Some(p.min(1.0))
            }
            _ => None,
        }
    }
}

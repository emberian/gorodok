//! Two-faced `SealedPercept` (`InhabitantPercept` + engine-private `ObservationSeal`),
//! viewer-local gap-free `ResidentPerceptLog`, and anti-pointer-leak `PrivateMemory`
//! (Wilson 1998).
//!
//! Epistemic boundary invariants:
//! 1. **Zero Hidden Pointers**: `InhabitantPercept` contains zero `ResidentId`, `ThingId`,
//!    `PlaceId`, `PortalId`, `BittingId`, or `EventId` values.
//! 2. **Physical Resolution Thresholds**:
//!    - `VisualActorCue::recognized_name` is `Some` iff `face_clarity >= 0.72`.
//!    - `ObservedSealCue::IntactWax::resolved_mark` is `Some` iff observer holds `SealLoupe`
//!      and `light_level >= 0.55`.
//!    - `ObjectFacetCue::cord_nicked` is `Some` iff under close/loupe inspection (`light_level >= 0.55`).
//!    - `ObjectFacetCue::inscription_text` is `Some` iff accessible and `light_level >= 0.45`.
//!    - Both wrong key bitting and jammed/locked containers produce identical `TactileOutcome::Resisted`.
//! 3. **Gap-Free Viewer-Local Sequence**: `PerceptSeq(0, 1, 2, ...)` increments strictly on
//!    events observed by that resident, leaking zero side-channel counts of unobserved world events.

use crate::hash::{Digest32, Hasher};
use crate::ledger::{
    DieMarkId, EventId, ImpressionSpec, LedgerKey, SealFacet, ThingId, ThingKind, ThingState,
};
use crate::phoneme::{BandAttenuation, PhonemeLattice};
use crate::russian::ActionPredicate;
use std::collections::BTreeMap;

pub const REFERENCE_DIE: &str = "образцовая матрица";

pub const FACE_RECOGNITION_CLARITY_MIN: f32 = 0.72;
pub const LOUPE_SEAL_LIGHT_MIN: f32 = 0.55;
pub const INSCRIPTION_READ_LIGHT_MIN: f32 = 0.45;
pub const UNKNOWN_CANDIDATE_NAME: &'static str = "неизвестный";

// ============================================================================
// Viewer-Local Sequence & Perceptual Cue Types (Zero World IDs)
// ============================================================================

/// Viewer-local monotone sequence `0, 1, 2, ...` with no gaps when unobserved world events commit.
#[derive(borsh::BorshSerialize, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct PerceptSeq(pub u32);

/// Viewer-local perceptual mention token indexing an actor or speaker cue inside a percept.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct MentionId {
    pub seq: PerceptSeq,
    pub cue_index: u16,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum DayPart {
    Dawn,
    Morning,
    Midday,
    Dusk,
    Night,
}

impl DayPart {
    pub fn observe(true_day_part: DayPart, sky_or_bell_observable: bool) -> Option<DayPart> {
        if sky_or_bell_observable {
            Some(true_day_part)
        } else {
            None
        }
    }

    fn tag(self) -> u8 {
        match self {
            DayPart::Dawn => 1,
            DayPart::Morning => 2,
            DayPart::Midday => 3,
            DayPart::Dusk => 4,
            DayPart::Night => 5,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct PlaceCue {
    pub archetype: &'static str,
    pub indoor: bool,
    pub light_level: f32,
}

impl PlaceCue {
    pub fn hash_into(&self, h: &mut Hasher) {
        h.field_str(self.archetype);
        h.u8(u8::from(self.indoor));
        h.f32_canon(self.light_level);
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PitchRegister {
    Unmeasured,
    LowBass,
    Baritone,
    TenorContralto,
    HighSoprano,
}

impl PitchRegister {
    pub fn ordinal_index(self) -> i32 {
        match self {
            PitchRegister::Unmeasured => -1,
            PitchRegister::LowBass => 0,
            PitchRegister::Baritone => 1,
            PitchRegister::TenorContralto => 2,
            PitchRegister::HighSoprano => 3,
        }
    }

    fn tag(self) -> u8 {
        match self {
            PitchRegister::Unmeasured => 0,
            PitchRegister::LowBass => 1,
            PitchRegister::Baritone => 2,
            PitchRegister::TenorContralto => 3,
            PitchRegister::HighSoprano => 4,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum RelativeDirection {
    SameRoom,
    ThroughShutterOrWindow,
    ThroughDoorway,
    DistantExterior,
}

impl RelativeDirection {
    fn tag(self) -> u8 {
        match self {
            RelativeDirection::SameRoom => 1,
            RelativeDirection::ThroughShutterOrWindow => 2,
            RelativeDirection::ThroughDoorway => 3,
            RelativeDirection::DistantExterior => 4,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct VisualActorCue {
    pub coat: &'static str,
    pub stature: &'static str,
    pub face_clarity: f32,
    /// `Some` ONLY when `face_clarity >= 0.72`.
    pub recognized_name: Option<&'static str>,
    pub speaking_now: bool,
}

impl VisualActorCue {
    /// Projects an actor's visual appearance through optical clarity (`0.0..=1.0`), redacting
    /// `recognized_name` whenever `face_clarity < FACE_RECOGNITION_CLARITY_MIN` (`0.72`).
    pub fn observe(
        true_name: &'static str,
        coat: &'static str,
        stature: &'static str,
        face_clarity: f32,
        speaking_now: bool,
    ) -> Self {
        let clarity = face_clarity.clamp(0.0, 1.0);
        let recognized_name = if clarity >= FACE_RECOGNITION_CLARITY_MIN {
            Some(true_name)
        } else {
            None
        };
        Self {
            coat,
            stature,
            face_clarity: clarity,
            recognized_name,
            speaking_now,
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.field_str(self.coat);
        h.field_str(self.stature);
        h.f32_canon(self.face_clarity);
        match self.recognized_name {
            Some(name) => {
                h.u8(1);
                h.field_str(name);
            }
            None => h.u8(0),
        }
        h.u8(u8::from(self.speaking_now));
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ObservedSealCue {
    Unsealed,
    IntactWax {
        /// `Some` ONLY when the observer holds `SealLoupe` and `light_level >= 0.55`.
        resolved_mark: Option<DieMarkId>,
    },
}

impl ObservedSealCue {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            ObservedSealCue::Unsealed => h.u8(0),
            ObservedSealCue::IntactWax { resolved_mark } => {
                h.u8(1);
                match resolved_mark {
                    Some(m) => {
                        h.u8(1);
                        h.u32(m.0);
                    }
                    None => h.u8(0),
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ObjectFacetCue {
    pub apparent_kind: &'static str,
    pub mouth_open: Option<bool>,
    pub seal: Option<ObservedSealCue>,
    /// `Some` ONLY under close/loupe inspection (`close_inspection && holds_seal_loupe && light_level >= 0.55`).
    pub cord_nicked: Option<bool>,
    /// `Some(None)` when a broken seal wax remnant is seen without loupe/light resolution;
    /// `Some(Some(mark))` when resolved with `SealLoupe` and `light_level >= 0.55`;
    /// `None` for non-remnants or non-broken-seal wax impressions (never leaks `BittingId`!).
    pub broken_remnant_mark: Option<Option<DieMarkId>>,
    /// `Some` ONLY when open/accessible and `light_level >= 0.45`.
    pub inscription_text: Option<&'static str>,
}

impl ObjectFacetCue {
    /// Projects a physical `ThingState` into an observer's `ObjectFacetCue` strictly enforcing
    /// light, loupe, close-inspection, and accessibility thresholds while stripping `ThingId`
    /// and `BittingId`.
    pub fn observe_thing(
        thing: &ThingState,
        light_level: f32,
        holds_seal_loupe: bool,
        close_inspection: bool,
        accessible: bool,
    ) -> Option<Self> {
        if light_level < 0.05 {
            return None;
        }
        let loupe_resolved = holds_seal_loupe && light_level >= LOUPE_SEAL_LIGHT_MIN;
        let close_loupe = close_inspection && loupe_resolved;

        match &thing.kind {
            ThingKind::Container {
                open,
                seal,
                cord_nicked,
                ..
            } => {
                let mouth_open = if light_level >= 0.15 {
                    Some(*open)
                } else {
                    None
                };
                let obs_seal = if light_level >= 0.20 {
                    Some(match *seal {
                        SealFacet::Unsealed => ObservedSealCue::Unsealed,
                        SealFacet::Sealed { mark, .. } => ObservedSealCue::IntactWax {
                            resolved_mark: if loupe_resolved { Some(mark) } else { None },
                        },
                    })
                } else {
                    None
                };
                let obs_nicked = if close_loupe {
                    Some(*cord_nicked)
                } else {
                    None
                };
                Some(Self {
                    apparent_kind: thing.apparent_kind,
                    mouth_open,
                    seal: obs_seal,
                    cord_nicked: obs_nicked,
                    broken_remnant_mark: None,
                    inscription_text: None,
                })
            }
            ThingKind::WaxRemnant {
                impression,
                broken_seal,
                ..
            } => {
                let broken_remnant_mark = match (*broken_seal, *impression) {
                    (true, ImpressionSpec::SealMark(mark)) if light_level >= 0.20 => {
                        Some(if loupe_resolved { Some(mark) } else { None })
                    }
                    _ => None,
                };
                Some(Self {
                    apparent_kind: thing.apparent_kind,
                    mouth_open: None,
                    seal: None,
                    cord_nicked: None,
                    broken_remnant_mark,
                    inscription_text: None,
                })
            }
            ThingKind::Document { inscription } => {
                let inscription_text = if accessible && light_level >= INSCRIPTION_READ_LIGHT_MIN {
                    Some(*inscription)
                } else {
                    None
                };
                Some(Self {
                    apparent_kind: thing.apparent_kind,
                    mouth_open: None,
                    seal: None,
                    cord_nicked: None,
                    broken_remnant_mark: None,
                    inscription_text,
                })
            }
            ThingKind::SealDie { mark } => Some(Self {
                apparent_kind: thing.apparent_kind,
                mouth_open: None,
                seal: if accessible && (holds_seal_loupe || light_level >= 0.55) {
                    Some(ObservedSealCue::IntactWax { resolved_mark: Some(*mark) })
                } else {
                    None
                },
                cord_nicked: None,
                broken_remnant_mark: None,
                inscription_text: None,
            }),
            ThingKind::KeyMetal { .. }
            | ThingKind::WaxStock { .. }
            | ThingKind::SilverPouch { .. }
            | ThingKind::Tool { .. } => Some(Self {
                apparent_kind: thing.apparent_kind,
                mouth_open: None,
                seal: None,
                cord_nicked: None,
                broken_remnant_mark: None,
                inscription_text: None,
            }),
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.field_str(self.apparent_kind);
        match self.mouth_open {
            Some(b) => {
                h.u8(1);
                h.u8(u8::from(b));
            }
            None => h.u8(0),
        }
        match self.seal {
            Some(s) => {
                h.u8(1);
                s.hash_into(h);
            }
            None => h.u8(0),
        }
        match self.cord_nicked {
            Some(b) => {
                h.u8(1);
                h.u8(u8::from(b));
            }
            None => h.u8(0),
        }
        match self.broken_remnant_mark {
            None => h.u8(0),
            Some(None) => h.u8(1),
            Some(Some(m)) => {
                h.u8(2);
                h.u32(m.0);
            }
        }
        match self.inscription_text {
            Some(txt) => {
                h.u8(1);
                h.field_str(txt);
            }
            None => h.u8(0),
        }
    }
}

fn action_predicate_tag(p: ActionPredicate) -> u8 {
    match p {
        ActionPredicate::Open => 1,
        ActionPredicate::Take => 2,
        ActionPredicate::BreakSeal => 3,
        ActionPredicate::SealIntact => 4,
        ActionPredicate::Carry => 5,
        ActionPredicate::Leave => 6,
        ActionPredicate::Nurse => 7,
        ActionPredicate::Pour => 8,
        ActionPredicate::Cut => 9,
        ActionPredicate::Return => 10,
        ActionPredicate::See => 11,
        ActionPredicate::PledgeAct => 12,
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum VisualTransitionKind {
    CompletedAction {
        predicate: ActionPredicate,
        target_kind: &'static str,
        instrument_kind: Option<&'static str>,
    },
    AttemptedOrOngoing {
        predicate: ActionPredicate,
        target_kind: &'static str,
    },
    StaticPresence,
}

impl VisualTransitionKind {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            VisualTransitionKind::CompletedAction {
                predicate,
                target_kind,
                instrument_kind,
            } => {
                h.u8(1);
                h.u8(action_predicate_tag(*predicate));
                h.field_str(target_kind);
                match instrument_kind {
                    Some(ins) => {
                        h.u8(1);
                        h.field_str(ins);
                    }
                    None => h.u8(0),
                }
            }
            VisualTransitionKind::AttemptedOrOngoing {
                predicate,
                target_kind,
            } => {
                h.u8(2);
                h.u8(action_predicate_tag(*predicate));
                h.field_str(target_kind);
            }
            VisualTransitionKind::StaticPresence => h.u8(3),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct VoiceCue {
    pub register: PitchRegister,
    pub spectral_brightness: u8,
    pub direction: RelativeDirection,
    pub snr_db: f32,
}

impl VoiceCue {
    pub fn hash_into(&self, h: &mut Hasher) {
        h.u8(self.register.tag());
        h.u8(self.spectral_brightness);
        h.u8(self.direction.tag());
        h.f32_canon(self.snr_db);
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum AcousticCueKind {
    Footsteps,
    LatchRattle,
    LockClick,
    WaxCrack,
    ChurchBell { strike_count: u8 },
    UnintelligibleMurmur,
}

impl AcousticCueKind {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            AcousticCueKind::Footsteps => h.u8(1),
            AcousticCueKind::LatchRattle => h.u8(2),
            AcousticCueKind::LockClick => h.u8(3),
            AcousticCueKind::WaxCrack => h.u8(4),
            AcousticCueKind::ChurchBell { strike_count } => {
                h.u8(5);
                h.u8(*strike_count);
            }
            AcousticCueKind::UnintelligibleMurmur => h.u8(6),
        }
    }
}

/// Coarse tactile feedback from physical manipulation: both wrong key bitting and a locked/jammed
/// mechanism yield identical `Resisted`, leaking zero hidden mechanism states.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum TactileOutcome {
    Moved,
    Yielded,
    Resisted,
}

impl TactileOutcome {
    pub fn from_mechanism_attempt(yielded: bool) -> Self {
        if yielded {
            TactileOutcome::Yielded
        } else {
            TactileOutcome::Resisted
        }
    }

    pub(crate) fn tag(self) -> u8 {
        match self {
            TactileOutcome::Moved => 1,
            TactileOutcome::Yielded => 2,
            TactileOutcome::Resisted => 3,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum PerceptObservation {
    Visual {
        actors: Vec<VisualActorCue>,
        objects: Vec<ObjectFacetCue>,
        transition: VisualTransitionKind,
        actor_cue_index: Option<u16>,
    },
    Speech {
        voice: VoiceCue,
        co_visible_actor: Option<VisualActorCue>,
        lattice: PhonemeLattice,
    },
    Acoustic {
        cue: AcousticCueKind,
        direction: RelativeDirection,
        snr_db: f32,
    },
    ActionFeedback {
        target_kind: &'static str,
        outcome: TactileOutcome,
    },
}

impl PerceptObservation {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            PerceptObservation::Visual {
                actors,
                objects,
                transition,
                actor_cue_index,
            } => {
                h.u8(1);
                h.u32(actors.len() as u32);
                for a in actors {
                    a.hash_into(h);
                }
                h.u32(objects.len() as u32);
                for o in objects {
                    o.hash_into(h);
                }
                transition.hash_into(h);
                match actor_cue_index {
                    Some(idx) => {
                        h.u8(1);
                        h.u16(*idx);
                    }
                    None => h.u8(0),
                }
            }
            PerceptObservation::Speech {
                voice,
                co_visible_actor,
                lattice,
            } => {
                h.u8(2);
                voice.hash_into(h);
                match co_visible_actor {
                    Some(actor) => {
                        h.u8(1);
                        actor.hash_into(h);
                    }
                    None => h.u8(0),
                }
                lattice.hash_into(h);
            }
            PerceptObservation::Acoustic {
                cue,
                direction,
                snr_db,
            } => {
                h.u8(3);
                cue.hash_into(h);
                h.u8(direction.tag());
                h.f32_canon(*snr_db);
            }
            PerceptObservation::ActionFeedback {
                target_kind,
                outcome,
            } => {
                h.u8(4);
                h.field_str(target_kind);
                h.u8(outcome.tag());
            }
        }
    }
}

/// The sole epistemic input surface exposed to resident controllers and the epistemic auditor.
/// Contains ZERO world object/resident/place/portal/event identifiers.
#[derive(Clone, PartialEq, Debug)]
pub struct InhabitantPercept {
    pub seq: PerceptSeq,
    pub day_part: Option<DayPart>,
    pub place_cue: PlaceCue,
    pub observation: PerceptObservation,
}

impl InhabitantPercept {
    pub fn hash_into(&self, h: &mut Hasher) {
        h.u32(self.seq.0);
        match self.day_part {
            Some(dp) => {
                h.u8(1);
                h.u8(dp.tag());
            }
            None => h.u8(0),
        }
        self.place_cue.hash_into(h);
        self.observation.hash_into(h);
    }

    pub fn visible_digest(&self) -> Digest32 {
        let mut h = Hasher::with_domain("gorodok.percept.visible/v1");
        self.hash_into(&mut h);
        h.finish()
    }
}

// ============================================================================
// Engine-Private `ObservationSeal`, `SealedPercept`, & `ResidentPerceptLog`
// ============================================================================

/// Provenance seal retained strictly inside the simulation engine for causal replay and
/// counterfactual audit, never exposed to resident controllers.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct ObservationSeal {
    pub(crate) cause_events: Vec<EventId>,
    pub(crate) sampled_versions: Vec<(LedgerKey, u64)>,
    pub(crate) world_tick_ms: u64,
    pub(crate) band_attenuation: BandAttenuation,
    pub(crate) channel_seed: u64,
    pub(crate) observer_holdings: Vec<ThingId>,
    pub(crate) chain_digest: Digest32,
}

impl ObservationSeal {
    pub(crate) fn hash_fields_without_digest(&self, h: &mut Hasher) {
        h.u32(self.cause_events.len() as u32);
        for ev in &self.cause_events {
            ev.hash_into(h);
        }
        h.u32(self.sampled_versions.len() as u32);
        for (k, ver) in &self.sampled_versions {
            k.hash_into(h);
            h.u64(*ver);
        }
        h.u64(self.world_tick_ms);
        self.band_attenuation.hash_into(h);
        h.u64(self.channel_seed);
        h.u32(self.observer_holdings.len() as u32);
        for th in &self.observer_holdings {
            h.u64(th.0);
        }
    }

    pub(crate) fn compute_chain_digest(
        prev_digest: &Digest32,
        visible: &InhabitantPercept,
        cause_events: &[EventId],
        sampled_versions: &[(LedgerKey, u64)],
        world_tick_ms: u64,
        band_attenuation: BandAttenuation,
        channel_seed: u64,
        observer_holdings: &[ThingId],
    ) -> Digest32 {
        let temp = Self {
            cause_events: cause_events.to_vec(),
            sampled_versions: sampled_versions.to_vec(),
            world_tick_ms,
            band_attenuation,
            channel_seed,
            observer_holdings: observer_holdings.to_vec(),
            chain_digest: Digest32::ZERO,
        };
        let mut h = Hasher::with_domain("gorodok.percept.chain/v1");
        h.digest(prev_digest);
        visible.hash_into(&mut h);
        temp.hash_fields_without_digest(&mut h);
        h.finish()
    }
}

/// Two-faced percept pairing the inhabitant-visible sensory surface (`visible`) with the
/// engine-only provenance chain (`seal`).
#[derive(Clone, PartialEq, Debug)]
pub struct SealedPercept {
    visible: InhabitantPercept,
    pub(crate) seal: ObservationSeal,
}

impl SealedPercept {
    pub(crate) fn new_chained(
        prev_digest: &Digest32,
        visible: InhabitantPercept,
        cause_events: Vec<EventId>,
        sampled_versions: Vec<(LedgerKey, u64)>,
        world_tick_ms: u64,
        band_attenuation: BandAttenuation,
        channel_seed: u64,
        observer_holdings: Vec<ThingId>,
    ) -> Self {
        let chain_digest = ObservationSeal::compute_chain_digest(
            prev_digest,
            &visible,
            &cause_events,
            &sampled_versions,
            world_tick_ms,
            band_attenuation,
            channel_seed,
            &observer_holdings,
        );
        Self {
            visible,
            seal: ObservationSeal {
                cause_events,
                sampled_versions,
                world_tick_ms,
                band_attenuation,
                channel_seed,
                observer_holdings,
                chain_digest,
            },
        }
    }

    pub fn visible(&self) -> &InhabitantPercept {
        &self.visible
    }

    pub(crate) fn provenance(&self) -> &ObservationSeal {
        &self.seal
    }
}

/// Per-resident append-only percept log assigning gap-free `PerceptSeq(0, 1, 2, ...)` and
/// exposing `&[InhabitantPercept]` via `visible_slice()` so controllers and epistemic auditors
/// never touch `SealedPercept`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ResidentPerceptLog {
    sealed: Vec<SealedPercept>,
    visible_only: Vec<InhabitantPercept>,
}

impl ResidentPerceptLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.visible_only.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible_only.is_empty()
    }

    pub fn visible_slice(&self) -> &[InhabitantPercept] {
        &self.visible_only
    }

    pub(crate) fn sealed_slice(&self) -> &[SealedPercept] {
        &self.sealed
    }

    pub(crate) fn tip_chain_digest(&self) -> Digest32 {
        self.sealed
            .last()
            .map_or(Digest32::ZERO, |sp| sp.seal.chain_digest)
    }

    /// Appends a newly observed percept, assigning the next gap-free `PerceptSeq` (`0, 1, 2, ...`)
    /// and hash-chaining `ObservationSeal::chain_digest` over the prior seal digest.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_observation(
        &mut self,
        day_part: Option<DayPart>,
        place_cue: PlaceCue,
        observation: PerceptObservation,
        cause_events: Vec<EventId>,
        sampled_versions: Vec<(LedgerKey, u64)>,
        world_tick_ms: u64,
        band_attenuation: BandAttenuation,
        channel_seed: u64,
        observer_holdings: Vec<ThingId>,
    ) -> PerceptSeq {
        let seq = PerceptSeq(self.visible_only.len() as u32);
        let visible = InhabitantPercept {
            seq,
            day_part,
            place_cue,
            observation,
        };
        let prev = self.tip_chain_digest();
        let sp = SealedPercept::new_chained(
            &prev,
            visible.clone(),
            cause_events,
            sampled_versions,
            world_tick_ms,
            band_attenuation,
            channel_seed,
            observer_holdings,
        );
        self.visible_only.push(visible);
        self.sealed.push(sp);
        seq
    }

    /// Recomputes and verifies every `chain_digest` and viewer-local sequence number from genesis.
    pub fn verify_integrity(&self) -> bool {
        if self.sealed.len() != self.visible_only.len() {
            return false;
        }
        let mut prev = Digest32::ZERO;
        for (idx, (sp, vis)) in self.sealed.iter().zip(self.visible_only.iter()).enumerate() {
            if vis.seq != PerceptSeq(idx as u32) || &sp.visible != vis {
                return false;
            }
            let expected = ObservationSeal::compute_chain_digest(
                &prev,
                &sp.visible,
                &sp.seal.cause_events,
                &sp.seal.sampled_versions,
                sp.seal.world_tick_ms,
                sp.seal.band_attenuation,
                sp.seal.channel_seed,
                &sp.seal.observer_holdings,
            );
            if sp.seal.chain_digest != expected {
                return false;
            }
            prev = expected;
        }
        true
    }
}

// ============================================================================
// `AcquaintancePrior`, `TrackHypothesis`, & Pure-Fold `PrivateMemory`
// ============================================================================

/// Stable, personal familiarity at genesis. An empty endowment is a newcomer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResidentEndowment {
    pub acquaintances: Vec<AcquaintancePrior>,
    pub places: Vec<&'static str>,
    pub rooms: BTreeMap<&'static str, crate::calculus::RoomSurvey>,
    pub casts: BTreeMap<(ActionPredicate, &'static str), crate::calculus::Cast>,
}

/// Familiar appearance and voice profile of a town resident.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct AcquaintancePrior {
    pub name: &'static str,
    pub typical_coat: &'static str,
    pub stature: &'static str,
    pub voice_register: PitchRegister,
}

impl AcquaintancePrior {
    /// Default acquaintance profiles for the 12 residents of Почтовая станция «Берёзовка».
    pub fn berezovka_defaults() -> Vec<Self> {
        vec![
            Self {
                name: "Пётр",
                typical_coat: "шинель",
                stature: "высокий",
                voice_register: PitchRegister::Baritone,
            },
            Self {
                name: "Фёдор",
                typical_coat: "тулуп",
                stature: "средний",
                voice_register: PitchRegister::Baritone,
            },
            Self {
                name: "Марфа",
                typical_coat: "платок",
                stature: "средний",
                voice_register: PitchRegister::TenorContralto,
            },
            Self {
                name: "Никита",
                typical_coat: "тулуп",
                stature: "средний",
                voice_register: PitchRegister::TenorContralto,
            },
            Self {
                name: "Самсон",
                typical_coat: "фартук",
                stature: "высокий",
                voice_register: PitchRegister::LowBass,
            },
            Self {
                name: "Кузьма",
                typical_coat: "тулуп",
                stature: "сутулый",
                voice_register: PitchRegister::LowBass,
            },
            Self {
                name: "Архип",
                typical_coat: "шинель",
                stature: "средний",
                voice_register: PitchRegister::Baritone,
            },
            Self {
                name: "Софья",
                typical_coat: "платок",
                stature: "высокий",
                voice_register: PitchRegister::HighSoprano,
            },
            Self {
                name: "Еремей",
                typical_coat: "фартук",
                stature: "сутулый",
                voice_register: PitchRegister::TenorContralto,
            },
            Self {
                name: "Дуня",
                typical_coat: "платок",
                stature: "сутулый",
                voice_register: PitchRegister::HighSoprano,
            },
            Self {
                name: "Тихон",
                typical_coat: "шинель",
                stature: "сутулый",
                voice_register: PitchRegister::LowBass,
            },
            Self {
                name: "Лука",
                typical_coat: "фартук",
                stature: "средний",
                voice_register: PitchRegister::Baritone,
            },
        ]
    }
}

/// Normalized posterior distribution over candidate town resident names plus `"неизвестный"`
/// derived strictly from surface `VisualActorCue` / `VoiceCue` features and `AcquaintancePrior`s.
#[derive(Clone, PartialEq, Debug)]
pub struct TrackHypothesis {
    pub mention: MentionId,
    pub candidates: BTreeMap<&'static str, f32>,
}

impl TrackHypothesis {
    pub fn from_cues(
        mention: MentionId,
        visual: Option<&VisualActorCue>,
        voice: Option<&VoiceCue>,
        priors: &[AcquaintancePrior],
    ) -> Self {
        let mut raw: BTreeMap<&'static str, f32> = BTreeMap::new();

        for prior in priors {
            let mut w = 1.0f32;
            if let Some(vis) = visual {
                if let Some(rec_name) = vis.recognized_name {
                    w *= if rec_name == prior.name { 0.99 } else { 0.0005 };
                } else {
                    let coat_lk = if prior.typical_coat == vis.coat {
                        1.0
                    } else {
                        0.015
                    };
                    let stature_lk = if prior.stature == vis.stature {
                        1.0
                    } else {
                        0.03
                    };
                    w *= coat_lk * stature_lk;
                }
            }
            if let Some(vc) = voice {
                w *= voice_register_likelihood(prior.voice_register, vc);
            }
            *raw.entry(prior.name).or_insert(0.0) += w;
        }

        if let Some(name) = visual.and_then(|cue| cue.recognized_name) {
            raw.entry(name).or_insert(0.99);
        }
        let unk_w = match (visual, voice) {
            (Some(vis), _) if vis.recognized_name.is_some() => 0.005,
            (Some(_), Some(vc)) => {
                if vc.snr_db >= 8.0 {
                    0.02
                } else {
                    0.08
                }
            }
            (Some(_), None) => 0.03,
            (None, Some(vc)) => {
                if vc.snr_db >= 8.0 {
                    0.06
                } else {
                    0.18
                }
            }
            (None, None) => 1.0,
        };
        raw.insert(UNKNOWN_CANDIDATE_NAME, unk_w);

        let total: f32 = raw.values().sum::<f32>().max(1e-6);
        for val in raw.values_mut() {
            *val = (*val / total).clamp(0.0, 1.0);
        }

        Self {
            mention,
            candidates: raw,
        }
    }

    pub fn prob_of(&self, name: &str) -> f32 {
        self.candidates.get(name).copied().unwrap_or(0.0)
    }

    pub fn best_candidate(&self) -> (&'static str, f32) {
        self.candidates
            .iter()
            .max_by(|(&ka, &va), (&kb, &vb)| va.total_cmp(&vb).then_with(|| kb.cmp(ka)))
            .map(|(&k, &v)| (k, v))
            .unwrap_or((UNKNOWN_CANDIDATE_NAME, 1.0))
    }

    pub fn is_ambiguous(&self, confidence_threshold: f32) -> bool {
        self.best_candidate().1 < confidence_threshold
    }
}

fn voice_register_likelihood(prior_reg: PitchRegister, cue: &VoiceCue) -> f32 {
    if cue.register == PitchRegister::Unmeasured {
        return 0.25;
    }
    let dist = (prior_reg.ordinal_index() - cue.register.ordinal_index()).abs();
    let clarity = ((cue.snr_db + 8.0) / 24.0).clamp(0.15, 1.0);
    let sharp = match dist {
        0 => 1.0,
        1 => 0.08,
        2 => 0.015,
        _ => 0.004,
    };
    let flat = 0.25;
    clarity * sharp + (1.0 - clarity) * flat
}

/// Pure epistemic state folded exclusively over `&[InhabitantPercept]` + `Vec<AcquaintancePrior>`.
#[derive(Clone, PartialEq, Debug)]
pub struct PrivateMemory {
    /// Whose own episodes this resident has a private stake in concealing.
    pub protect_self: Option<&'static str>,
    pub endowment: ResidentEndowment,
    official_seal_mark: Option<DieMarkId>,
    pub tracks: BTreeMap<MentionId, TrackHypothesis>,
    /// Maps canonical `apparent_kind` -> `(last_observed_seq, currently_expected_intact)`.
    pub expected_intact_objects: BTreeMap<&'static str, (PerceptSeq, bool)>,
    /// Records `(prior_intact_seq, discovered_compromised_seq)` whenever an object previously
    /// observed intact is later seen unsealed, cord-nicked, die-swapped, or reduced to broken
    /// seal wax — licensing Russian mirative `оказывается`!
    pub mirative_surprises: BTreeMap<&'static str, (PerceptSeq, PerceptSeq)>,
    known_seal_marks: BTreeMap<&'static str, DieMarkId>,
}

impl PrivateMemory {
    pub fn new(priors: Vec<AcquaintancePrior>) -> Self {
        Self {
            protect_self: None,
            endowment: ResidentEndowment { acquaintances: priors, ..Default::default() },
            official_seal_mark: None,
            tracks: BTreeMap::new(),
            expected_intact_objects: BTreeMap::new(),
            mirative_surprises: BTreeMap::new(),
            known_seal_marks: BTreeMap::new(),
        }
    }

    /// Pure deterministic fold over a slice of `InhabitantPercept`s and `AcquaintancePrior`s.
    pub fn from_percepts(percepts: &[InhabitantPercept], priors: Vec<AcquaintancePrior>) -> Self {
        let mut mem = Self::new(priors);
        for p in percepts {
            mem.ingest(p);
        }
        mem
    }

    pub fn from_endowment(percepts: &[InhabitantPercept], endowment: &ResidentEndowment) -> Self {
        let mut mem = Self::new(Vec::new());
        mem.endowment = endowment.clone();
        for p in percepts {
            mem.ingest(p);
        }
        mem
    }

    pub fn is_known_resident(&self, name: &str) -> bool {
        self.endowment.acquaintances.iter().any(|p| p.name == name)
    }

    pub fn is_known_place(&self, archetype: &str) -> bool {
        self.endowment.places.contains(&archetype)
    }

    pub fn known_official_seal_mark(&self) -> Option<DieMarkId> {
        self.official_seal_mark
    }

    pub fn candidate_prob(&self, mention: MentionId, name: &str) -> f32 {
        self.tracks
            .get(&mention)
            .map_or(0.0, |t| t.prob_of(name))
    }

    pub fn ingest(&mut self, percept: &InhabitantPercept) {
        if !self.endowment.places.contains(&percept.place_cue.archetype) {
            self.endowment.places.push(percept.place_cue.archetype);
        }
        match &percept.observation {
            PerceptObservation::Visual {
                actors, objects, ..
            } => {
                for (idx, actor_cue) in actors.iter().enumerate() {
                    let mention = MentionId {
                        seq: percept.seq,
                        cue_index: idx as u16,
                    };
                    let hyp =
                        TrackHypothesis::from_cues(mention, Some(actor_cue), None, &self.endowment.acquaintances);
                    self.tracks.insert(mention, hyp);
                }
                for obj in objects {
                    if obj.apparent_kind == REFERENCE_DIE {
                        if let Some(ObservedSealCue::IntactWax { resolved_mark: Some(mark) }) = obj.seal {
                            self.official_seal_mark = Some(mark);
                        }
                    }
                    self.update_object_intactness(percept.seq, obj);
                }
            }
            PerceptObservation::Speech {
                voice,
                co_visible_actor,
                ..
            } => {
                let mention = MentionId {
                    seq: percept.seq,
                    cue_index: 0,
                };
                let hyp = TrackHypothesis::from_cues(
                    mention,
                    co_visible_actor.as_ref(),
                    Some(voice),
                    &self.endowment.acquaintances,
                );
                self.tracks.insert(mention, hyp);
            }
            PerceptObservation::Acoustic { .. } | PerceptObservation::ActionFeedback { .. } => {}
        }
    }

    fn update_object_intactness(&mut self, seq: PerceptSeq, obj: &ObjectFacetCue) {
        if obj.broken_remnant_mark.is_some() {
            // Observing a broken wax seal remnant also signals seal compromise for `"печать"`.
            if let Some(&(prev_seq, true)) = self.expected_intact_objects.get("печать") {
                self.mirative_surprises
                    .insert("печать", (prev_seq, seq));
            }
            self.expected_intact_objects.insert("печать", (seq, false));
            return;
        }

        let Some(seal_cue) = obj.seal else {
            return;
        };
        let mut mark_swapped = false;
        if let ObservedSealCue::IntactWax {
            resolved_mark: Some(mark),
        } = seal_cue
        {
            if let Some(&prev_mark) = self.known_seal_marks.get(obj.apparent_kind) {
                if prev_mark != mark {
                    mark_swapped = true;
                }
            }
            self.known_seal_marks.insert(obj.apparent_kind, mark);
        }

        let intact_now = match seal_cue {
            ObservedSealCue::IntactWax { .. } => obj.cord_nicked != Some(true) && !mark_swapped,
            ObservedSealCue::Unsealed => false,
        };

        if let Some(&(prev_seq, was_intact)) = self.expected_intact_objects.get(obj.apparent_kind) {
            if was_intact && !intact_now {
                self.mirative_surprises
                    .insert(obj.apparent_kind, (prev_seq, seq));
            }
        }
        self.expected_intact_objects
            .insert(obj.apparent_kind, (seq, intact_now));
    }

    /// Returns `Some((prior_intact_seq, compromised_seq))` if `object_kind` was previously seen
    /// intact and subsequently discovered unsealed or cord-nicked (licensing `оказывается`).
    pub fn mirative_discovery_for(&self, object_kind: &str) -> Option<(PerceptSeq, PerceptSeq)> {
        self.mirative_surprises.get(object_kind).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::digest_bytes;
    use crate::ledger::{BittingId, Custody, PlaceId, ResidentId};
    use crate::phoneme::IntonationContour;
    use crate::russian::{synthesize_russian_lattice, DialectProfile};

    #[test]
    fn anti_pointer_leak_and_tactile_resisted_equivalence_across_distinct_world_ids() {
        let place_cue = PlaceCue {
            archetype: "контора",
            indoor: true,
            light_level: 0.35,
        };

        // World A: ResidentId(1) tries wrong key BittingId(11) on Container ThingId(100) at PlaceId(1).
        // World B: ResidentId(99) pulls on locked/jammed Container ThingId(9999) at PlaceId(42).
        let mut log_a = ResidentPerceptLog::new();
        let mut log_b = ResidentPerceptLog::new();

        log_a.record_observation(
            DayPart::observe(DayPart::Night, false),
            place_cue,
            PerceptObservation::ActionFeedback {
                target_kind: "сундук",
                outcome: TactileOutcome::from_mechanism_attempt(false),
            },
            vec![EventId(digest_bytes(b"world_a_wrong_key"))],
            vec![(LedgerKey::Thing(ThingId(100)), 3)],
            1_200,
            BandAttenuation::OPEN_QUIET_ROOM,
            0xAAAA,
            vec![ThingId(50)],
        );

        log_b.record_observation(
            DayPart::observe(DayPart::Midday, false), // sky/bell hidden in windowless room -> None!
            place_cue,
            PerceptObservation::ActionFeedback {
                target_kind: "сундук",
                outcome: TactileOutcome::from_mechanism_attempt(false),
            },
            vec![EventId(digest_bytes(b"world_b_jammed_chest"))],
            vec![(LedgerKey::Thing(ThingId(9999)), 17)],
            9_800,
            BandAttenuation::OPEN_QUIET_ROOM,
            0xBBBB,
            vec![ThingId(888)],
        );

        assert!(log_a.verify_integrity());
        assert!(log_b.verify_integrity());

        // Visible `InhabitantPercept`s are 100% identical (including `PerceptSeq(0)` and digest),
        // while engine-only `ObservationSeal` chain digests differ!
        assert_eq!(log_a.visible_slice(), log_b.visible_slice());
        assert_eq!(
            log_a.visible_slice()[0].visible_digest(),
            log_b.visible_slice()[0].visible_digest()
        );
        assert_ne!(
            log_a.sealed_slice()[0].provenance().chain_digest,
            log_b.sealed_slice()[0].provenance().chain_digest
        );
        assert_eq!(log_a.visible_slice()[0].day_part, None);
        let _ = (BittingId(11), PlaceId(1), ResidentId(1));
    }

    #[test]
    fn loupe_light_and_face_clarity_thresholds_strictly_gate_cues() {
        // Tampered container: re-sealed with DieMarkId(9), but `cord_nicked: true`!
        let tampered_bag = ThingState {
            id: ThingId(700),
            apparent_kind: "сума",
            custody: Custody::AtPlace(PlaceId(1)),
            kind: ThingKind::Container {
                open: false,
                lock_tumblers: Some(BittingId(3)),
                locked: true,
                seal: SealFacet::Sealed {
                    mark: DieMarkId(9),
                    wax_units: 10,
                },
                cord_nicked: true,
            },
        };
        let letter = ThingState {
            id: ThingId(701),
            apparent_kind: "письмо",
            custody: Custody::AtPlace(PlaceId(1)),
            kind: ThingKind::Document {
                inscription: "Казённая депеша",
            },
        };
        let key_impression = ThingState {
            id: ThingId(702),
            apparent_kind: "воск",
            custody: Custody::AtPlace(PlaceId(1)),
            kind: ThingKind::WaxRemnant {
                impression: ImpressionSpec::KeyBitting(BittingId(3)),
                units: 4,
                broken_seal: false,
            },
        };

        // 1. Without SealLoupe (even in bright light 0.80): `resolved_mark` is None and `cord_nicked` is None!
        let casual = ObjectFacetCue::observe_thing(&tampered_bag, 0.80, false, true, true).unwrap();
        assert_eq!(
            casual.seal,
            Some(ObservedSealCue::IntactWax {
                resolved_mark: None
            })
        );
        assert_eq!(casual.cord_nicked, None);

        // 2. With SealLoupe in dim light (0.50 < 0.55): STILL `None`!
        let dim_loupe =
            ObjectFacetCue::observe_thing(&tampered_bag, 0.50, true, true, true).unwrap();
        assert_eq!(
            dim_loupe.seal,
            Some(ObservedSealCue::IntactWax {
                resolved_mark: None
            })
        );
        assert_eq!(dim_loupe.cord_nicked, None);

        // 3. With SealLoupe + lantern light (0.65 >= 0.55) + close inspection: resolves mark AND `cord_nicked`!
        let full_loupe =
            ObjectFacetCue::observe_thing(&tampered_bag, 0.65, true, true, true).unwrap();
        assert_eq!(
            full_loupe.seal,
            Some(ObservedSealCue::IntactWax {
                resolved_mark: Some(DieMarkId(9))
            })
        );
        assert_eq!(full_loupe.cord_nicked, Some(true));

        // 4. Document inscription requires accessible && light >= 0.45.
        assert_eq!(
            ObjectFacetCue::observe_thing(&letter, 0.40, true, true, true)
                .unwrap()
                .inscription_text,
            None
        );
        assert_eq!(
            ObjectFacetCue::observe_thing(&letter, 0.60, true, true, false)
                .unwrap()
                .inscription_text,
            None
        );
        assert_eq!(
            ObjectFacetCue::observe_thing(&letter, 0.50, false, false, true)
                .unwrap()
                .inscription_text,
            Some("Казённая депеша")
        );

        // 5. Key-bitting wax impression NEVER leaks BittingId through `broken_remnant_mark`.
        let key_wax_cue =
            ObjectFacetCue::observe_thing(&key_impression, 0.90, true, true, true).unwrap();
        assert_eq!(key_wax_cue.broken_remnant_mark, None);

        // 6. Face recognition strictly gated at `face_clarity >= 0.72`.
        let dusk_actor = VisualActorCue::observe("Фёдор", "тулуп", "средний", 0.71, false);
        assert_eq!(dusk_actor.recognized_name, None);
        let clear_actor = VisualActorCue::observe("Фёдор", "тулуп", "средний", 0.72, false);
        assert_eq!(clear_actor.recognized_name, Some("Фёдор"));
    }

    #[test]
    fn two_men_in_tulup_split_fifty_fifty_at_dusk_until_voice_or_lantern_disambiguates() {
        let priors = AcquaintancePrior::berezovka_defaults();
        // Note in `berezovka_defaults`: both Фёдор and Никита wear `"тулуп"` with `"средний"` stature,
        // differing in voice (`Baritone` vs `TenorContralto`)!
        let mut log = ResidentPerceptLog::new();
        let dusk_courtyard = PlaceCue {
            archetype: "двор",
            indoor: false,
            light_level: 0.28,
        };

        // Seq 0: Dusk silhouette in `"тулуп"` + `"средний"`, `face_clarity = 0.35` (< 0.72).
        let silhouette = VisualActorCue::observe("Фёдор", "тулуп", "средний", 0.35, false);
        log.record_observation(
            Some(DayPart::Dusk),
            dusk_courtyard,
            PerceptObservation::Visual {
                actors: vec![silhouette.clone()],
                objects: Vec::new(),
                transition: VisualTransitionKind::CompletedAction {
                    predicate: ActionPredicate::Carry,
                    target_kind: "сума",
                    instrument_kind: None,
                },
                actor_cue_index: Some(0),
            },
            vec![EventId(digest_bytes(b"dusk_carry"))],
            Vec::new(),
            5_000,
            BandAttenuation::OPEN_QUIET_ROOM,
            1,
            Vec::new(),
        );

        // Seq 1: The same figure speaks in a clear Baritone!
        let lattice = synthesize_russian_lattice(
            "понесу́ суму́ вконто́ре",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            22.0,
        );
        log.record_observation(
            Some(DayPart::Dusk),
            dusk_courtyard,
            PerceptObservation::Speech {
                voice: VoiceCue {
                    register: PitchRegister::Baritone,
                    spectral_brightness: 110,
                    direction: RelativeDirection::SameRoom,
                    snr_db: 22.0,
                },
                co_visible_actor: Some(silhouette),
                lattice,
            },
            vec![EventId(digest_bytes(b"dusk_speak"))],
            Vec::new(),
            5_600,
            BandAttenuation::OPEN_QUIET_ROOM,
            2,
            Vec::new(),
        );

        // Seq 2: Lantern raised (`face_clarity = 0.86 >= 0.72`) -> direct face recognition!
        let lit_actor = VisualActorCue::observe("Никита", "тулуп", "средний", 0.86, false);
        log.record_observation(
            Some(DayPart::Dusk),
            PlaceCue {
                light_level: 0.78,
                ..dusk_courtyard
            },
            PerceptObservation::Visual {
                actors: vec![lit_actor],
                objects: Vec::new(),
                transition: VisualTransitionKind::StaticPresence,
                actor_cue_index: Some(0),
            },
            vec![EventId(digest_bytes(b"lantern_lit"))],
            Vec::new(),
            6_200,
            BandAttenuation::OPEN_QUIET_ROOM,
            3,
            Vec::new(),
        );

        let mem = PrivateMemory::from_percepts(log.visible_slice(), priors);

        // At Seq 0: Фёдор and Никита have strictly equal ~48-49% posterior (~50/50 split)!
        let m0 = MentionId {
            seq: PerceptSeq(0),
            cue_index: 0,
        };
        let t0 = &mem.tracks[&m0];
        let p_fyodor_0 = t0.prob_of("Фёдор");
        let p_nikita_0 = t0.prob_of("Никита");
        assert!((p_fyodor_0 - p_nikita_0).abs() < 1e-6);
        assert!(p_fyodor_0 > 0.45 && p_fyodor_0 < 0.50);
        assert!(t0.is_ambiguous(0.75));

        // At Seq 1: Baritone voice disambiguates Фёдор (`~0.88`) over Никита (`TenorContralto`, `~0.07`)!
        let m1 = MentionId {
            seq: PerceptSeq(1),
            cue_index: 0,
        };
        let t1 = &mem.tracks[&m1];
        assert!(t1.prob_of("Фёдор") > 0.85, "got {}", t1.prob_of("Фёдор"));
        assert!(t1.prob_of("Никита") < 0.10, "got {}", t1.prob_of("Никита"));

        // At Seq 2: Clear lantern face recognition resolves Никита (`> 0.98`)!
        let m2 = MentionId {
            seq: PerceptSeq(2),
            cue_index: 0,
        };
        let t2 = &mem.tracks[&m2];
        assert!(t2.prob_of("Никита") > 0.98);
    }

    #[test]
    fn gap_free_percept_seq_and_mirative_okazyvaetsya_discovery_on_broken_seal() {
        let mut marfa_log = ResidentPerceptLog::new();
        let kontora_cue = PlaceCue {
            archetype: "контора",
            indoor: true,
            light_level: 0.70,
        };

        let intact_bag = ThingState {
            id: ThingId(100),
            apparent_kind: "сума",
            custody: Custody::AtPlace(PlaceId(1)),
            kind: ThingKind::Container {
                open: false,
                lock_tumblers: None,
                locked: false,
                seal: SealFacet::Sealed {
                    mark: DieMarkId(9),
                    wax_units: 12,
                },
                cord_nicked: false,
            },
        };

        // Seq 0 (world tick 1000 ms): Marfa sees `"сума"` sealed intact.
        let s0 = marfa_log.record_observation(
            Some(DayPart::Morning),
            kontora_cue,
            PerceptObservation::Visual {
                actors: Vec::new(),
                objects: vec![
                    ObjectFacetCue::observe_thing(&intact_bag, 0.70, false, false, true).unwrap(),
                ],
                transition: VisualTransitionKind::StaticPresence,
                actor_cue_index: None,
            },
            vec![EventId(digest_bytes(b"morning_check"))],
            Vec::new(),
            1_000,
            BandAttenuation::OPEN_QUIET_ROOM,
            10,
            Vec::new(),
        );
        assert_eq!(s0, PerceptSeq(0));

        // Suppose 15 unobserved world events happen in the smithy & ferry at ticks 2000..16000 ms!
        // Marfa's next observation at tick 18_000 ms MUST still receive `PerceptSeq(1)` with NO gap!
        let re_waxed_nicked_bag = ThingState {
            kind: ThingKind::Container {
                open: false,
                lock_tumblers: None,
                locked: false,
                seal: SealFacet::Sealed {
                    mark: DieMarkId(9),
                    wax_units: 10,
                },
                cord_nicked: true,
            },
            ..intact_bag
        };

        let s1 = marfa_log.record_observation(
            Some(DayPart::Dusk),
            kontora_cue,
            PerceptObservation::Visual {
                actors: Vec::new(),
                objects: vec![ObjectFacetCue::observe_thing(
                    &re_waxed_nicked_bag,
                    0.70,
                    true,
                    true,
                    true,
                )
                .unwrap()],
                transition: VisualTransitionKind::StaticPresence,
                actor_cue_index: None,
            },
            vec![EventId(digest_bytes(b"loupe_recheck"))],
            Vec::new(),
            18_000,
            BandAttenuation::OPEN_QUIET_ROOM,
            11,
            vec![ThingId(800)],
        );
        assert_eq!(s1, PerceptSeq(1));
        assert!(marfa_log.verify_integrity());

        let mem = PrivateMemory::from_percepts(
            marfa_log.visible_slice(),
            AcquaintancePrior::berezovka_defaults(),
        );
        assert_eq!(
            mem.expected_intact_objects.get("сума"),
            Some(&(PerceptSeq(1), false))
        );
        assert_eq!(
            mem.mirative_discovery_for("сума"),
            Some((PerceptSeq(0), PerceptSeq(1)))
        );
    }
}

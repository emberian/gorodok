//! Content-addressed `CausalEvent` graph, Declared-Reads law execution over the 12-verb
//! orthogonal repertoire, uniform physical/acoustic `observe_event` sensory field,
//! `indistinguishable` resident-view equivalence, and `replay_without_event` counterfactual
//! witness erasure.

use crate::audio::{Barrier, Hearing, Models, RoomChannel};
use crate::epistemic::{
    AuditGrade, AuditRefusal, AuthorizedUtterance, EpistemicAuditor, LieRecord, ProposedUtterance,
};
use crate::hash::Hasher;
use crate::ledger::{
    apply_seal_from_wax, break_container_seal, file_blank_key_from_wax_impression,
    impress_key_into_wax, try_set_container_open, try_toggle_container_lock, ApertureState,
    ConservationViolation, Custody, DieMarkId, EventId, GrantMode, InstrumentKind, LawId,
    LedgerKey, LedgerRefusal, LedgerValue, ObligationEntry, ObligationId, ObligationSpec,
    ObligationStatus, PlaceId, PlaceState, PortalId, PortalState, ReadSnapshot, ResidentId,
    RightEntry, RightId, SealFacet, ThingId, ThingKind, ThingState, WorldLedger,
};
use crate::percept::{
    AcousticCueKind, DayPart, InhabitantPercept, ObjectFacetCue, PerceptObservation, PerceptSeq,
    PitchRegister, PlaceCue, PrivateMemory, RelativeDirection, ResidentEndowment,
    ResidentPerceptLog, TactileOutcome, VisualActorCue, VisualTransitionKind, VoiceCue,
};
use crate::phoneme::{BandAttenuation, SoundChangeTransducer};
use crate::russian::{ActionPredicate, DialectProfile, LexicalEntity, ParsedSpeechAct, RussianLexicon, SpeechActIntent};
use std::collections::{BTreeMap, BTreeSet};

/// Static bodily, vocal, and dialectal traits of one town resident.
#[derive(Clone, Debug)]
pub struct ResidentProfile {
    pub id: ResidentId,
    pub name: &'static str,
    pub role: &'static str,
    pub silero_voice: &'static str,
    pub dialect: DialectProfile,
    pub coat: &'static str,
    pub stature: &'static str,
    pub voice_register: PitchRegister,
    pub spectral_brightness: u8,
    pub endowment: ResidentEndowment,
    pub ear_transducer: Option<SoundChangeTransducer>,
}

/// Closed physical operations inside `WorldVerb::Alter` (physics NEVER consults `Right`!).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AlterOp {
    OpenContainer,
    CloseContainer,
    LockOrUnlock {
        key: ThingId,
        set_locked: bool,
    },
    SeparateSeal {
        new_remnant_id: ThingId,
    },
    ApplySeal {
        wax_stock: ThingId,
        die: ThingId,
        wax_units: u16,
    },
    MeltRemnant {
        remnant: ThingId,
        into_stock: ThingId,
    },
    ImpressKeyInWax {
        key: ThingId,
        wax_stock: ThingId,
        new_impression_id: ThingId,
    },
    CutBlankKey {
        blank_key: ThingId,
        wax_impression: ThingId,
        file_tool: ThingId,
    },
    SetPortal {
        portal: PortalId,
        aperture: ApertureState,
        lock_with_key: Option<(ThingId, bool)>,
    },
}

/// Fixed 12-verb orthogonal basis parameterized by conserved items, obligations, and phoneme lattices.
#[derive(Clone, PartialEq, Debug)]
pub enum WorldVerb {
    // 1-4: Spatial & Custody
    Move {
        via: PortalId,
        complete: bool,
    },
    Take {
        item: ThingId,
    },
    Put {
        item: ThingId,
        into_container: Option<ThingId>,
    },
    Alter {
        target: Option<ThingId>,
        op: AlterOp,
    },
    // 5-8: Institutional & Sensory
    Inspect {
        target: ThingId,
        instrument: Option<ThingId>,
    },
    GrantRight {
        right: RightId,
        to: ResidentId,
        mode: GrantMode,
        minted_child_id: Option<RightId>,
    },
    Pledge {
        obligation_id: ObligationId,
        addressee: ResidentId,
        spec: ObligationSpec,
        deadline_bell: u32,
        proposal: ProposedUtterance,
    },
    Fulfill {
        obligation_id: ObligationId,
    },
    // 9-12: Communicative (all spoken acts emit `PhonemeLattice`s!)
    Assert {
        proposal: ProposedUtterance,
    },
    Ask {
        proposal: ProposedUtterance,
    },
    Evade {
        proposal: ProposedUtterance,
        responding_to: Option<ObligationId>,
    },
    Recite {
        proposal: ProposedUtterance,
    },
}

/// Top-level committed transition: either a resident's 12-verb action or an environmental bell/weather tick.
#[derive(Clone, PartialEq, Debug)]
pub enum ScheduledInput {
    ResidentAction {
        tick_ms: u64,
        actor: ResidentId,
        verb: WorldVerb,
    },
    EnvironmentalBell {
        tick_ms: u64,
        strike_count: u8,
        day_part: DayPart,
        rain_noise_db: f32,
    },
}

/// Physical outcome of an event prior to observer projection.
#[derive(Clone, PartialEq, Debug)]
pub enum PhysicalEmission {
    VisualAndAcoustic {
        transition: VisualTransitionKind,
        focus_things: Vec<ThingId>,
        acoustic: Option<(AcousticCueKind, f32)>,
        actor_feedback: Option<(&'static str, TactileOutcome)>,
    },
    Spoken {
        utterance: AuthorizedUtterance,
        received: BTreeMap<ResidentId, Hearing>,
        source_db: f32,
        speaker_cut_causes: Vec<EventId>,
    },
    Bell {
        strike_count: u8,
        source_db: f32,
    },
}

/// Immutable node in the world's content-addressed `CausalEvent` DAG.
#[derive(Clone, PartialEq, Debug)]
pub struct CausalEvent {
    pub id: EventId,
    pub seq: u64,
    pub tick_ms: u64,
    pub place: PlaceId,
    pub actor: Option<ResidentId>,
    pub law_clause: LawId,
    pub declared_reads: BTreeSet<LedgerKey>,
    pub actual_reads: BTreeSet<LedgerKey>,
    pub writes: Vec<(LedgerKey, LedgerValue)>,
    pub parents: Vec<EventId>,
    pub epistemic_ancestors: Vec<EventId>,
    pub attempted_only: bool,
    pub input: ScheduledInput,
    pub emission: PhysicalEmission,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EngineError {
    Audio(String),
    UnknownResident(ResidentId),
    UnknownPlace(PlaceId),
    UnknownPortal(PortalId),
    UnknownThing(ThingId),
    ActorNotAtPortalEndpoint,
    ActorDoesNotHoldTool(ThingId),
    ContainerOutOfReach(ThingId),
    PledgeTermsDisagree,
    InvalidRightOperation(&'static str),
    Ledger(LedgerRefusal),
    Conservation(ConservationViolation),
    Epistemic(AuditRefusal),
}

impl From<LedgerRefusal> for EngineError {
    fn from(e: LedgerRefusal) -> Self {
        Self::Ledger(e)
    }
}

impl From<ConservationViolation> for EngineError {
    fn from(e: ConservationViolation) -> Self {
        Self::Conservation(e)
    }
}

impl From<AuditRefusal> for EngineError {
    fn from(e: AuditRefusal) -> Self {
        Self::Epistemic(e)
    }
}

/// Complete deterministic town world state + causal event DAG + per-resident sealed percept logs.
#[derive(Clone)]
pub struct World {
    pub world_seed: u64,
    pub current_day_part: DayPart,
    pub official_seal_mark: Option<DieMarkId>,
    pub lexicon: RussianLexicon,
    pub ledger: WorldLedger,
    pub residents: BTreeMap<ResidentId, ResidentProfile>,
    pub events: Vec<CausalEvent>,
    pub percept_logs: BTreeMap<ResidentId, ResidentPerceptLog>,
    pub private_audit_grades: Vec<(u64, ResidentId, AuditGrade)>,
    initial_ledger: WorldLedger,
    initial_day_part: DayPart,
    schedule_log: Vec<ScheduledInput>,
}

impl World {
    pub fn new(
        world_seed: u64,
        initial_day_part: DayPart,
        official_seal_mark: Option<DieMarkId>,
        ledger: WorldLedger,
        residents: Vec<ResidentProfile>,
    ) -> Result<Self, ConservationViolation> {
        ledger.verify_conservation()?;
        let mut res_map = BTreeMap::new();
        let mut logs = BTreeMap::new();
        for r in residents {
            logs.insert(r.id, ResidentPerceptLog::new());
            res_map.insert(r.id, r);
        }

        let mut w = Self {
            world_seed,
            current_day_part: initial_day_part,
            official_seal_mark,
            lexicon: RussianLexicon::town_default(),
            initial_ledger: ledger.clone(),
            initial_day_part,
            ledger,
            residents: res_map,

            events: Vec::new(),
            percept_logs: logs,
            private_audit_grades: Vec::new(),
            schedule_log: Vec::new(),
        };
        w.seed_initial_room_glances();
        Ok(w)
    }

    fn seed_initial_room_glances(&mut self) {
        let resident_ids: Vec<ResidentId> = self.residents.keys().copied().collect();
        for rid in resident_ids {
            let Some(place_id) = self.ledger.resident_place(rid) else {
                continue;
            };
            let Some(place) = self.ledger.place(place_id).cloned() else {
                continue;
            };
            let light = self.effective_room_light(place_id, &place);
            if light < 0.15 {
                continue;
            }
            let holdings = self.held_things(rid);
            let has_loupe = self.holds_instrument(&holdings, InstrumentKind::SealLoupe);
            let actors = self.build_room_actor_cues(rid, place_id, Some(rid), light, None);
            let objects = self.build_room_object_cues(place_id, rid, light, has_loupe, &[], None);
            self.percept_logs.get_mut(&rid).unwrap().record_observation(
                DayPart::observe(self.current_day_part, place.sky_visible),
                PlaceCue {
                    archetype: place.archetype,
                    indoor: place.indoor,
                    light_level: light,
                },
                PerceptObservation::Visual {
                    actors,
                    objects,
                    transition: VisualTransitionKind::StaticPresence,
                    actor_cue_index: None,
                },
                Vec::new(),
                Vec::new(),
                0,
                BandAttenuation::OPEN_QUIET_ROOM,
                self.world_seed ^ (rid.0 as u64),
                holdings,
            );
        }
    }

    pub fn visible_percepts(&self, resident: ResidentId) -> &[InhabitantPercept] {
        self.percept_logs
            .get(&resident)
            .map(|l| l.visible_slice())
            .unwrap_or(&[])
    }

    pub fn build_private_memory(&self, resident: ResidentId) -> PrivateMemory {
        match self.residents.get(&resident) {
            Some(profile) => PrivateMemory::from_endowment(self.visible_percepts(resident), &profile.endowment),
            None => PrivateMemory::new(Vec::new()),
        }
    }

    /// A visitor's captured sound becomes one sealed, replayable local percept.
    pub fn hear_visitor(
        &mut self,
        listener: ResidentId,
        lattice: crate::phoneme::PhonemeLattice,
        voice: VoiceCue,
    ) -> Result<PerceptSeq, EngineError> {
        let place_id = self
            .ledger
            .resident_place(listener)
            .ok_or(EngineError::UnknownResident(listener))?;
        let place = self
            .ledger
            .place(place_id)
            .ok_or(EngineError::UnknownPlace(place_id))?;
        let cue = PlaceCue {
            archetype: place.archetype,
            indoor: place.indoor,
            light_level: self.effective_room_light(place_id, place),
        };
        let day = DayPart::observe(self.current_day_part, place.sky_visible);
        let holdings = self.held_things(listener);
        let tick = self.events.last().map_or(0, |e| e.tick_ms + 1);
        Ok(self
            .percept_logs
            .get_mut(&listener)
            .ok_or(EngineError::UnknownResident(listener))?
            .record_observation(
                day,
                cue,
                PerceptObservation::Speech {
                    voice,
                    co_visible_actor: None,
                    lattice,
                },
                vec![],
                vec![],
                tick,
                BandAttenuation::OPEN_QUIET_ROOM,
                0,
                holdings,
            ))
    }

    pub fn verify_utterance_for_resident(
        &self,
        resident: ResidentId,
        proposal: &ProposedUtterance,
    ) -> Result<AuthorizedUtterance, EngineError> {
        let prof = self
            .residents
            .get(&resident)
            .ok_or(EngineError::UnknownResident(resident))?;
        let mem = self.build_private_memory(resident);
        let auth = EpistemicAuditor::verify_utterance(
            self.visible_percepts(resident),
            &mem,
            &self.lexicon,
            prof.dialect,
            proposal,
        )?;
        Ok(auth)
    }

    pub fn lies_by(&self, resident: ResidentId) -> Vec<&LieRecord> {
        self.private_audit_grades
            .iter()
            .filter_map(|(_, r, g)| {
                if *r == resident {
                    if let AuditGrade::LoggedLie(rec) = g {
                        return Some(rec);
                    }
                }
                None
            })
            .collect()
    }

    /// Checks whether two world histories are perceptually indistinguishable to `resident`.
    pub fn indistinguishable(resident: ResidentId, w1: &World, w2: &World) -> bool {
        w1.visible_percepts(resident) == w2.visible_percepts(resident)
    }

    /// Engine-side transcript inspection: resolve the immediate physical cause of a
    /// viewer-local observation. Genesis room glances have no event.
    pub fn observation_event(&self, resident: ResidentId, seq: PerceptSeq) -> Option<&CausalEvent> {
        let log = self.percept_logs.get(&resident)?;
        let seal = log.sealed_slice().get(seq.0 as usize)?.provenance();
        let id = seal.cause_events.first()?;
        self.events.iter().find(|event| event.id == *id)
    }

    /// Computes the exact causal ancestry (`EventId`s of physical actions + testimony chains)
    /// behind `resident`'s observations up to `max_seq` (inclusive).
    pub fn causal_sources(
        &self,
        resident: ResidentId,
        max_seq: Option<PerceptSeq>,
    ) -> BTreeSet<EventId> {
        let mut by_id: BTreeMap<EventId, &CausalEvent> = BTreeMap::new();
        for ev in &self.events {
            by_id.insert(ev.id, ev);
        }
        let mut visited = BTreeSet::new();
        let mut stack = Vec::new();
        if let Some(log) = self.percept_logs.get(&resident) {
            for sp in log.sealed_slice() {
                if max_seq.map_or(true, |lim| sp.visible().seq.0 <= lim.0) {
                    for &cid in &sp.provenance().cause_events {
                        if cid != EventId::GENESIS && visited.insert(cid) {
                            stack.push(cid);
                        }
                    }
                }
            }
        }
        while let Some(cur) = stack.pop() {
            if let Some(ev) = by_id.get(&cur) {
                for &p in ev.parents.iter().chain(ev.epistemic_ancestors.iter()) {
                    if p != EventId::GENESIS && visited.insert(p) {
                        stack.push(p);
                    }
                }
            }
        }
        visited
    }

    /// Counterfactual replay: re-executes the town's initial state and scheduled inputs while
    /// omitting `omitted_event_seq` (`0`-based index in `self.events`), cleanly dropping any later
    /// action whose physical preconditions or epistemic warrant depended on the omitted event!
    pub fn replay_without_event(
        &self,
        omitted_event_seq: u64,
    ) -> Result<(World, Vec<(usize, EngineError)>), ConservationViolation> {
        let mut cf = World::new(
            self.world_seed,
            self.initial_day_part,
            self.official_seal_mark,
            self.initial_ledger.clone(),
            self.residents.values().cloned().collect(),
        )?;
        let mut skipped = Vec::new();
        for (idx, inp) in self.schedule_log.iter().enumerate() {
            if idx as u64 == omitted_event_seq {
                continue;
            }
            if let Err(err) = cf.commit(inp.clone()) {
                skipped.push((idx, err));
            }
        }
        Ok((cf, skipped))
    }

    pub fn commit(&mut self, input: ScheduledInput) -> Result<EventId, EngineError> {
        self.commit_with_audio(input, None)
    }

    pub fn commit_with_audio(
        &mut self,
        input: ScheduledInput,
        models: Option<&mut Models>,
    ) -> Result<EventId, EngineError> {
        match &input {
            ScheduledInput::EnvironmentalBell {
                tick_ms,
                strike_count,
                day_part,
                rain_noise_db,
            } => self.commit_bell(*tick_ms, *strike_count, *day_part, *rain_noise_db, input),
            ScheduledInput::ResidentAction {
                tick_ms,
                actor,
                verb,
            } => self.commit_resident_action(*tick_ms, *actor, verb.clone(), input, models),
        }
    }

    fn commit_bell(
        &mut self,
        tick_ms: u64,
        strike_count: u8,
        day_part: DayPart,
        rain_noise_db: f32,
        raw_input: ScheduledInput,
    ) -> Result<EventId, EngineError> {
        let mut declared: BTreeSet<LedgerKey> = BTreeSet::new();
        declared.insert(LedgerKey::BellCounter);
        declared.insert(LedgerKey::WeatherRainDb);
        for (k, ve) in self.ledger.entries() {
            if let LedgerKey::Obligation(_) = k {
                declared.insert(*k);
                if let LedgerValue::Obligation(ob) = &ve.value {
                    match ob.spec {
                        ObligationSpec::CustodyAt { item, .. } => {
                            declared.insert(LedgerKey::Thing(item));
                            // Also declare container / holder chain if nested!
                            let mut cur = item;
                            for _ in 0..8 {
                                if let Some(ts) = self.ledger.thing(cur) {
                                    match ts.custody {
                                        Custody::Inside(parent) => {
                                            declared.insert(LedgerKey::Thing(parent));
                                            cur = parent;
                                        }
                                        Custody::HeldBy(r) => {
                                            declared.insert(LedgerKey::ResidentPlace(r));
                                            break;
                                        }
                                        Custody::AtPlace(_) => break,
                                    }
                                } else {
                                    break;
                                }
                            }
                        }
                        ObligationSpec::SealedIntact { item, .. } => {
                            declared.insert(LedgerKey::Thing(item));
                        }
                        ObligationSpec::RightHeld { right, .. } => {
                            declared.insert(LedgerKey::Right(right));
                        }
                    }
                }
            }
        }

        let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
        let prev_bell = match snap.get(&LedgerKey::BellCounter)? {
            Some(ve) => match ve.value {
                LedgerValue::BellCounter(n) => n,
                _ => 0,
            },
            None => 0,
        };
        let new_bell = prev_bell + 1;
        let _ = snap.get(&LedgerKey::WeatherRainDb)?;

        let mut writes: Vec<(LedgerKey, LedgerValue)> = vec![
            (LedgerKey::BellCounter, LedgerValue::BellCounter(new_bell)),
            (
                LedgerKey::WeatherRainDb,
                LedgerValue::WeatherRainDb(rain_noise_db.max(0.0)),
            ),
        ];

        let ob_keys: Vec<LedgerKey> = declared
            .iter()
            .copied()
            .filter(|k| matches!(k, LedgerKey::Obligation(_)))
            .collect();
        for ob_key in ob_keys {
            if let Some(ve) = snap.get(&ob_key)? {
                if let LedgerValue::Obligation(ob) = &ve.value {
                    if ob.deadline_bell == new_bell && !ob.status.is_terminal() {
                        let mut updated = ob.clone();
                        if ob.status == ObligationStatus::Offered {
                            updated.status = ObligationStatus::LapsedAtBell;
                        } else {
                            let proof_ok = ob.touched_by_promisor
                                && Self::check_spec_in_snapshot(&mut snap, &ob.spec)?;
                            updated.status = if proof_ok {
                                ObligationStatus::FulfilledAtBell
                            } else {
                                ObligationStatus::DefaultedAtBell
                            };
                        }
                        writes.push((ob_key, LedgerValue::Obligation(updated)));
                    }
                }
            }
        }

        let first_place = self
            .ledger
            .entries()
            .keys()
            .find_map(|k| match k {
                LedgerKey::Place(p) => Some(*p),
                _ => None,
            })
            .unwrap_or(PlaceId(1));

        self.current_day_part = day_part;
        let actual_reads = snap.actual_reads().clone();
        let parents = snap.causal_parents();
        let emission = PhysicalEmission::Bell {
            strike_count,
            source_db: 88.0,
        };

        self.finalize_and_observe(
            tick_ms,
            first_place,
            None,
            LawId(100),
            declared,
            actual_reads,
            writes,
            parents,
            Vec::new(),
            false,
            raw_input,
            emission,
        )
    }

    fn check_spec_in_snapshot(
        snap: &mut ReadSnapshot<'_>,
        spec: &ObligationSpec,
    ) -> Result<bool, EngineError> {
        match spec {
            ObligationSpec::CustodyAt { item, target_place } => {
                let mut cur = *item;
                for _ in 0..8 {
                    let Some(ts) = snap.get_thing(cur)? else {
                        return Ok(false);
                    };
                    match ts.custody {
                        Custody::AtPlace(p) => return Ok(p == *target_place),
                        Custody::HeldBy(r) => {
                            return Ok(snap.get_resident_place(r)? == Some(*target_place));
                        }
                        Custody::Inside(parent) => cur = parent,
                    }
                }
                Ok(false)
            }
            ObligationSpec::SealedIntact {
                item,
                expected_mark,
            } => {
                let Some(ts) = snap.get_thing(*item)? else {
                    return Ok(false);
                };
                Ok(matches!(
                    ts.kind,
                    ThingKind::Container {
                        seal: SealFacet::Sealed { mark, .. },
                        cord_nicked: false,
                        ..
                    } if mark == *expected_mark
                ))
            }
            ObligationSpec::RightHeld { right, holder } => {
                let Some(re) = snap.get_right(*right)? else {
                    return Ok(false);
                };
                Ok(re.active && re.holder == *holder)
            }
        }
    }

    fn prepare_speech(
        &self,
        tick_ms: u64,
        actor: ResidentId,
        proposal: &ProposedUtterance,
        source_db: f32,
        mut models: Option<&mut Models>,
    ) -> Result<(AuthorizedUtterance, BTreeMap<ResidentId, Hearing>), EngineError> {
        let profile = &self.residents[&actor];
        let log = self.visible_percepts(actor);
        let memory = self.build_private_memory(actor);
        let place = self
            .ledger
            .resident_place(actor)
            .ok_or(EngineError::UnknownResident(actor))?;
        let dry = RoomChannel {
            metres: 1.,
            barrier: Barrier::Open,
            noise_dbfs: f32::NEG_INFINITY,
            seed: 0,
        };
        let (emitted, auth) = if let Some(m) = models.as_deref_mut() {
            let (wave, lattice) = crate::audio::realize_utterance(
                m,
                log,
                &self.lexicon,
                proposal,
                profile.silero_voice,
                dry,
            )
            .map_err(|e| EngineError::Audio(e.to_string()))?;
            (
                Some(wave),
                EpistemicAuditor::verify_realization(
                    log,
                    &memory,
                    &self.lexicon,
                    profile.dialect,
                    proposal,
                    lattice,
                )?,
            )
        } else {
            (
                None,
                EpistemicAuditor::verify_utterance(
                    log,
                    &memory,
                    &self.lexicon,
                    profile.dialect,
                    proposal,
                )?,
            )
        };
        let mut clean = auth.lattice.clone();
        clean.snr_db = source_db - 40.;
        let mut received = BTreeMap::new();
        for (&rid, ear) in &self.residents {
            let Some(dst) = self.ledger.resident_place(rid) else {
                continue;
            };
            let Some(room) = self.ledger.place(dst) else {
                continue;
            };
            let (band, dir, _) = self.receiver_channel(place, rid, dst, room);
            // Sample the receiver's noise field at performance time. Neither an
            // unrelated global event nor a private inspection advances that field.
            let seed = mix_channel_seed(self.world_seed, tick_ms, rid.0);
            let hearing = if let (Some(m), Some(wave)) = (models.as_deref_mut(), &emitted) {
                let (barrier, insertion_loss) = match dir {
                    RelativeDirection::ThroughShutterOrWindow => (Barrier::LatchedShutter, 13.),
                    RelativeDirection::ThroughDoorway | RelativeDirection::DistantExterior
                        if band.is_low_pass_muffled() =>
                    {
                        (Barrier::TimberDoor, 9.)
                    }
                    _ => (Barrier::Open, 0.),
                };
                let channel = RoomChannel {
                    metres: 10f32.powf((band.mid_loss_db - insertion_loss).max(0.) / 20.),
                    barrier,
                    noise_dbfs: band.ambient_noise_db - source_db - 20.,
                    seed,
                };
                m.listen(&channel.receive(wave), dir)
                    .map_err(|e| EngineError::Audio(e.to_string()))?
                    .0
            } else {
                let lattice = clean.transmit_sampled(band, seed, ear.ear_transducer.as_ref());
                let voice = VoiceCue {
                    register: profile.voice_register,
                    spectral_brightness: if band.is_low_pass_muffled() {
                        profile.spectral_brightness / 2
                    } else {
                        profile.spectral_brightness
                    },
                    direction: dir,
                    snr_db: lattice.snr_db,
                };
                Hearing { lattice, voice }
            };
            // Check the actual receiver distribution before committing any
            // ledger transition. Reuse this one draw when sealing the log.
            if hearing.lattice.snr_db >= -6. {
                EpistemicAuditor::audit_hearing(
                    log,
                    &memory,
                    &self.lexicon,
                    profile.dialect,
                    proposal,
                    &hearing.lattice,
                )?;
            }
            received.insert(rid, hearing);
        }
        Ok((auth, received))
    }

    fn receiver_channel(
        &self,
        src: PlaceId,
        rid: ResidentId,
        dst: PlaceId,
        room: &PlaceState,
    ) -> (BandAttenuation, RelativeDirection, f32) {
        let (mut band, dir, vis) =
            self.channel_between(src, dst, room, self.ledger.rain_noise_db());
        if dir != RelativeDirection::SameRoom
            && self.holds_instrument(&self.held_things(rid), InstrumentKind::EarHorn)
        {
            band.mid_loss_db = (band.mid_loss_db - 5.).max(0.);
            band.high_loss_db = (band.high_loss_db - 4.).max(0.);
        }
        (band, dir, vis)
    }

    fn commit_resident_action(
        &mut self,
        tick_ms: u64,
        actor: ResidentId,
        verb: WorldVerb,
        raw_input: ScheduledInput,
        models: Option<&mut Models>,
    ) -> Result<EventId, EngineError> {
        if !self.residents.contains_key(&actor) {
            return Err(EngineError::UnknownResident(actor));
        }

        match &verb {
            WorldVerb::Assert { proposal }
            | WorldVerb::Ask { proposal }
            | WorldVerb::Recite { proposal } => {
                let (auth,received) = self.prepare_speech(tick_ms, actor, proposal, 68., models)?;
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                let epistemic_ancestors = self.collect_speaker_seal_causes(actor);
                return self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(9),
                    declared,
                    actual_reads,
                    Vec::new(),
                    parents,
                    epistemic_ancestors,
                    false,
                    raw_input,
                    PhysicalEmission::Spoken {
                        utterance: auth,
                        received,
                        source_db: 68.0,
                        speaker_cut_causes: Vec::new(),
                    },
                );
            }
            WorldVerb::Evade {
                proposal,
                responding_to,
            } => {
                let (auth,received) = self.prepare_speech(tick_ms, actor, proposal, 67., models)?;
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                if let Some(ob_id) = responding_to {
                    declared.insert(LedgerKey::Obligation(*ob_id));
                }
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let mut writes = Vec::new();
                if let Some(ob_id) = responding_to {
                    if let Some(ob) = snap.get_obligation(*ob_id)? {
                        let mut next_ob = ob.clone();
                        let changed = match auth.primary_act {
                            Some(ParsedSpeechAct::Accept) => next_ob.accept(actor),
                            Some(ParsedSpeechAct::Refuse) => next_ob.refuse(actor),
                            _ => false,
                        };
                        if changed {
                            writes.push((
                                LedgerKey::Obligation(*ob_id),
                                LedgerValue::Obligation(next_ob),
                            ));
                        }
                    }
                }
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                let epistemic_ancestors = self.collect_speaker_seal_causes(actor);
                return self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(11),
                    declared,
                    actual_reads,
                    writes,
                    parents,
                    epistemic_ancestors,
                    false,
                    raw_input,
                    PhysicalEmission::Spoken {
                        utterance: auth,
                        received,
                        source_db: 67.0,
                        speaker_cut_causes: Vec::new(),
                    },
                );
            }
            WorldVerb::Pledge {
                obligation_id,
                addressee,
                spec,
                deadline_bell,
                proposal,
            } => {
                let ObligationSpec::CustodyAt { item, target_place } = *spec else {
                    return Err(EngineError::PledgeTermsDisagree);
                };
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Obligation(*obligation_id));
                declared.insert(LedgerKey::Thing(item));
                declared.insert(LedgerKey::Place(target_place));
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let terms = SpeechActIntent::Pledge {
                    promisor: self.residents.get(addressee).ok_or(EngineError::UnknownResident(*addressee))?.name,
                    object: Some(LexicalEntity::ObjectKind(Self::read_thing(&mut snap, item)?.apparent_kind)),
                    place: Some(LexicalEntity::PlaceKind(snap.get_place(target_place)?.ok_or(EngineError::UnknownPlace(target_place))?.archetype)),
                };
                if proposal.act != terms {
                    return Err(EngineError::PledgeTermsDisagree);
                }
                let _ = snap.get(&LedgerKey::Obligation(*obligation_id))?;
                let ob_entry = ObligationEntry {
                    id: *obligation_id,
                    promisee: actor,
                    promisor: *addressee,
                    spec: *spec,
                    deadline_bell: u64::from(*deadline_bell),
                    status: ObligationStatus::Offered,
                    touched_by_promisor: false,
                    statute: Some(LawId(7)),
                };
                let writes = vec![(
                    LedgerKey::Obligation(*obligation_id),
                    LedgerValue::Obligation(ob_entry),
                )];
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                let (auth,received) = self.prepare_speech(tick_ms, actor, proposal, 69., models)?;
                let epistemic_ancestors = self.collect_speaker_seal_causes(actor);
                return self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(7),
                    declared,
                    actual_reads,
                    writes,
                    parents,
                    epistemic_ancestors,
                    false,
                    raw_input,
                    PhysicalEmission::Spoken {
                        utterance: auth,
                        received,
                        source_db: 69.0,
                        speaker_cut_causes: Vec::new(),
                    },
                );
            }
            _ => {}
        }

        match verb {
            WorldVerb::Move { via, complete } => {
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Portal(via));
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let portal = Self::read_portal(&mut snap, via)?;
                let dest = portal
                    .other_side(actor_place)
                    .ok_or(EngineError::ActorNotAtPortalEndpoint)?;

                let blocked = portal.aperture != ApertureState::Open || portal.locked;
                let (writes, attempted_only, transition, feedback) = if blocked || !complete {
                    (
                        Vec::new(),
                        true,
                        VisualTransitionKind::AttemptedOrOngoing {
                            predicate: ActionPredicate::Leave,
                            target_kind: portal.name,
                        },
                        Some((
                            portal.name,
                            if blocked {
                                TactileOutcome::Resisted
                            } else {
                                TactileOutcome::Moved
                            },
                        )),
                    )
                } else {
                    (
                        vec![(
                            LedgerKey::ResidentPlace(actor),
                            LedgerValue::ResidentPlace(dest),
                        )],
                        false,
                        VisualTransitionKind::CompletedAction {
                            predicate: ActionPredicate::Leave,
                            target_kind: portal.name,
                            instrument_kind: None,
                        },
                        Some((portal.name, TactileOutcome::Moved)),
                    )
                };
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(1),
                    declared,
                    actual_reads,
                    writes,
                    parents,
                    Vec::new(),
                    attempted_only,
                    raw_input,
                    PhysicalEmission::VisualAndAcoustic {
                        transition,
                        focus_things: Vec::new(),
                        acoustic: Some((AcousticCueKind::Footsteps, 54.0)),
                        actor_feedback: feedback,
                    },
                )
            }
            WorldVerb::Take { item } => {
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Thing(item));
                if let Some(ts) = self.ledger.thing(item) {
                    if let Custody::Inside(cid) = ts.custody {
                        declared.insert(LedgerKey::Thing(cid));
                    }
                }
                for (k, ve) in self.ledger.entries() {
                    if let LedgerValue::Obligation(ob) = &ve.value {
                        if ob.promisor == actor {
                            declared.insert(*k);
                        }
                    }
                }

                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let thing = Self::read_thing(&mut snap, item)?.clone();

                let mut can_take = false;
                match thing.custody {
                    Custody::AtPlace(p) if p == actor_place => can_take = true,
                    Custody::HeldBy(r) if r == actor => can_take = true,
                    Custody::Inside(cid) => {
                        let cont = Self::read_thing(&mut snap, cid)?;
                        let cont_here = cont.custody == Custody::AtPlace(actor_place)
                            || cont.custody == Custody::HeldBy(actor);
                        if let ThingKind::Container {
                            open, locked, seal, ..
                        } = &cont.kind
                        {
                            if cont_here && *open && !*locked && !seal.is_sealed() {
                                can_take = true;
                            }
                        }
                    }
                    _ => {}
                }

                let mut writes = Vec::new();
                let (attempted_only, transition, sound, feedback) = if can_take {
                    let mut moved = thing.clone();
                    moved.custody = Custody::HeldBy(actor);
                    writes.push((LedgerKey::Thing(item), LedgerValue::Thing(moved)));
                    Self::mark_promisor_custody(&mut snap, &declared, actor, item, &mut writes)?;
                    (
                        false,
                        VisualTransitionKind::CompletedAction {
                            predicate: ActionPredicate::Take,
                            target_kind: thing.apparent_kind,
                            instrument_kind: None,
                        },
                        (AcousticCueKind::Footsteps, 46.0),
                        Some((thing.apparent_kind, TactileOutcome::Moved)),
                    )
                } else {
                    (
                        true,
                        VisualTransitionKind::AttemptedOrOngoing {
                            predicate: ActionPredicate::Take,
                            target_kind: thing.apparent_kind,
                        },
                        (AcousticCueKind::LatchRattle, 52.0),
                        Some((thing.apparent_kind, TactileOutcome::Resisted)),
                    )
                };

                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(2),
                    declared,
                    actual_reads,
                    writes,
                    parents,
                    Vec::new(),
                    attempted_only,
                    raw_input,
                    PhysicalEmission::VisualAndAcoustic {
                        transition,
                        focus_things: vec![item],
                        acoustic: Some(sound),
                        actor_feedback: feedback,
                    },
                )
            }
            WorldVerb::Put {
                item,
                into_container,
            } => {
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Thing(item));
                if let Some(cid) = into_container {
                    declared.insert(LedgerKey::Thing(cid));
                }
                for (k, ve) in self.ledger.entries() {
                    if let LedgerValue::Obligation(ob) = &ve.value {
                        if ob.promisor == actor {
                            declared.insert(*k);
                        }
                    }
                }
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let thing = Self::read_thing(&mut snap, item)?.clone();
                if thing.custody != Custody::HeldBy(actor) {
                    return Err(EngineError::ActorDoesNotHoldTool(item));
                }

                let mut target_custody = Custody::AtPlace(actor_place);
                let mut can_put = true;
                if let Some(cid) = into_container {
                    let cont = Self::read_thing(&mut snap, cid)?;
                    let cont_accessible = cont.custody == Custody::AtPlace(actor_place)
                        || cont.custody == Custody::HeldBy(actor);
                    if let ThingKind::Container {
                        open, locked, seal, ..
                    } = &cont.kind
                    {
                        if cont_accessible && *open && !*locked && !seal.is_sealed() {
                            target_custody = Custody::Inside(cid);
                        } else {
                            can_put = false;
                        }
                    } else {
                        can_put = false;
                    }
                }

                let mut writes = Vec::new();
                let (attempted_only, feedback) = if can_put {
                    let mut updated = thing.clone();
                    updated.custody = target_custody;
                    writes.push((LedgerKey::Thing(item), LedgerValue::Thing(updated)));
                    Self::mark_promisor_custody(&mut snap, &declared, actor, item, &mut writes)?;
                    (false, Some((thing.apparent_kind, TactileOutcome::Moved)))
                } else {
                    (true, Some((thing.apparent_kind, TactileOutcome::Resisted)))
                };
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(3),
                    declared,
                    actual_reads,
                    writes,
                    parents,
                    Vec::new(),
                    attempted_only,
                    raw_input,
                    PhysicalEmission::VisualAndAcoustic {
                        transition: if attempted_only {
                            VisualTransitionKind::AttemptedOrOngoing {
                                predicate: ActionPredicate::Carry,
                                target_kind: thing.apparent_kind,
                            }
                        } else {
                            VisualTransitionKind::CompletedAction {
                                predicate: ActionPredicate::Carry,
                                target_kind: thing.apparent_kind,
                                instrument_kind: None,
                            }
                        },
                        focus_things: vec![item],
                        acoustic: Some((AcousticCueKind::Footsteps, 44.0)),
                        actor_feedback: feedback,
                    },
                )
            }
            WorldVerb::Alter { target, op } => {
                self.execute_alter(tick_ms, actor, target, op, raw_input)
            }
            WorldVerb::Inspect { target, instrument } => {
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Thing(target));
                if let Some(ins) = instrument {
                    declared.insert(LedgerKey::Thing(ins));
                }
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let _ = Self::read_thing(&mut snap, target)?;
                if let Some(ins) = instrument {
                    let tool = Self::read_thing(&mut snap, ins)?;
                    if tool.custody != Custody::HeldBy(actor) {
                        return Err(EngineError::ActorDoesNotHoldTool(ins));
                    }
                }
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(5),
                    declared,
                    actual_reads,
                    Vec::new(),
                    parents,
                    Vec::new(),
                    false,
                    raw_input,
                    PhysicalEmission::VisualAndAcoustic {
                        transition: VisualTransitionKind::StaticPresence,
                        focus_things: vec![target],
                        acoustic: None,
                        actor_feedback: None,
                    },
                )
            }
            WorldVerb::GrantRight {
                right,
                to,
                mode,
                minted_child_id,
            } => {
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Right(right));
                if let GrantMode::RevokeChild(cid) = mode {
                    declared.insert(LedgerKey::Right(cid));
                }
                if let Some(mcid) = minted_child_id {
                    declared.insert(LedgerKey::Right(mcid));
                }
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let parent_r = snap
                    .get_right(right)?
                    .ok_or(EngineError::InvalidRightOperation("unknown RightId"))?
                    .clone();
                if !parent_r.active || parent_r.holder != actor {
                    return Err(EngineError::InvalidRightOperation(
                        "actor does not hold active right",
                    ));
                }
                let mut writes = Vec::new();
                match mode {
                    GrantMode::Transfer => {
                        let mut moved = parent_r;
                        moved.holder = to;
                        writes.push((LedgerKey::Right(right), LedgerValue::Right(moved)));
                    }
                    GrantMode::IssueChild => {
                        let cid = minted_child_id.ok_or(EngineError::InvalidRightOperation(
                            "IssueChild requires minted_child_id",
                        ))?;
                        let _ = snap.get(&LedgerKey::Right(cid))?;
                        let child = RightEntry {
                            id: cid,
                            holder: to,
                            scope: parent_r.scope,
                            parent: Some(right),
                            revocable: true,
                            active: true,
                        };
                        writes.push((LedgerKey::Right(cid), LedgerValue::Right(child)));
                    }
                    GrantMode::RevokeChild(cid) => {
                        let mut child = snap
                            .get_right(cid)?
                            .ok_or(EngineError::InvalidRightOperation("unknown child right"))?
                            .clone();
                        if child.parent != Some(right) || !child.revocable {
                            return Err(EngineError::InvalidRightOperation(
                                "right is not revocable child of parent",
                            ));
                        }
                        child.active = false;
                        writes.push((LedgerKey::Right(cid), LedgerValue::Right(child)));
                    }
                }
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(6),
                    declared,
                    actual_reads,
                    writes,
                    parents,
                    Vec::new(),
                    false,
                    raw_input,
                    PhysicalEmission::VisualAndAcoustic {
                        transition: VisualTransitionKind::StaticPresence,
                        focus_things: Vec::new(),
                        acoustic: None,
                        actor_feedback: None,
                    },
                )
            }
            WorldVerb::Fulfill { obligation_id } => {
                let mut declared = BTreeSet::new();
                declared.insert(LedgerKey::ResidentPlace(actor));
                declared.insert(LedgerKey::Obligation(obligation_id));
                let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
                let actor_place = Self::read_resident_place(&mut snap, actor)?;
                let _ = snap.get(&LedgerKey::Obligation(obligation_id))?;
                let actual_reads = snap.actual_reads().clone();
                let parents = snap.causal_parents();
                self.finalize_and_observe(
                    tick_ms,
                    actor_place,
                    Some(actor),
                    LawId(8),
                    declared,
                    actual_reads,
                    Vec::new(),
                    parents,
                    Vec::new(),
                    false,
                    raw_input,
                    PhysicalEmission::VisualAndAcoustic {
                        transition: VisualTransitionKind::StaticPresence,
                        focus_things: Vec::new(),
                        acoustic: None,
                        actor_feedback: None,
                    },
                )
            }
            _ => unreachable!(),
        }
    }

    fn execute_alter(
        &mut self,
        tick_ms: u64,
        actor: ResidentId,
        target: Option<ThingId>,
        op: AlterOp,
        raw_input: ScheduledInput,
    ) -> Result<EventId, EngineError> {
        let mut declared = BTreeSet::new();
        declared.insert(LedgerKey::ResidentPlace(actor));
        if let Some(tid) = target {
            declared.insert(LedgerKey::Thing(tid));
        }
        match &op {
            AlterOp::LockOrUnlock { key, .. } => {
                declared.insert(LedgerKey::Thing(*key));
            }
            AlterOp::SeparateSeal { new_remnant_id } => {
                declared.insert(LedgerKey::Thing(*new_remnant_id));
            }
            AlterOp::ApplySeal { wax_stock, die, .. } => {
                declared.insert(LedgerKey::Thing(*wax_stock));
                declared.insert(LedgerKey::Thing(*die));
            }
            AlterOp::MeltRemnant {
                remnant,
                into_stock,
            } => {
                declared.insert(LedgerKey::Thing(*remnant));
                declared.insert(LedgerKey::Thing(*into_stock));
            }
            AlterOp::ImpressKeyInWax {
                key,
                wax_stock,
                new_impression_id,
            } => {
                declared.insert(LedgerKey::Thing(*key));
                declared.insert(LedgerKey::Thing(*wax_stock));
                declared.insert(LedgerKey::Thing(*new_impression_id));
            }
            AlterOp::CutBlankKey {
                blank_key,
                wax_impression,
                file_tool,
            } => {
                declared.insert(LedgerKey::Thing(*blank_key));
                declared.insert(LedgerKey::Thing(*wax_impression));
                declared.insert(LedgerKey::Thing(*file_tool));
            }
            AlterOp::SetPortal {
                portal,
                lock_with_key,
                ..
            } => {
                declared.insert(LedgerKey::Portal(*portal));
                if let Some((k, _)) = lock_with_key {
                    declared.insert(LedgerKey::Thing(*k));
                }
            }
            AlterOp::OpenContainer | AlterOp::CloseContainer => {}
        }

        let mut snap = ReadSnapshot::new(&self.ledger, declared.clone());
        let actor_place = Self::read_resident_place(&mut snap, actor)?;
        let mut writes: Vec<(LedgerKey, LedgerValue)> = Vec::new();
        let mut focus_things: Vec<ThingId> = target.into_iter().collect();
        let mut attempted_only = false;
        let mut transition = VisualTransitionKind::StaticPresence;
        let mut acoustic: Option<(AcousticCueKind, f32)> = None;
        let mut feedback: Option<(&'static str, TactileOutcome)> = None;

        if matches!(
            op,
            AlterOp::OpenContainer | AlterOp::CloseContainer | AlterOp::LockOrUnlock { .. }
        ) {
            let id = target.ok_or(EngineError::UnknownThing(ThingId(0)))?;
            let custody = Self::read_thing(&mut snap, id)?.custody;
            if custody != Custody::AtPlace(actor_place) && custody != Custody::HeldBy(actor) {
                return Err(EngineError::ContainerOutOfReach(id));
            }
        }
        match op {
            AlterOp::OpenContainer | AlterOp::CloseContainer => {
                let tid = target.ok_or(EngineError::UnknownThing(ThingId(0)))?;
                let mut cont = Self::read_thing(&mut snap, tid)?.clone();
                let want_open = matches!(op, AlterOp::OpenContainer);
                let was_closed = matches!(cont.kind, ThingKind::Container { open: false, .. });
                let kind_name = cont.apparent_kind;
                if try_set_container_open(&mut cont, want_open).is_ok() {
                    writes.push((LedgerKey::Thing(tid), LedgerValue::Thing(cont)));
                    if want_open && was_closed {
                        transition = VisualTransitionKind::CompletedAction {
                            predicate: ActionPredicate::Open,
                            target_kind: kind_name,
                            instrument_kind: None,
                        };
                    }
                    acoustic = Some((AcousticCueKind::LockClick, 54.0));
                    feedback = Some((kind_name, TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    if want_open {
                        transition = VisualTransitionKind::AttemptedOrOngoing {
                            predicate: ActionPredicate::Open,
                            target_kind: kind_name,
                        };
                    }
                    acoustic = Some((AcousticCueKind::LatchRattle, 56.0));
                    feedback = Some((kind_name, TactileOutcome::Resisted));
                }
            }
            AlterOp::LockOrUnlock { key, set_locked } => {
                let tid = target.ok_or(EngineError::UnknownThing(ThingId(0)))?;
                let mut cont = Self::read_thing(&mut snap, tid)?.clone();
                let key_ts = Self::read_thing(&mut snap, key)?.clone();
                if key_ts.custody != Custody::HeldBy(actor) {
                    return Err(EngineError::ActorDoesNotHoldTool(key));
                }
                let kind_name = cont.apparent_kind;
                if try_toggle_container_lock(&mut cont, &key_ts, set_locked).is_ok() {
                    writes.push((LedgerKey::Thing(tid), LedgerValue::Thing(cont)));
                    acoustic = Some((AcousticCueKind::LockClick, 55.0));
                    feedback = Some((kind_name, TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    acoustic = Some((AcousticCueKind::LatchRattle, 57.0));
                    feedback = Some((kind_name, TactileOutcome::Resisted));
                }
            }
            AlterOp::SeparateSeal { new_remnant_id } => {
                let tid = target.ok_or(EngineError::UnknownThing(ThingId(0)))?;
                let mut cont = Self::read_thing(&mut snap, tid)?.clone();
                let _ = snap.get(&LedgerKey::Thing(new_remnant_id))?;
                let kind_name = cont.apparent_kind;
                if let Ok(remnant) =
                    break_container_seal(&mut cont, new_remnant_id, Custody::HeldBy(actor))
                {
                    writes.push((LedgerKey::Thing(tid), LedgerValue::Thing(cont)));
                    writes.push((
                        LedgerKey::Thing(new_remnant_id),
                        LedgerValue::Thing(remnant),
                    ));
                    focus_things.push(new_remnant_id);
                    transition = VisualTransitionKind::CompletedAction {
                        predicate: ActionPredicate::BreakSeal,
                        target_kind: "печать",
                        instrument_kind: None,
                    };
                    acoustic = Some((AcousticCueKind::WaxCrack, 51.0));
                    feedback = Some((kind_name, TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    feedback = Some((kind_name, TactileOutcome::Resisted));
                }
            }
            AlterOp::ApplySeal {
                wax_stock,
                die,
                wax_units,
            } => {
                let tid = target.ok_or(EngineError::UnknownThing(ThingId(0)))?;
                let mut cont = Self::read_thing(&mut snap, tid)?.clone();
                let mut stock = Self::read_thing(&mut snap, wax_stock)?.clone();
                let die_ts = Self::read_thing(&mut snap, die)?.clone();
                if stock.custody != Custody::HeldBy(actor)
                    && stock.custody != Custody::AtPlace(actor_place)
                {
                    return Err(EngineError::ActorDoesNotHoldTool(wax_stock));
                }
                if die_ts.custody != Custody::HeldBy(actor)
                    && die_ts.custody != Custody::AtPlace(actor_place)
                {
                    return Err(EngineError::ActorDoesNotHoldTool(die));
                }
                let kind_name = cont.apparent_kind;
                if apply_seal_from_wax(&mut cont, &mut stock, &die_ts, wax_units).is_ok() {
                    writes.push((LedgerKey::Thing(wax_stock), LedgerValue::Thing(stock)));
                    writes.push((LedgerKey::Thing(tid), LedgerValue::Thing(cont)));
                    feedback = Some((kind_name, TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    feedback = Some((kind_name, TactileOutcome::Resisted));
                }
            }
            AlterOp::MeltRemnant {
                remnant,
                into_stock,
            } => {
                let mut rem = Self::read_thing(&mut snap, remnant)?.clone();
                let mut stock = Self::read_thing(&mut snap, into_stock)?.clone();
                if let (
                    ThingKind::WaxRemnant {
                        ref mut units,
                        ref mut broken_seal,
                        ..
                    },
                    ThingKind::WaxStock {
                        units: ref mut stock_u,
                    },
                ) = (&mut rem.kind, &mut stock.kind)
                {
                    *stock_u += *units;
                    *units = 0;
                    *broken_seal = false;
                    writes.push((LedgerKey::Thing(remnant), LedgerValue::Thing(rem)));
                    writes.push((LedgerKey::Thing(into_stock), LedgerValue::Thing(stock)));
                    focus_things.push(into_stock);
                    feedback = Some(("воск", TactileOutcome::Yielded));
                }
            }
            AlterOp::ImpressKeyInWax {
                key,
                wax_stock,
                new_impression_id,
            } => {
                let key_ts = Self::read_thing(&mut snap, key)?.clone();
                let mut stock = Self::read_thing(&mut snap, wax_stock)?.clone();
                let _ = snap.get(&LedgerKey::Thing(new_impression_id))?;
                if let Ok(imp) = impress_key_into_wax(
                    &key_ts,
                    &mut stock,
                    1,
                    new_impression_id,
                    Custody::HeldBy(actor),
                ) {
                    writes.push((LedgerKey::Thing(wax_stock), LedgerValue::Thing(stock)));
                    writes.push((LedgerKey::Thing(new_impression_id), LedgerValue::Thing(imp)));
                    focus_things.push(new_impression_id);
                    feedback = Some(("воск", TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    feedback = Some(("воск", TactileOutcome::Resisted));
                }
            }
            AlterOp::CutBlankKey {
                blank_key,
                wax_impression,
                file_tool,
            } => {
                let mut blank = Self::read_thing(&mut snap, blank_key)?.clone();
                let imp = Self::read_thing(&mut snap, wax_impression)?.clone();
                let tool = Self::read_thing(&mut snap, file_tool)?.clone();
                if tool.custody != Custody::HeldBy(actor) {
                    return Err(EngineError::ActorDoesNotHoldTool(file_tool));
                }
                if file_blank_key_from_wax_impression(&mut blank, &tool, &imp).is_ok() {
                    writes.push((LedgerKey::Thing(blank_key), LedgerValue::Thing(blank)));
                    focus_things.push(blank_key);
                    acoustic = Some((AcousticCueKind::LatchRattle, 49.0));
                    feedback = Some(("ключ", TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    feedback = Some(("ключ", TactileOutcome::Resisted));
                }
            }
            AlterOp::SetPortal {
                portal,
                aperture,
                lock_with_key,
            } => {
                let mut p = Self::read_portal(&mut snap, portal)?.clone();
                if p.place_a != actor_place && p.place_b != actor_place {
                    return Err(EngineError::ActorNotAtPortalEndpoint);
                }
                let mut ok = true;
                if let Some((key_id, set_locked)) = lock_with_key {
                    let k_ts = Self::read_thing(&mut snap, key_id)?;
                    let bit = match k_ts.kind {
                        ThingKind::KeyMetal { bitting } => bitting,
                        _ => None,
                    };
                    if !p.try_set_atmosphere_and_lock(aperture, bit, set_locked) {
                        ok = false;
                    }
                } else if !p.try_set_aperture(aperture) {
                    ok = false;
                }
                if ok {
                    let pname = p.name;
                    writes.push((LedgerKey::Portal(portal), LedgerValue::Portal(p)));
                    acoustic = Some((AcousticCueKind::LockClick, 55.0));
                    feedback = Some((pname, TactileOutcome::Yielded));
                } else {
                    attempted_only = true;
                    acoustic = Some((AcousticCueKind::LatchRattle, 56.0));
                    feedback = Some((p.name, TactileOutcome::Resisted));
                }
            }
        }

        let actual_reads = snap.actual_reads().clone();
        let parents = snap.causal_parents();
        self.finalize_and_observe(
            tick_ms,
            actor_place,
            Some(actor),
            LawId(4),
            declared,
            actual_reads,
            writes,
            parents,
            Vec::new(),
            attempted_only,
            raw_input,
            PhysicalEmission::VisualAndAcoustic {
                transition,
                focus_things,
                acoustic,
                actor_feedback: feedback,
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn finalize_and_observe(
        &mut self,
        tick_ms: u64,
        place: PlaceId,
        actor: Option<ResidentId>,
        law_clause: LawId,
        declared_reads: BTreeSet<LedgerKey>,
        actual_reads: BTreeSet<LedgerKey>,
        writes: Vec<(LedgerKey, LedgerValue)>,
        parents: Vec<EventId>,
        epistemic_ancestors: Vec<EventId>,
        attempted_only: bool,
        input: ScheduledInput,
        emission: PhysicalEmission,
    ) -> Result<EventId, EngineError> {
        let seq = self.events.len() as u64;
        let id = compute_event_id(
            seq,
            tick_ms,
            place,
            actor,
            law_clause,
            &actual_reads,
            &writes,
            &parents,
            &epistemic_ancestors,
            attempted_only,
            &input,
            &emission,
        );

        self.ledger.apply_alter(id, &[], writes.clone())?;

        let ev = CausalEvent {
            id,
            seq,
            tick_ms,
            place,
            actor,
            law_clause,
            declared_reads,
            actual_reads: actual_reads.clone(),
            writes,
            parents,
            epistemic_ancestors,
            attempted_only,
            input: input.clone(),
            emission,
        };
        if let (Some(speaker), PhysicalEmission::Spoken { utterance, .. }) =
            (ev.actor, &ev.emission)
        {
            self.private_audit_grades
                .push((seq, speaker, utterance.grade.clone()));
        }
        self.observe_event(&ev);
        self.events.push(ev);
        self.schedule_log.push(input);
        Ok(id)
    }

    fn observe_event(&mut self, ev: &CausalEvent) {
        let rain_db = self.ledger.rain_noise_db();
        let resident_ids: Vec<ResidentId> = self.residents.keys().copied().collect();
        let sampled_versions: Vec<(LedgerKey, u64)> = ev
            .actual_reads
            .iter()
            .filter_map(|k| self.ledger.get_untracked(k).map(|ve| (*k, ve.version)))
            .collect();

        for rid in resident_ids {
            let Some(obs_place_id) = self.ledger.resident_place(rid) else {
                continue;
            };
            let Some(obs_place) = self.ledger.place(obs_place_id).cloned() else {
                continue;
            };
            let holdings = self.held_things(rid);
            let has_loupe = self.holds_instrument(&holdings, InstrumentKind::SealLoupe);
            let (band,direction,vis_trans)=self.receiver_channel(ev.place,rid,obs_place_id,&obs_place);

            let src_light = self
                .ledger
                .place(ev.place)
                .map(|p| self.effective_room_light(ev.place, p))
                .unwrap_or(0.5);
            let obs_light = self.effective_room_light(obs_place_id, &obs_place);
            let seen_clarity = (vis_trans * src_light).clamp(0.0, 1.0);
            let place_cue = PlaceCue {
                archetype: obs_place.archetype,
                indoor: obs_place.indoor,
                light_level: obs_light,
            };
            let day_part_cue = DayPart::observe(
                self.current_day_part,
                obs_place.sky_visible || matches!(ev.emission, PhysicalEmission::Bell { .. }),
            );
            // An inaudible event cannot advance the next local channel draw.
            let local_seq = self.percept_logs[&rid].len() as u64;
            let channel_seed = mix_channel_seed(self.world_seed, local_seq, rid.0);

            match &ev.emission {
                PhysicalEmission::Bell {
                    strike_count,
                    source_db,
                } => {
                    let bell_band = if obs_place.indoor {
                        BandAttenuation {
                            low_loss_db: 9.0,
                            mid_loss_db: 14.0,
                            high_loss_db: 22.0,
                            ambient_noise_db: obs_place.ambient_noise_db + rain_db * 0.4,
                        }
                    } else {
                        BandAttenuation {
                            low_loss_db: 3.0,
                            mid_loss_db: 5.0,
                            high_loss_db: 8.0,
                            ambient_noise_db: obs_place.ambient_noise_db + rain_db,
                        }
                    };
                    let snr = source_db - bell_band.low_loss_db - bell_band.ambient_noise_db;
                    if snr >= -2.0 {
                        self.percept_logs.get_mut(&rid).unwrap().record_observation(
                            day_part_cue,
                            place_cue,
                            PerceptObservation::Acoustic {
                                cue: AcousticCueKind::ChurchBell {
                                    strike_count: *strike_count,
                                },
                                direction: RelativeDirection::DistantExterior,
                                snr_db: snr,
                            },
                            vec![ev.id],
                            sampled_versions.clone(),
                            ev.tick_ms,
                            bell_band,
                            channel_seed,
                            holdings,
                        );
                    }
                }
                PhysicalEmission::Spoken { received, .. } => {
                    let channel_seed = mix_channel_seed(self.world_seed, ev.tick_ms, rid.0);
                    let speaker_id = ev.actor.unwrap();
                    let speaker_prof = &self.residents[&speaker_id];
                    let Hearing{lattice:rx_lat,voice:voice_cue} = received[&rid].clone();

                    if rx_lat.snr_db >= -6.0 {
                        let co_vis = if seen_clarity >= 0.22 {
                            Some(self.face_cue(rid, speaker_prof, seen_clarity, true))
                        } else {
                            None
                        };
                        self.percept_logs.get_mut(&rid).unwrap().record_observation(
                            day_part_cue,
                            place_cue,
                            PerceptObservation::Speech {
                                voice: voice_cue,
                                co_visible_actor: co_vis,
                                lattice: rx_lat,
                            },
                            vec![ev.id],
                            sampled_versions.clone(),
                            ev.tick_ms,
                            band,
                            channel_seed,
                            holdings,
                        );
                    } else if rx_lat.snr_db >= -10.5 {
                        self.percept_logs.get_mut(&rid).unwrap().record_observation(
                            day_part_cue,
                            place_cue,
                            PerceptObservation::Acoustic {
                                cue: AcousticCueKind::UnintelligibleMurmur,
                                direction,
                                snr_db: rx_lat.snr_db,
                            },
                            vec![ev.id],
                            sampled_versions.clone(),
                            ev.tick_ms,
                            band,
                            channel_seed,
                            holdings,
                        );
                    }
                }
                PhysicalEmission::VisualAndAcoustic {
                    transition,
                    focus_things,
                    acoustic,
                    actor_feedback,
                } => {
                    if ev.actor == Some(rid) {
                        if let Some((target_kind, outcome)) = actor_feedback {
                            self.percept_logs.get_mut(&rid).unwrap().record_observation(
                                day_part_cue,
                                place_cue,
                                PerceptObservation::ActionFeedback {
                                    target_kind,
                                    outcome: *outcome,
                                },
                                vec![ev.id],
                                sampled_versions.clone(),
                                ev.tick_ms,
                                band,
                                channel_seed ^ 1,
                                holdings.clone(),
                            );
                        }
                    }

                    if seen_clarity >= 0.18 {
                        let actors =
                            self.build_room_actor_cues(rid, ev.place, None, seen_clarity, ev.actor);
                        let actor_idx = ev.actor.and_then(|aid| {
                            let aname = self.residents[&aid].name;
                            let acoat = self.residents[&aid].coat;
                            let astat = self.residents[&aid].stature;
                            actors
                                .iter()
                                .position(|c| {
                                    c.recognized_name == Some(aname)
                                        || (c.coat == acoat && c.stature == astat)
                                })
                                .map(|i| i as u16)
                        });
                        let can_use_loupe = has_loupe && direction == RelativeDirection::SameRoom;
                        let objects = self.build_room_object_cues(
                            ev.place,
                            rid,
                            seen_clarity,
                            can_use_loupe,
                            focus_things,
                            match &ev.input {
                                ScheduledInput::ResidentAction { actor, verb: WorldVerb::Inspect { target, .. }, .. } if *actor == rid => Some(*target),
                                _ => None,
                            },
                        );
                        self.percept_logs.get_mut(&rid).unwrap().record_observation(
                            day_part_cue,
                            place_cue,
                            PerceptObservation::Visual {
                                actors,
                                objects,
                                transition: *transition,
                                actor_cue_index: actor_idx,
                            },
                            vec![ev.id],
                            sampled_versions.clone(),
                            ev.tick_ms,
                            band,
                            channel_seed ^ 2,
                            holdings.clone(),
                        );
                    } else if let Some((cue_kind, src_db)) = acoustic {
                        let loss = match cue_kind {
                            AcousticCueKind::WaxCrack | AcousticCueKind::LockClick => {
                                band.high_loss_db * 0.6 + band.mid_loss_db * 0.4
                            }
                            _ => band.mid_loss_db,
                        };
                        let snr = src_db - loss - band.ambient_noise_db;
                        if snr >= -3.0 {
                            self.percept_logs.get_mut(&rid).unwrap().record_observation(
                                day_part_cue,
                                place_cue,
                                PerceptObservation::Acoustic {
                                    cue: *cue_kind,
                                    direction,
                                    snr_db: snr,
                                },
                                vec![ev.id],
                                sampled_versions.clone(),
                                ev.tick_ms,
                                band,
                                channel_seed ^ 3,
                                holdings,
                            );
                        }
                    }
                }
            }
        }
    }

    fn channel_between(
        &self,
        src: PlaceId,
        dst: PlaceId,
        dst_place: &PlaceState,
        rain_db: f32,
    ) -> (BandAttenuation, RelativeDirection, f32) {
        let local_floor = dst_place.ambient_noise_db
            + if dst_place.indoor {
                rain_db * 0.35
            } else {
                rain_db
            };
        if src == dst {
            return (
                BandAttenuation {
                    low_loss_db: 0.0,
                    mid_loss_db: 0.0,
                    high_loss_db: 0.0,
                    ambient_noise_db: local_floor,
                },
                RelativeDirection::SameRoom,
                1.0,
            );
        }
        let mut best: Option<(BandAttenuation, RelativeDirection, f32)> = None;
        for ve in self.ledger.entries().values() {
            if let LedgerValue::Portal(p) = &ve.value {
                if p.connects(src, dst) {
                    let mut b = p.current_attenuation(rain_db);
                    b.ambient_noise_db = b.ambient_noise_db.max(local_floor);
                    let dir = match p.aperture {
                        ApertureState::Shuttered => RelativeDirection::ThroughShutterOrWindow,
                        ApertureState::Open | ApertureState::Closed => {
                            RelativeDirection::ThroughDoorway
                        }
                    };
                    let vis = p.visual_transmittance();
                    if best.map_or(true, |(prev_b, _, _)| b.mid_loss_db < prev_b.mid_loss_db) {
                        best = Some((b, dir, vis));
                    }
                }
            }
        }
        best.unwrap_or((
            BandAttenuation::thick_wall(local_floor + 6.0),
            RelativeDirection::DistantExterior,
            0.0,
        ))
    }

    fn effective_room_light(&self, place_id: PlaceId, place: &PlaceState) -> f32 {
        let daylight_factor = match self.current_day_part {
            DayPart::Dawn => 0.55,
            DayPart::Morning | DayPart::Midday => 1.0,
            DayPart::Dusk => 0.44,
            DayPart::Night => 0.16,
        };
        let mut lantern_here = false;
        for ve in self.ledger.entries().values() {
            if let LedgerValue::Thing(ts) = &ve.value {
                if matches!(
                    ts.kind,
                    ThingKind::Tool {
                        instrument: InstrumentKind::Lantern
                    }
                ) {
                    let here = match ts.custody {
                        Custody::AtPlace(p) => p == place_id,
                        Custody::HeldBy(r) => self.ledger.resident_place(r) == Some(place_id),
                        Custody::Inside(_) => false,
                    };
                    if here {
                        lantern_here = true;
                        break;
                    }
                }
            }
        }
        place.effective_light(daylight_factor, lantern_here)
    }

    fn held_things(&self, resident: ResidentId) -> Vec<ThingId> {
        self.ledger
            .entries()
            .values()
            .filter_map(|ve| match &ve.value {
                LedgerValue::Thing(ts) if ts.custody == Custody::HeldBy(resident) => Some(ts.id),
                _ => None,
            })
            .collect()
    }

    fn holds_instrument(&self, holdings: &[ThingId], want: InstrumentKind) -> bool {
        holdings.iter().any(|&tid| {
            self.ledger.thing(tid).map_or(false, |ts| {
                matches!(ts.kind, ThingKind::Tool { instrument } if instrument == want)
            })
        })
    }

    fn face_cue(&self, observer: ResidentId, person: &ResidentProfile, clarity: f32, speaking: bool) -> VisualActorCue {
        let mut cue = VisualActorCue::observe(person.name, person.coat, person.stature, clarity, speaking);
        if !self.residents[&observer].endowment.acquaintances.iter().any(|p| p.name == person.name) {
            cue.recognized_name = None;
        }
        cue
    }

    fn build_room_actor_cues(

        &self,
        observer: ResidentId,
        place_id: PlaceId,
        skip_self: Option<ResidentId>,
        clarity: f32,
        prioritize_actor: Option<ResidentId>,
    ) -> Vec<VisualActorCue> {
        let mut ordered: Vec<ResidentId> = Vec::new();
        if let Some(pa) = prioritize_actor {
            if self.ledger.resident_place(pa) == Some(place_id) && Some(pa) != skip_self {
                ordered.push(pa);
            }
        }
        for &rid in self.residents.keys() {
            if Some(rid) != skip_self
                && Some(rid) != prioritize_actor
                && self.ledger.resident_place(rid) == Some(place_id)
            {
                ordered.push(rid);
            }
        }
        ordered
            .into_iter()
            .map(|rid| {
                let p = &self.residents[&rid];
                self.face_cue(observer, p, clarity, false)
            })
            .collect()
    }

    fn build_room_object_cues(
        &self,
        place_id: PlaceId,
        observer: ResidentId,
        clarity: f32,
        has_loupe: bool,
        focus_things: &[ThingId],
        personal_inspection: Option<ThingId>,
    ) -> Vec<ObjectFacetCue> {
        let mut out = Vec::new();
        for ve in self.ledger.entries().values() {
            let LedgerValue::Thing(ts) = &ve.value else {
                continue;
            };
            if matches!(ts.kind, ThingKind::WaxRemnant { units: 0, .. }) {
                continue;
            }
            let (visible_here, accessible, close_insp) = match ts.custody {
                Custody::AtPlace(p) if p == place_id => {
                    (true, true, focus_things.contains(&ts.id) || has_loupe)
                }
                Custody::HeldBy(r) if r == observer => (true, true, true),
                Custody::HeldBy(r)
                    if self.ledger.resident_place(r) == Some(place_id)
                        && (focus_things.contains(&ts.id) || clarity >= 0.60) =>
                {
                    (true, focus_things.contains(&ts.id), has_loupe)
                }
                Custody::Inside(cid) => {
                    let open_here = self.ledger.thing(cid).map_or(false, |cont| {
                        let ch = cont.custody == Custody::AtPlace(place_id)
                            || cont.custody == Custody::HeldBy(observer);
                        let co = matches!(cont.kind, ThingKind::Container { open: true, .. });
                        ch && co && clarity >= 0.45
                    });
                    (open_here, open_here, has_loupe)
                }
                _ => (false, false, false),
            };
            if !visible_here {
                continue;
            }
            if let Some(mut cue) =
                ObjectFacetCue::observe_thing(ts, clarity, has_loupe, close_insp, accessible)
            {
                if cue.apparent_kind == crate::percept::REFERENCE_DIE && (personal_inspection != Some(ts.id) || !matches!(ts.kind,ThingKind::SealDie{..})) {
                    cue.seal = None;
                }
                out.push(cue);
            }
        }
        out
    }

    fn collect_speaker_seal_causes(&self, speaker: ResidentId) -> Vec<EventId> {
        let mut set = BTreeSet::new();
        if let Some(log) = self.percept_logs.get(&speaker) {
            for sp in log.sealed_slice() {
                for &cid in &sp.provenance().cause_events {
                    if cid != EventId::GENESIS {
                        set.insert(cid);
                    }
                }
            }
        }
        set.into_iter().collect()
    }

    fn read_resident_place(
        snap: &mut ReadSnapshot<'_>,
        r: ResidentId,
    ) -> Result<PlaceId, EngineError> {
        snap.get_resident_place(r)?
            .ok_or(EngineError::UnknownResident(r))
    }

    fn read_portal<'a>(
        snap: &mut ReadSnapshot<'a>,
        p: PortalId,
    ) -> Result<&'a PortalState, EngineError> {
        snap.get_portal(p)?.ok_or(EngineError::UnknownPortal(p))
    }

    fn read_thing<'a>(
        snap: &mut ReadSnapshot<'a>,
        t: ThingId,
    ) -> Result<&'a ThingState, EngineError> {
        snap.get_thing(t)?.ok_or(EngineError::UnknownThing(t))
    }

    fn mark_promisor_custody(
        snap: &mut ReadSnapshot<'_>,
        declared: &BTreeSet<LedgerKey>,
        actor: ResidentId,
        item: ThingId,
        writes: &mut Vec<(LedgerKey, LedgerValue)>,
    ) -> Result<(), EngineError> {
        for k in declared {
            if let LedgerKey::Obligation(oid) = k {
                if let Some(ob) = snap.get_obligation(*oid)? {
                    if ob.promisor == actor
                        && matches!(ob.spec, ObligationSpec::CustodyAt { item: want, .. } if want == item)
                        && !ob.touched_by_promisor
                    {
                        let mut next = ob.clone();
                        next.record_actor_touch(actor);
                        writes.push((*k, LedgerValue::Obligation(next)));
                    }
                }
            }
        }
        Ok(())
    }
}

trait PortalLockExt {
    fn try_set_atmosphere_and_lock(
        &mut self,
        aperture: ApertureState,
        key_bit: Option<crate::ledger::BittingId>,
        set_locked: bool,
    ) -> bool;
}

impl PortalLockExt for PortalState {
    fn try_set_atmosphere_and_lock(
        &mut self,
        aperture: ApertureState,
        key_bit: Option<crate::ledger::BittingId>,
        set_locked: bool,
    ) -> bool {
        if set_locked {
            if !self.try_set_aperture(aperture) {
                return false;
            }
            self.try_set_locked_with_key(key_bit, true)
        } else {
            if !self.try_set_locked_with_key(key_bit, false) {
                return false;
            }
            self.try_set_aperture(aperture)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_event_id(
    seq: u64,
    tick_ms: u64,
    place: PlaceId,
    actor: Option<ResidentId>,
    law_clause: LawId,
    actual_reads: &BTreeSet<LedgerKey>,
    writes: &[(LedgerKey, LedgerValue)],
    parents: &[EventId],
    epistemic_ancestors: &[EventId],
    attempted_only: bool,
    input: &ScheduledInput,
    emission: &PhysicalEmission,
) -> EventId {
    let mut h = Hasher::with_domain("gorodok.causal_event/v3");
    h.u64(seq);
    h.u64(tick_ms);
    h.u32(place.0);
    match actor {
        Some(r) => {
            h.u8(1);
            h.u32(r.0);
        }
        None => h.u8(0),
    }
    h.u32(law_clause.0);
    h.u8(u8::from(attempted_only));
    h.u32(actual_reads.len() as u32);
    for k in actual_reads {
        k.hash_into(&mut h);
    }
    h.u32(writes.len() as u32);
    for (k, v) in writes {
        k.hash_into(&mut h);
        v.hash_into(&mut h);
    }
    h.u32(parents.len() as u32);
    for p in parents {
        h.digest(&p.0);
    }
    h.u32(epistemic_ancestors.len() as u32);
    for ep in epistemic_ancestors {
        h.digest(&ep.0);
    }
    // Two indistinguishable performances can cite different percepts. Commit
    // the typed proposal privately; a listener still receives only the hearing.
    if let ScheduledInput::ResidentAction {
        verb: WorldVerb::Assert { proposal } | WorldVerb::Ask { proposal }
            | WorldVerb::Recite { proposal } | WorldVerb::Evade { proposal, .. }
            | WorldVerb::Pledge { proposal, .. },
        ..
    } = input {
        h.u8(1);
        h.field_bytes(&borsh::to_vec(proposal).expect("in-memory speech proposal"));
    } else {
        h.u8(0);
    }
    match emission {
        PhysicalEmission::VisualAndAcoustic {
            transition,
            focus_things,
            acoustic,
            actor_feedback,
        } => {
            h.u8(1);
            transition.hash_into(&mut h);
            h.u64(focus_things.len() as u64);
            for id in focus_things {
                h.u64(id.0);
            }
            h.u8(acoustic.is_some() as u8);
            if let Some((cue, db)) = acoustic {
                cue.hash_into(&mut h);
                h.f32_canon(*db);
            }
            h.u8(actor_feedback.is_some() as u8);
            if let Some((target, outcome)) = actor_feedback {
                h.field_str(target);
                h.u8(outcome.tag());
            }
        }
        PhysicalEmission::Spoken {
            utterance,
            received,
            source_db,
            speaker_cut_causes,
        } => {
            h.u8(2);
            utterance.lattice.hash_into(&mut h);
            h.f32_canon(*source_db);
            h.u64(received.len() as u64);
            for (id, hearing) in received {
                h.u32(id.0);
                hearing.lattice.hash_into(&mut h);
                hearing.voice.hash_into(&mut h);
            }
            h.u64(speaker_cut_causes.len() as u64);
            for cause in speaker_cut_causes {
                cause.hash_into(&mut h);
            }
        }
        PhysicalEmission::Bell {
            strike_count,
            source_db,
        } => {
            h.u8(3);
            h.u8(*strike_count);
            h.f32_canon(*source_db);
        }
    }
    EventId(h.finish())
}

fn mix_channel_seed(world_seed: u64, local_seq: u64, observer_id: u32) -> u64 {
    let mut z = world_seed
        ^ local_seq.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ ((observer_id as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9));
    z = (z ^ (z >> 30)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::*;
    use crate::epistemic::UtteranceMode;
    use crate::phoneme::IntonationContour;

    fn proposal(act: SpeechActIntent) -> ProposedUtterance {
        ProposedUtterance {
            act,
            contour: IntonationContour::Ik1Declarative,
            mode: UtteranceMode::NonAssertoric,
        }
    }
    fn perform(w: &mut World, verb: WorldVerb) -> Result<EventId, EngineError> {
        w.commit(ScheduledInput::ResidentAction {
            tick_ms: w.events.len() as u64 + 1,
            actor: RES_PYOTR,
            verb,
        })
    }

    #[test]
    fn pledge_checks_courier_item_and_destination_before_writing() {
        let mut world = build_berezovka_world();
        let offer = |promisor, kind, place| WorldVerb::Pledge {
            obligation_id: OBLIGATION_NIKITA_MAILBAG,
            addressee: RES_NIKITA,
            deadline_bell: 1,
            spec: ObligationSpec::CustodyAt {
                item: THING_SUMA,
                target_place: PLACE_LAVKA,
            },
            proposal: proposal(SpeechActIntent::Pledge {
                promisor,
                object: Some(LexicalEntity::ObjectKind(kind)),
                place: Some(LexicalEntity::PlaceKind(place)),
            }),
        };
        let genesis = world.ledger.state_digest();
        for verb in [
            offer("Пётр", "сума", "лавка"),
            offer("Никита", "письмо", "лавка"),
            offer("Никита", "сума", "контора"),
        ] {
            assert_eq!(
                perform(&mut world, verb),
                Err(EngineError::PledgeTermsDisagree)
            );
            assert_eq!(world.ledger.state_digest(), genesis);
            assert!(world.events.is_empty());
        }
        perform(&mut world, offer("Никита", "сума", "лавка")).unwrap();
    }

    #[test]
    fn container_operations_require_reach_and_only_opening_shows_open() {
        let mut world = build_berezovka_world();
        let alter = |op| WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op,
        };
        let lock = |set_locked| AlterOp::LockOrUnlock {
            key: THING_OFFICIAL_KEY,
            set_locked,
        };
        let mut remote = world.clone();
        perform(
            &mut remote,
            WorldVerb::Move {
                via: PORTAL_KONTORA_DOOR,
                complete: true,
            },
        )
        .unwrap();
        for op in [lock(false), AlterOp::OpenContainer, AlterOp::CloseContainer] {
            assert_eq!(
                perform(&mut remote, alter(op)),
                Err(EngineError::ContainerOutOfReach(THING_SUNDUK))
            );
        }
        for (op, opened) in [
            (lock(false), false),
            (AlterOp::OpenContainer, true),
            (AlterOp::CloseContainer, false),
            (lock(true), false),
        ] {
            perform(&mut world, alter(op)).unwrap();
            let e = world.events.last().unwrap();
            assert!(!e.attempted_only);
            assert_eq!(
                matches!(
                    e.emission,
                    PhysicalEmission::VisualAndAcoustic {
                        transition: VisualTransitionKind::CompletedAction {
                            predicate: ActionPredicate::Open,
                            ..
                        },
                        ..
                    }
                ),
                opened
            );
        }
    }

    #[test]
    fn event_addresses_commit_to_the_emitted_utterance() {
        let mut a = build_berezovka_world();
        let mut b = a.clone();
        let say = |act| WorldVerb::Evade {
            proposal: proposal(act),
            responding_to: None,
        };
        assert_ne!(
            perform(&mut a, say(SpeechActIntent::Accept)).unwrap(),
            perform(&mut b, say(SpeechActIntent::Evade)).unwrap()
        );
    }

    #[test]
    fn same_recitation_with_distinct_sources_has_distinct_addresses_not_hearings() {
        let mut a = build_berezovka_world();
        let mut read = || {
            perform(&mut a, WorldVerb::Inspect { target: THING_VERSE_SCROLL, instrument: None }).unwrap();
            a.visible_percepts(RES_PYOTR).iter().rev().find(|p| matches!(&p.observation,
                PerceptObservation::Visual { objects, .. } if objects.iter().any(|o| o.inscription_text == Some(PUSHKIN_VERSE_LINE))))
                .unwrap().seq
        };
        let (first, second) = (read(), read());
        assert_ne!(first, second);
        let mut b = a.clone();
        let recite = |source_seq| WorldVerb::Recite { proposal: ProposedUtterance {
            act: SpeechActIntent::Recite { source_seq },
            contour: IntonationContour::Ik1Declarative,
            mode: UtteranceMode::Recite,
        }};
        assert_ne!(perform(&mut a, recite(first)).unwrap(), perform(&mut b, recite(second)).unwrap());
        assert_eq!(a.events.last().unwrap().emission, b.events.last().unwrap().emission);
        assert_eq!(a.visible_percepts(RES_MARFA), b.visible_percepts(RES_MARFA));
    }

    #[test]
    fn unseen_coat_and_uninspected_die_do_not_enter_private_memory() {
        let world = build_berezovka_world();
        let mut people = world.residents.clone();
        people.get_mut(&RES_DUNYA).unwrap().coat = "шуба";
        let other = World::new(
            world.world_seed,
            world.initial_day_part,
            Some(DieMarkId(919)),
            world.initial_ledger.clone(),
            people.into_values().collect(),
        )
        .unwrap();
        let memory = world.build_private_memory(RES_EREMEI);
        assert_eq!(world.visible_percepts(RES_EREMEI), other.visible_percepts(RES_EREMEI));
        assert_eq!(memory, other.build_private_memory(RES_EREMEI));
        assert!(!memory.is_known_resident("Дуня"));
        assert_eq!(memory.known_official_seal_mark(), None);
    }
    #[test]
    fn only_the_inspector_learns_the_reference_mark() {
        use crate::town::{OFFICIAL_UYEZD_MARK, RES_MARFA, RES_PYOTR, THING_OFFICIAL_DIE};
        let mut w = build_berezovka_world();
        assert_eq!(
            w.build_private_memory(RES_PYOTR).known_official_seal_mark(),
            None
        );
        w.commit(ScheduledInput::ResidentAction {
            actor: RES_PYOTR,
            tick_ms: 100,
            verb: WorldVerb::Inspect {
                target: THING_OFFICIAL_DIE,
                instrument: None,
            },
        })
        .unwrap();
        assert_eq!(
            w.build_private_memory(RES_PYOTR).known_official_seal_mark(),
            Some(OFFICIAL_UYEZD_MARK)
        );
        assert_eq!(
            w.build_private_memory(RES_MARFA).known_official_seal_mark(),
            None
        );
    }
}

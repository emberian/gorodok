//! Почтовая станция «Берёзовка»: 12-resident provincial Russian town scenario exercising
//! conserved ledger physics, 50 Hz IPA phoneme lattices across regional and learner dialects,
//! Russian aspectual and evidential non-escalation (`мол`, `говорят`, `якобы`, `оказывается`),
//! oral verse drift between dialectal valleys, perceptual indistinguishability, and
//! counterfactual witness erasure.

use crate::epistemic::{
    AuditGrade, AuditRefusal, DeductionRule, EvidenceTerm, LieEdit, LieMotive, LieSpec,
    ProposedUtterance, SpeechActIntent, UtteranceMode, TAU_MOL_VOICE_ID,
};
use crate::ledger::{
    ApertureState, BittingId, Custody, DieMarkId, EventId, GrantMode, InstrumentKind, LedgerKey,
    LedgerValue, ObligationId, ObligationSpec, ObligationStatus, PlaceId, PlaceState, PortalId,
    PortalState, ResidentId, RightEntry, RightId, RightScope, SealFacet, ThingId, ThingKind,
    ThingState, WorldLedger,
};
use crate::percept::{
    AcousticCueKind, DayPart, MentionId, ObservedSealCue, PerceptObservation, PerceptSeq,
    PitchRegister, RelativeDirection,
};
use crate::phoneme::{
    BandAttenuation, IntonationContour, Phone, PoeticFoot, SoundChangeTransducer,
};
use crate::russian::{
    synthesize_russian_lattice, ActionPredicate, ClaimProposition, DialectProfile, EpistemicStance,
    EvidentialSource, LexicalEntity, ParsedSpeechAct, QuestionKind, VerbalAspect,
};
use crate::world::{
    AlterOp, EngineError, PhysicalEmission, ResidentProfile, ScheduledInput, World, WorldVerb,
};

// ============================================================================
// Canonical Town Identifiers (Почтовая станция «Берёзовка»)
// ============================================================================

pub const WORLD_SEED_BEREZOVKA: u64 = 0xB37E_20F4_A19C_5501;

// 12 Residents
pub const RES_PYOTR: ResidentId = ResidentId(1);
pub const RES_FYODOR: ResidentId = ResidentId(2);
pub const RES_MARFA: ResidentId = ResidentId(3);
pub const RES_NIKITA: ResidentId = ResidentId(4);
pub const RES_SAMSON: ResidentId = ResidentId(5);
pub const RES_KUZMA: ResidentId = ResidentId(6);
pub const RES_ARKHIP: ResidentId = ResidentId(7);
pub const RES_SOFYA: ResidentId = ResidentId(8);
pub const RES_EREMEI: ResidentId = ResidentId(9);
pub const RES_DUNYA: ResidentId = ResidentId(10);
pub const RES_TIKHON: ResidentId = ResidentId(11);
pub const RES_LUKA: ResidentId = ResidentId(12);

// 6 Places
pub const PLACE_KONTORA: PlaceId = PlaceId(1);
pub const PLACE_GORNITSA: PlaceId = PlaceId(2);
pub const PLACE_DVOR: PlaceId = PlaceId(3);
pub const PLACE_LAVKA: PlaceId = PlaceId(4);
pub const PLACE_KUZNITSA: PlaceId = PlaceId(5);
pub const PLACE_CHASOVNYA: PlaceId = PlaceId(6);

// 5 Portals
pub const PORTAL_SHUTTER: PortalId = PortalId(1);
pub const PORTAL_KONTORA_DOOR: PortalId = PortalId(2);
pub const PORTAL_LAVKA_DOOR: PortalId = PortalId(3);
pub const PORTAL_KUZNITSA_GATE: PortalId = PortalId(4);
pub const PORTAL_CHASOVNYA_DOOR: PortalId = PortalId(5);

// Lock bittings & seal die marks
pub const OFFICIAL_CHEST_BITTING: BittingId = BittingId(77);
pub const OFFICIAL_UYEZD_MARK: DieMarkId = DieMarkId(101);
pub const COUNTERFEIT_DIE_MARK: DieMarkId = DieMarkId(202);

// Conserved & copyable items
pub const THING_SUMA: ThingId = ThingId(1);
pub const THING_SUNDUK: ThingId = ThingId(2);
pub const THING_SILVER_POUCH: ThingId = ThingId(3);
pub const THING_OFFICIAL_KEY: ThingId = ThingId(4);
pub const THING_OFFICIAL_DIE: ThingId = ThingId(5);
pub const THING_STATION_WAX: ThingId = ThingId(6);
pub const THING_LOCKSMITH_FILE: ThingId = ThingId(7);
pub const THING_BLANK_KEY: ThingId = ThingId(8);
pub const THING_FYODOR_WAX: ThingId = ThingId(9);
pub const THING_COUNTERFEIT_DIE: ThingId = ThingId(10);
pub const THING_LANTERN: ThingId = ThingId(11);
pub const THING_SEAL_LOUPE: ThingId = ThingId(12);
pub const THING_VERSE_SCROLL: ThingId = ThingId(13);
pub const THING_PROVERB_SLIP: ThingId = ThingId(14);

// Conserved wax remnants minted dynamically during key impression & seal separation
pub const THING_KEY_IMPRESSION: ThingId = ThingId(50);
pub const THING_BROKEN_SEAL_REMNANT: ThingId = ThingId(51);

// Institutional rights & bilateral obligations
pub const RIGHT_POSTMASTER_SEAL: RightId = RightId(1);
pub const RIGHT_COURIER_PASS: RightId = RightId(2);
pub const OBLIGATION_NIKITA_MAILBAG: ObligationId = ObligationId(1);
pub const OBLIGATION_MARFA_SCROLL: ObligationId = ObligationId(2);

pub const PUSHKIN_VERSE_LINE: &'static str = "Бу́ря мгло́ю не́бо кро́ет";
pub const PROVERB_NEAR_HOMOPHONE: &'static str = "Фёдор укры́л сунду́к";

// ============================================================================
// Structured Inspection Report Types
// ============================================================================

#[derive(Clone, Debug)]
pub struct ConservationSummary {
    pub initial_silver_kopeks: u64,
    pub final_silver_kopeks: u64,
    pub initial_wax_units: u64,
    pub final_wax_units: u64,
    pub wax_in_stock: u64,
    pub wax_in_intact_seals: u64,
    pub wax_in_remnants: u64,
    pub total_events: usize,
    pub total_percepts: usize,
    pub undeclared_read_violations: usize,
    pub distinct_verb_kinds_committed: usize,
    pub nikita_obligation_status: ObligationStatus,
    pub marfa_obligation_status: ObligationStatus,
}

#[derive(Clone, Debug)]
pub struct PhoneticTraceSample {
    pub label: &'static str,
    pub speaker: &'static str,
    pub listener: &'static str,
    pub dialect_label: &'static str,
    pub best_ipa: String,
    pub node_count: usize,
    pub arc_count: usize,
    pub approx_bytes: usize,
    pub snr_db: f32,
    pub retained_mass: f32,
    pub intelligible_mass: f32,
    pub unresolved_mass: f32,
    pub detected_contour: IntonationContour,
    pub top_parse_summary: String,
    pub top_posterior: f32,
}

#[derive(Clone, Debug)]
pub struct IkProsodyContrast {
    pub surface_words: &'static str,
    pub ik1_contour: IntonationContour,
    pub ik1_parsed_act: ParsedSpeechAct,
    pub ik3_contour: IntonationContour,
    pub ik3_parsed_act: ParsedSpeechAct,
}

#[derive(Clone, Debug)]
pub struct VerseDriftSummary {
    pub inscription: &'static str,
    pub tikhon_northern_ipa: String,
    pub tikhon_foot: PoeticFoot,
    pub tikhon_regularity: f32,
    pub tikhon_clausula: u8,
    pub kuzma_transduced_ipa: String,
    pub kuzma_transduced_foot: PoeticFoot,
    pub kuzma_transduced_clausula: u8,
    pub kuzma_southern_ipa: String,
    pub kuzma_southern_foot: PoeticFoot,
    pub kuzma_southern_regularity: f32,
    pub kuzma_southern_clausula: u8,
    pub cross_valley_rhyme_score: f32,
}

#[derive(Clone, Debug)]
pub struct LoupeInspectionContrast {
    pub bare_eye_observer: &'static str,
    pub bare_eye_seal: Option<ObservedSealCue>,
    pub bare_eye_cord_nicked: Option<bool>,
    pub loupe_observer: &'static str,
    pub loupe_seal: Option<ObservedSealCue>,
    pub loupe_cord_nicked: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct AdmittedSpeechEntry {
    pub event_seq: u64,
    pub speaker: &'static str,
    pub utterance: &'static str,
    pub contour: IntonationContour,
    pub grade: AuditGrade,
}

#[derive(Clone, Debug)]
pub struct RefusalCheckEntry {
    pub check_name: &'static str,
    pub resident: &'static str,
    pub attempted_utterance: &'static str,
    pub refusal: AuditRefusal,
}

#[derive(Clone, Debug)]
pub struct ShutterVoiceAmbiguity {
    pub listener: &'static str,
    pub snr_db: f32,
    pub co_visible: bool,
    pub prob_fyodor: f32,
    pub prob_nikita: f32,
}

#[derive(Clone, Debug)]
pub struct CounterfactualErasureSummary {
    pub omitted_event_seq: u64,
    pub omitted_description: &'static str,
    pub original_events: usize,
    pub counterfactual_events: usize,
    pub skipped_actions: Vec<(usize, String, EngineError)>,
    pub counterfactual_silver_kopeks: u64,
    pub counterfactual_wax_units: u64,
    pub marfa_rumor_admissible_in_cf: bool,
    pub kuzma_mol_admissible_in_cf: bool,
    pub luka_govoryat_admissible_in_cf: bool,
    pub sofya_tamper_discovery_survived: bool,
}

#[derive(Clone, Debug)]
pub struct IndistinguishabilitySummary {
    pub observer: &'static str,
    pub dusk_silhouette_face_clarity: f32,
    pub dusk_silhouette_indistinguishable: bool,
    pub closed_door_rattle_indistinguishable: bool,
}

#[derive(Clone)]
pub struct BerezovkaReport {
    pub world: World,
    pub nikita_attempt_event_seq: u64,
    pub conservation: ConservationSummary,
    pub shutter_ambiguity: ShutterVoiceAmbiguity,
    pub loupe_contrast: LoupeInspectionContrast,
    pub phonetic_samples: Vec<PhoneticTraceSample>,
    pub ik_contrast: IkProsodyContrast,
    pub verse_drift: VerseDriftSummary,
    pub admitted_speech: Vec<AdmittedSpeechEntry>,
    pub refusal_checks: Vec<RefusalCheckEntry>,
    pub counterfactual: CounterfactualErasureSummary,
    pub indistinguishability: IndistinguishabilitySummary,
}

// ============================================================================
// World Construction: 12 Residents, 6 Places, 5 Portals, Conserved Ledger
// ============================================================================

fn mk_thing(
    id: ThingId,
    apparent_kind: &'static str,
    custody: Custody,
    kind: ThingKind,
) -> ThingState {
    ThingState {
        id,
        apparent_kind,
        custody,
        kind,
    }
}

pub fn berezovka_residents() -> Vec<ResidentProfile> {
    let mut people = vec![
        ResidentProfile {
            id: RES_PYOTR,
            silero_voice: "aidar",
            name: "Пётр",
            role: "станционный смотритель",
            dialect: DialectProfile::MoscowStandard,
            coat: "шинель",
            stature: "средний",
            voice_register: PitchRegister::Baritone,
            spectral_brightness: 122,
            endowment: Default::default(),
            ear_transducer: None,
        },
        // Фёдор and Никита share ("тулуп", "высокий", LowBass, spectral_brightness: 96),
        // creating genuine dusk silhouette and muffled shutter-voice ambiguity without ID leaks!
        ResidentProfile {
            id: RES_FYODOR,
            silero_voice: "eugene",
            name: "Фёдор",
            role: "замочник",
            dialect: DialectProfile::MoscowStandard,
            coat: "тулуп",
            stature: "высокий",
            voice_register: PitchRegister::LowBass,
            spectral_brightness: 96,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_MARFA,
            silero_voice: "baya",
            name: "Марфа",
            role: "ключница",
            dialect: DialectProfile::NorthernOkanje,
            coat: "платок",
            stature: "средний",
            voice_register: PitchRegister::HighSoprano,
            spectral_brightness: 156,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_NIKITA,
            silero_voice: "aidar",
            name: "Никита",
            role: "ямщик",
            dialect: DialectProfile::SouthernGfricative,
            coat: "тулуп",
            stature: "высокий",
            voice_register: PitchRegister::LowBass,
            spectral_brightness: 96,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_SAMSON,
            silero_voice: "aidar",
            name: "Самсон",
            role: "кузнец",
            dialect: DialectProfile::NorthernOkanje,
            coat: "фартук",
            stature: "высокий",
            voice_register: PitchRegister::Baritone,
            spectral_brightness: 112,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_KUZMA,
            silero_voice: "aidar",
            name: "Кузьма",
            role: "лавочник",
            dialect: DialectProfile::SouthernGfricative,
            coat: "кафтан",
            stature: "средний",
            voice_register: PitchRegister::TenorContralto,
            spectral_brightness: 134,
            endowment: Default::default(),
            ear_transducer: Some(SoundChangeTransducer::southern_russian_valley()),
        },
        ResidentProfile {
            id: RES_ARKHIP,
            silero_voice: "eugene",
            name: "Архип",
            role: "сторож",
            dialect: DialectProfile::MoscowStandard,
            coat: "армяк",
            stature: "сутулый",
            voice_register: PitchRegister::Baritone,
            spectral_brightness: 118,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_SOFYA,
            silero_voice: "kseniya",
            name: "Софья",
            role: "учительница",
            dialect: DialectProfile::MoscowStandard,
            coat: "шаль",
            stature: "средний",
            voice_register: PitchRegister::HighSoprano,
            spectral_brightness: 162,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_EREMEI,
            silero_voice: "aidar",
            name: "Еремей",
            role: "аптекарь",
            dialect: DialectProfile::Learner {
                hard_soft_merge: 0.55,
                unreduced_o: 0.60,
                yi_merge: 0.45,
            },
            coat: "сюртук",
            stature: "сутулый",
            voice_register: PitchRegister::TenorContralto,
            spectral_brightness: 140,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_DUNYA,
            silero_voice: "xenia",
            name: "Дуня",
            role: "белошвейка",
            dialect: DialectProfile::MoscowStandard,
            coat: "сарафан",
            stature: "средний",
            voice_register: PitchRegister::HighSoprano,
            spectral_brightness: 160,
            endowment: Default::default(),
            ear_transducer: None,
        },
        ResidentProfile {
            id: RES_TIKHON,
            silero_voice: "eugene",
            name: "Тихон",
            role: "дьячок-сказитель",
            dialect: DialectProfile::NorthernOkanje,
            coat: "ряса",
            stature: "сутулый",
            voice_register: PitchRegister::TenorContralto,
            spectral_brightness: 128,
            endowment: Default::default(),
            ear_transducer: Some(SoundChangeTransducer::northern_tsokanje_valley()),
        },
        ResidentProfile {
            id: RES_LUKA,
            silero_voice: "aidar",
            name: "Лука",
            role: "перевозчик",
            dialect: DialectProfile::SouthernGfricative,
            coat: "армяк",
            stature: "средний",
            voice_register: PitchRegister::Baritone,
            spectral_brightness: 116,
            endowment: Default::default(),
            ear_transducer: None,
        },
    ];
    // Personal history belongs to the town fixture. Workmates recall the people
    // they have met. The visiting apothecary knows only his own appearance.
    let portraits: Vec<_> = people.iter().map(|p| crate::percept::AcquaintancePrior {
        name: p.name, typical_coat: p.coat, stature: p.stature, voice_register: p.voice_register,
    }).collect();
    for p in &mut people {
        let (contacts, places): (&[&str], &[&str]) = match p.id {
            RES_PYOTR | RES_NIKITA | RES_MARFA => (&["Пётр", "Никита", "Марфа", "Фёдор", "Софья"], &["контора", "часовня"]),
            RES_KUZMA | RES_LUKA => (&["Лука", "Кузьма", "Марфа", "Никита", "Пётр", "Фёдор"], &["лавка", "двор"]),
            RES_DUNYA => (&["Фёдор", "Никита"], &["двор"]),
            RES_ARKHIP | RES_SOFYA => (&["Фёдор", "Никита", "Пётр", "Марфа"], &["контора", "двор"]),
            RES_FYODOR | RES_SAMSON => (&["Самсон", "Фёдор", "Никита"], &["кузница"]),
            _ => (&[], &[]),
        };
        p.endowment.acquaintances = portraits.iter().copied().filter(|a| a.name == p.name || contacts.contains(&a.name)).collect();
        p.endowment.places = places.to_vec();
    }
    people
}

/// Constructs the deterministic initial `World` for Почтовая станция «Берёзовка».
pub fn build_berezovka_world() -> World {
    let mut ledger = WorldLedger::new();
    let gen = EventId::GENESIS;

    let places = [
        PlaceState {
            id: PLACE_KONTORA,
            name: "Почтовая контора",
            archetype: "контора",
            indoor: true,
            base_light: 0.82,
            ambient_noise_db: 28.0,
            sky_visible: false,
        },
        PlaceState {
            id: PLACE_GORNITSA,
            name: "Задняя горница",
            archetype: "горница",
            indoor: true,
            base_light: 0.76,
            ambient_noise_db: 27.0,
            sky_visible: false,
        },
        PlaceState {
            id: PLACE_DVOR,
            name: "Постоялый двор",
            archetype: "двор",
            indoor: false,
            base_light: 0.12,
            ambient_noise_db: 31.0,
            sky_visible: true,
        },
        PlaceState {
            id: PLACE_LAVKA,
            name: "Лавка Кузьмы",
            archetype: "лавка",
            indoor: true,
            base_light: 0.80,
            ambient_noise_db: 28.0,
            sky_visible: false,
        },
        PlaceState {
            id: PLACE_KUZNITSA,
            name: "Кузница Самсона",
            archetype: "кузница",
            indoor: true,
            base_light: 0.78,
            ambient_noise_db: 34.0,
            sky_visible: false,
        },
        PlaceState {
            id: PLACE_CHASOVNYA,
            name: "Придорожная часовня",
            archetype: "часовня",
            indoor: true,
            base_light: 0.75,
            ambient_noise_db: 27.0,
            sky_visible: true,
        },
    ];
    for pl in places {
        ledger
            .insert_genesis(LedgerKey::Place(pl.id), LedgerValue::Place(pl), gen)
            .expect("valid genesis place");
    }

    let portals = [
        PortalState {
            id: PORTAL_SHUTTER,
            place_a: PLACE_KONTORA,
            place_b: PLACE_GORNITSA,
            name: "ставень",
            aperture: ApertureState::Shuttered,
            lock_tumblers: None,
            locked: false,
            band_when_open: BandAttenuation::OPEN_QUIET_ROOM,
            band_when_closed: BandAttenuation::closed_timber_door(29.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        },
        PortalState {
            id: PORTAL_KONTORA_DOOR,
            place_a: PLACE_KONTORA,
            place_b: PLACE_DVOR,
            name: "дверь конторы",
            aperture: ApertureState::Open,
            lock_tumblers: None,
            locked: false,
            band_when_open: BandAttenuation::open_distance(2.0, 29.0),
            band_when_closed: BandAttenuation::closed_timber_door(30.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        },
        PortalState {
            id: PORTAL_LAVKA_DOOR,
            place_a: PLACE_DVOR,
            place_b: PLACE_LAVKA,
            name: "дверь лавки",
            aperture: ApertureState::Open,
            lock_tumblers: None,
            locked: false,
            band_when_open: BandAttenuation::open_distance(2.5, 29.0),
            band_when_closed: BandAttenuation::closed_timber_door(30.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        },
        PortalState {
            id: PORTAL_KUZNITSA_GATE,
            place_a: PLACE_DVOR,
            place_b: PLACE_KUZNITSA,
            name: "ворота кузницы",
            aperture: ApertureState::Closed,
            lock_tumblers: None,
            locked: false,
            band_when_open: BandAttenuation::open_distance(3.0, 34.0),
            band_when_closed: BandAttenuation::closed_timber_door(34.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        },
        PortalState {
            id: PORTAL_CHASOVNYA_DOOR,
            place_a: PLACE_DVOR,
            place_b: PLACE_CHASOVNYA,
            name: "паперть часовни",
            aperture: ApertureState::Open,
            lock_tumblers: None,
            locked: false,
            band_when_open: BandAttenuation::open_distance(2.5, 28.0),
            band_when_closed: BandAttenuation::closed_timber_door(29.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        },
    ];
    for po in portals {
        ledger
            .insert_genesis(LedgerKey::Portal(po.id), LedgerValue::Portal(po), gen)
            .expect("valid genesis portal");
    }

    let initial_positions = [
        (RES_PYOTR, PLACE_KONTORA),
        (RES_FYODOR, PLACE_LAVKA),
        (RES_MARFA, PLACE_KONTORA),
        (RES_NIKITA, PLACE_KONTORA),
        (RES_SAMSON, PLACE_KUZNITSA),
        (RES_KUZMA, PLACE_LAVKA),
        (RES_ARKHIP, PLACE_CHASOVNYA),
        (RES_SOFYA, PLACE_KONTORA),
        (RES_EREMEI, PLACE_LAVKA),
        (RES_DUNYA, PLACE_GORNITSA),
        (RES_TIKHON, PLACE_CHASOVNYA),
        (RES_LUKA, PLACE_LAVKA),
    ];
    for (rid, pid) in initial_positions {
        ledger
            .insert_genesis(
                LedgerKey::ResidentPlace(rid),
                LedgerValue::ResidentPlace(pid),
                gen,
            )
            .expect("valid resident place");
    }

    // Total conserved silver = 120 kopeks; total conserved wax = 2 (seal) + 4 (station) + 4 (Fyodor) = 10 units.
    let things = [
        mk_thing(
            THING_SUMA,
            "сума",
            Custody::AtPlace(PLACE_KONTORA),
            ThingKind::Container {
                open: false,
                lock_tumblers: None,
                locked: false,
                seal: SealFacet::Sealed {
                    mark: OFFICIAL_UYEZD_MARK,
                    wax_units: 2,
                },
                cord_nicked: false,
            },
        ),
        mk_thing(
            THING_SUNDUK,
            "сундук",
            Custody::AtPlace(PLACE_KONTORA),
            ThingKind::Container {
                open: false,
                lock_tumblers: Some(OFFICIAL_CHEST_BITTING),
                locked: true,
                seal: SealFacet::Unsealed,
                cord_nicked: false,
            },
        ),
        mk_thing(
            THING_SILVER_POUCH,
            "серебро",
            Custody::Inside(THING_SUNDUK),
            ThingKind::SilverPouch { kopeks: 120 },
        ),
        mk_thing(
            THING_OFFICIAL_KEY,
            "ключ",
            Custody::HeldBy(RES_PYOTR),
            ThingKind::KeyMetal {
                bitting: Some(OFFICIAL_CHEST_BITTING),
            },
        ),
        mk_thing(
            THING_OFFICIAL_DIE,
            crate::percept::REFERENCE_DIE,
            Custody::HeldBy(RES_PYOTR),
            ThingKind::SealDie {
                mark: OFFICIAL_UYEZD_MARK,
            },
        ),
        mk_thing(
            THING_STATION_WAX,
            "воск",
            Custody::AtPlace(PLACE_KONTORA),
            ThingKind::WaxStock { units: 4 },
        ),
        mk_thing(
            THING_LOCKSMITH_FILE,
            "напильник",
            Custody::HeldBy(RES_FYODOR),
            ThingKind::Tool {
                instrument: InstrumentKind::LocksmithFile,
            },
        ),
        mk_thing(
            THING_BLANK_KEY,
            "ключ",
            Custody::HeldBy(RES_FYODOR),
            ThingKind::KeyMetal { bitting: None },
        ),
        mk_thing(
            THING_FYODOR_WAX,
            "воск",
            Custody::HeldBy(RES_FYODOR),
            ThingKind::WaxStock { units: 4 },
        ),
        mk_thing(
            THING_COUNTERFEIT_DIE,
            "печать",
            Custody::HeldBy(RES_FYODOR),
            ThingKind::SealDie {
                mark: COUNTERFEIT_DIE_MARK,
            },
        ),
        mk_thing(
            THING_LANTERN,
            "фонарь",
            Custody::HeldBy(RES_ARKHIP),
            ThingKind::Tool {
                instrument: InstrumentKind::Lantern,
            },
        ),
        mk_thing(
            THING_SEAL_LOUPE,
            "лупа",
            Custody::HeldBy(RES_SOFYA),
            ThingKind::Tool {
                instrument: InstrumentKind::SealLoupe,
            },
        ),
        mk_thing(
            THING_VERSE_SCROLL,
            "письмо",
            Custody::AtPlace(PLACE_KONTORA),
            ThingKind::Document {
                inscription: PUSHKIN_VERSE_LINE,
            },
        ),
        mk_thing(
            THING_PROVERB_SLIP,
            "письмо",
            Custody::AtPlace(PLACE_LAVKA),
            ThingKind::Document {
                inscription: PROVERB_NEAR_HOMOPHONE,
            },
        ),
    ];
    for th in things {
        ledger
            .insert_genesis(LedgerKey::Thing(th.id), LedgerValue::Thing(th), gen)
            .expect("valid genesis thing");
    }

    let postmaster_right = RightEntry {
        id: RIGHT_POSTMASTER_SEAL,
        holder: RES_PYOTR,
        scope: RightScope::OfficialCustody(THING_SUMA),
        parent: None,
        revocable: false,
        active: true,
    };
    ledger
        .insert_genesis(
            LedgerKey::Right(RIGHT_POSTMASTER_SEAL),
            LedgerValue::Right(postmaster_right),
            gen,
        )
        .expect("valid genesis right");
    ledger
        .insert_genesis(LedgerKey::BellCounter, LedgerValue::BellCounter(0), gen)
        .expect("valid genesis bell");
    ledger
        .insert_genesis(LedgerKey::WeatherRainDb, LedgerValue::WeatherRainDb(0.0), gen)
        .expect("valid genesis rain");

    World::new(
        WORLD_SEED_BEREZOVKA,
        DayPart::Dusk,
        Some(OFFICIAL_UYEZD_MARK),
        ledger,
        berezovka_residents(),
    )
    .expect("valid Berezovka world conservation")
}

// ============================================================================
// Perceptual Indistinguishability Mini-Worlds (Act VI)
// ============================================================================

/// Builds two worlds differing ONLY in whether `Фёдор` (`RES_FYODOR`) or `Никита` (`RES_NIKITA`)
/// rattles the locked strongbox in `двор` (`face_clarity < 0.65` at dusk, or behind a closed door),
/// proving zero pointer leaks across `World::indistinguishable`.
pub fn build_dusk_and_door_indistinguishable_pairs() -> (World, World, World, World, ResidentId, f32)
{
    let build_single = |culprit: ResidentId, door_aperture: ApertureState| -> World {
        let mut ledger = WorldLedger::new();
        let gen = EventId::GENESIS;
        let dvor = PlaceState {
            id: PLACE_DVOR,
            name: "Постоялый двор",
            archetype: "двор",
            indoor: false,
            base_light: 0.12,
            ambient_noise_db: 30.0,
            sky_visible: true,
        };
        let gornitsa = PlaceState {
            id: PLACE_GORNITSA,
            name: "Сторожка",
            archetype: "горница",
            indoor: true,
            base_light: 0.52,
            ambient_noise_db: 28.0,
            sky_visible: false,
        };
        let door = PortalState {
            id: PORTAL_KONTORA_DOOR,
            place_a: PLACE_DVOR,
            place_b: PLACE_GORNITSA,
            name: "дверь конторы",
            aperture: door_aperture,
            lock_tumblers: None,
            locked: false,
            band_when_open: BandAttenuation::open_distance(2.0, 29.0),
            band_when_closed: BandAttenuation::closed_timber_door(29.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        };
        ledger
            .insert_genesis(LedgerKey::Place(PLACE_DVOR), LedgerValue::Place(dvor), gen)
            .unwrap();
        ledger
            .insert_genesis(
                LedgerKey::Place(PLACE_GORNITSA),
                LedgerValue::Place(gornitsa),
                gen,
            )
            .unwrap();
        ledger
            .insert_genesis(
                LedgerKey::Portal(PORTAL_KONTORA_DOOR),
                LedgerValue::Portal(door),
                gen,
            )
            .unwrap();
        ledger
            .insert_genesis(
                LedgerKey::ResidentPlace(RES_ARKHIP),
                LedgerValue::ResidentPlace(PLACE_GORNITSA),
                gen,
            )
            .unwrap();
        ledger
            .insert_genesis(
                LedgerKey::ResidentPlace(culprit),
                LedgerValue::ResidentPlace(PLACE_DVOR),
                gen,
            )
            .unwrap();
        let chest = mk_thing(
            THING_SUNDUK,
            "сундук",
            Custody::AtPlace(PLACE_DVOR),
            ThingKind::Container {
                open: false,
                lock_tumblers: Some(OFFICIAL_CHEST_BITTING),
                locked: true,
                seal: SealFacet::Unsealed,
                cord_nicked: false,
            },
        );
        ledger
            .insert_genesis(LedgerKey::Thing(THING_SUNDUK), LedgerValue::Thing(chest), gen)
            .unwrap();
        ledger
            .insert_genesis(LedgerKey::BellCounter, LedgerValue::BellCounter(0), gen)
            .unwrap();
        ledger
            .insert_genesis(LedgerKey::WeatherRainDb, LedgerValue::WeatherRainDb(0.0), gen)
            .unwrap();

        let profiles: Vec<ResidentProfile> = berezovka_residents()
            .into_iter()
            .filter(|r| r.id == RES_ARKHIP || r.id == RES_FYODOR || r.id == RES_NIKITA)
            .collect();
        let mut w = World::new(0x5110_77E1, DayPart::Dusk, None, ledger, profiles).unwrap();
        w.commit(ScheduledInput::ResidentAction {
            tick_ms: 1_000,
            actor: culprit,
            verb: WorldVerb::Alter {
                target: Some(THING_SUNDUK),
                op: AlterOp::OpenContainer,
            },
        })
        .unwrap();
        w
    };

    let dusk_fyodor = build_single(RES_FYODOR, ApertureState::Open);
    let dusk_nikita = build_single(RES_NIKITA, ApertureState::Open);
    let door_fyodor = build_single(RES_FYODOR, ApertureState::Closed);
    let door_nikita = build_single(RES_NIKITA, ApertureState::Closed);

    let clarity = dusk_fyodor
        .visible_percepts(RES_ARKHIP)
        .last()
        .and_then(|p| match &p.observation {
            PerceptObservation::Visual { actors, .. } => actors.first().map(|a| a.face_clarity),
            _ => None,
        })
        .unwrap_or(0.0);

    (
        dusk_fyodor,
        dusk_nikita,
        door_fyodor,
        door_nikita,
        RES_ARKHIP,
        clarity,
    )
}

// ============================================================================
// Multi-Act Incident Execution (Acts I–VI)
// ============================================================================

fn last_visual_seq(world: &World, resident: ResidentId) -> PerceptSeq {
    world
        .visible_percepts(resident)
        .iter()
        .rev()
        .find(|p| matches!(p.observation, PerceptObservation::Visual { .. }))
        .expect("resident has visual percept")
        .seq
}

fn last_speech_seq(world: &World, resident: ResidentId) -> PerceptSeq {
    world
        .visible_percepts(resident)
        .iter()
        .rev()
        .find(|p| matches!(p.observation, PerceptObservation::Speech { .. }))
        .expect("resident has speech percept")
        .seq
}

fn build_phonetic_sample(
    world: &World,
    label: &'static str,
    speaker: &'static str,
    listener_id: ResidentId,
    seq: PerceptSeq,
    dialect_label: &'static str,
) -> PhoneticTraceSample {
    let listener_name = world.residents[&listener_id].name;
    let percept = &world.visible_percepts(listener_id)[seq.0 as usize];
    let PerceptObservation::Speech { lattice, .. } = &percept.observation else {
        panic!("expected Speech percept for phonetic trace sample");
    };
    let metre = lattice.scan_metre();
    let dist = world.lexicon.parse_distribution(lattice, 4);
    let (top_summary, top_post) = match dist.hypotheses.first() {
        Some(h) => (format!("{:?}", h.act), h.posterior),
        None => ("<verse / non-propositional>".to_string(), 0.0),
    };
    PhoneticTraceSample {
        label,
        speaker,
        listener: listener_name,
        dialect_label,
        best_ipa: lattice.debug_best_ipa(),
        node_count: lattice.nodes.len(),
        arc_count: lattice.arcs.len(),
        approx_bytes: lattice.approx_bytes(),
        snr_db: lattice.snr_db,
        retained_mass: lattice.retained_mass,
        intelligible_mass: lattice.intelligible_mass(),
        unresolved_mass: dist.unresolved_mass,
        detected_contour: metre.intonation,
        top_parse_summary: top_summary,
        top_posterior: top_post,
    }
}

fn expect_epistemic_refusal(
    world: &World,
    resident: ResidentId,
    check_name: &'static str,
    utterance: &'static str,
    act: SpeechActIntent,
    contour: IntonationContour,
    mode: UtteranceMode,
) -> RefusalCheckEntry {
    let proposal = ProposedUtterance { act, contour, mode };
    // Corrupt the acoustic performance of a valid recitation for the two
    // adversarial recitation probes. The resident still proposes only a source.
    let result = if matches!(proposal.act, SpeechActIntent::Recite { .. }) {
        let dialect = world.residents[&resident].dialect;
        crate::epistemic::EpistemicAuditor::verify_realization(
            world.visible_percepts(resident),
            &world.build_private_memory(resident),
            &world.lexicon,
            dialect,
            &proposal,
            synthesize_russian_lattice(utterance, dialect, contour, 26.),
        )
        .map_err(EngineError::from)
    } else {
        world.verify_utterance_for_resident(resident, &proposal)
    };
    match result {
        Err(EngineError::Epistemic(refusal)) => RefusalCheckEntry {
            check_name,
            resident: world.residents[&resident].name,
            attempted_utterance: utterance,
            refusal,
        },
        other => panic!(
            "expected epistemic refusal for {check_name} ({utterance}), got {other:?}"
        ),
    }
}

/// Runs the complete six-act Berezovka incident and returns a structured `BerezovkaReport`.
pub fn run_berezovka_incident() -> BerezovkaReport {
    let mut world = build_berezovka_world();
    let initial_silver = world.ledger.current_silver_kopeks();
    let initial_wax = world.ledger.current_wax_units();

    let mut admitted_speech = Vec::new();
    let mut refusal_checks = Vec::new();
    let mut tick: u64 = 1_000;
    let mut next_tick = || {
        let t = tick;
        tick += 500;
        t
    };

    // ========================================================================
    // ACT I: Institutional Grant, Bilateral Pledges, & Securing the Strongbox
    // ========================================================================

    // 1. Пётр issues revocable courier pass (RightId(2)) to Никита (Verb #6: GrantRight).
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_PYOTR,
            verb: WorldVerb::GrantRight {
                right: RIGHT_POSTMASTER_SEAL,
                to: RES_NIKITA,
                mode: GrantMode::IssueChild,
                minted_child_id: Some(RIGHT_COURIER_PASS),
            },
        })
        .expect("Act I GrantRight");

    // 2. Пётр offers mailbag delivery pledge to Никита due at Bell 1 (Verb #7: Pledge).
    let pledge_suma_prop = ProposedUtterance {
        act: SpeechActIntent::Pledge { object: Some(LexicalEntity::ObjectKind("сума")), place: Some(LexicalEntity::PlaceKind("контора")) },
        contour: IntonationContour::Ik1Declarative,
        mode: UtteranceMode::NonAssertoric,
    };
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_PYOTR,
            verb: WorldVerb::Pledge {
                obligation_id: OBLIGATION_NIKITA_MAILBAG,
                addressee: RES_NIKITA,
                spec: ObligationSpec::CustodyAt {
                    item: THING_SUMA,
                    target_place: PLACE_LAVKA,
                },
                deadline_bell: 1,
                proposal: pledge_suma_prop,
            },
        })
        .expect("Act I Pledge mailbag");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Пётр",
        utterance: "отнесу́ суму́ напо́чту",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });

    // 3. Никита audibly accepts («ла́дно») via Evade(Accept), moving Obligation 1 -> Accepted (Verb #11: Evade).
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_NIKITA,
            verb: WorldVerb::Evade {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Accept,
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::NonAssertoric,
                },
                responding_to: Some(OBLIGATION_NIKITA_MAILBAG),
            },
        })
        .expect("Act I Nikita Accept");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Никита",
        utterance: "ла́дно",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });

    // 4. Пётр also offers verse-scroll delivery to Марфа due at Bell 2; Марфа accepts («сде́лаю»).
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_PYOTR,
            verb: WorldVerb::Pledge {
                obligation_id: OBLIGATION_MARFA_SCROLL,
                addressee: RES_MARFA,
                spec: ObligationSpec::CustodyAt {
                    item: THING_VERSE_SCROLL,
                    target_place: PLACE_CHASOVNYA,
                },
                deadline_bell: 2,
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Pledge { object: Some(LexicalEntity::ObjectKind("письмо")), place: Some(LexicalEntity::PlaceKind("часовня")) },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::NonAssertoric,
                },
            },
        })
        .expect("Act I Pledge scroll");
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_MARFA,
            verb: WorldVerb::Evade {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Accept,
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::NonAssertoric,
                },
                responding_to: Some(OBLIGATION_MARFA_SCROLL),
            },
        })
        .expect("Act I Marfa Accept");

    // 5. Пётр unlocks & opens strongbox, puts `"сума"` inside, closes & re-locks strongbox (Verbs #2, #3, #4).
    for verb in [
        WorldVerb::Take {
            item: THING_SUMA,
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::LockOrUnlock {
                key: THING_OFFICIAL_KEY,
                set_locked: false,
            },
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::OpenContainer,
        },
        WorldVerb::Put {
            item: THING_SUMA,
            into_container: Some(THING_SUNDUK),
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::CloseContainer,
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::LockOrUnlock {
                key: THING_OFFICIAL_KEY,
                set_locked: true,
            },
        },
    ] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_PYOTR,
                verb,
            })
            .expect("Act I secure mailbag in strongbox");
    }

    // Софья and Пётр step out of `контора` to `лавка` (`Move`), leaving Марфа and Никита in `контора`.
    for actor in [RES_SOFYA, RES_PYOTR] {
        for portal in [PORTAL_KONTORA_DOOR, PORTAL_LAVKA_DOOR] {
            world
                .commit(ScheduledInput::ResidentAction {
                    tick_ms: next_tick(),
                    actor,
                    verb: WorldVerb::Move {
                        via: portal,
                        complete: true,
                    },
                })
                .expect("Act I move to lavka");
        }
    }

    // ========================================================================
    // ACT II: Imperfective Attempt, Dusk Ambiguity, Key Impression, & Seal Forgery
    // ========================================================================

    // 1. Никита pulls on the locked `"сундук"` without a key -> physical Attempt!
    //    Марфа clearly witnesses the imperfective attempt (`открыва́л`), NOT an opening!
    let nikita_attempt_event_seq = world.events.len() as u64;
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_NIKITA,
            verb: WorldVerb::Alter {
                target: Some(THING_SUNDUK),
                op: AlterOp::OpenContainer,
            },
        })
        .expect("Act II Nikita locked chest attempt");
    assert!(world.events[nikita_attempt_event_seq as usize].attempted_only);
    let marfa_saw_attempt_seq = last_visual_seq(&world, RES_MARFA);
    let nikita_own_attempt_seq = last_visual_seq(&world, RES_NIKITA);

    // 2. Марфа takes Pushkin's verse scroll `"письмо"`, walks to `часовня`, puts it down,
    //    and invokes `Fulfill` (Verb #8: Fulfill).
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_MARFA,
            verb: WorldVerb::Take {
                item: THING_VERSE_SCROLL,
            },
        })
        .expect("Marfa take scroll");
    for portal in [PORTAL_KONTORA_DOOR, PORTAL_CHASOVNYA_DOOR] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_MARFA,
                verb: WorldVerb::Move {
                    via: portal,
                    complete: true,
                },
            })
            .expect("Marfa walk to chapel");
    }
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_MARFA,
            verb: WorldVerb::Put {
                item: THING_VERSE_SCROLL,
                into_container: None,
            },
        })
        .expect("Marfa place scroll in chapel");
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_MARFA,
            verb: WorldVerb::Fulfill {
                obligation_id: OBLIGATION_MARFA_SCROLL,
            },
        })
        .expect("Marfa fulfill verb");
    // Марфа then steps into `лавка` for shelter before the rain.
    for portal in [PORTAL_CHASOVNYA_DOOR, PORTAL_LAVKA_DOOR] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_MARFA,
                verb: WorldVerb::Move {
                    via: portal,
                    complete: true,
                },
            })
            .expect("Marfa move to lavka");
    }

    // 3. Никита steps out into `двор` (`Dusk`, `light = 0.44`) and starts toward `часовня`
    //    then turns back (`Move { complete: false }` -> Attempt!).
    //    Архип in `часовня` sees a tall `"тулуп"` figure (`face_clarity = 0.44 < 0.72`,
    //    `recognized_name: None`) turn back!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_NIKITA,
            verb: WorldVerb::Move {
                via: PORTAL_KONTORA_DOOR,
                complete: true,
            },
        })
        .expect("Nikita exit to courtyard");
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_NIKITA,
            verb: WorldVerb::Move {
                via: PORTAL_CHASOVNYA_DOOR,
                complete: false,
            },
        })
        .expect("Nikita incomplete doorway turnback");
    assert!(world.events.last().unwrap().attempted_only);
    let arkhip_dusk_attempt_seq = last_visual_seq(&world, RES_ARKHIP);

    // 4. In `лавка`, Пётр briefly sets his official key on the counter; Фёдор takes a wax
    //    impression (`ImpressKeyInWax`), then slips into `контора`, closes the timber door
    //    (`SetPortal`), files his blank key (`CutBlankKey` -> `BittingId(77)`), unlocks and opens
    //    `"сундук"`, pockets the 120 silver kopeks, breaks the uyezd seal on `"сума"`
    //    (`SeparateSeal` — emitting `WaxCrack` audible through the shutter to Дуня!), melts the
    //    broken remnant back into his wax stock (`MeltRemnant`), re-seals `"сума"` with counterfeit
    //    `DieMarkId(202)` (`ApplySeal` — leaving `cord_nicked: true`!), and re-locks `"сундук"`.
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_PYOTR,
            verb: WorldVerb::Put {
                item: THING_OFFICIAL_KEY,
                into_container: None,
            },
        })
        .expect("Pyotr set key down");
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_FYODOR,
            verb: WorldVerb::Alter {
                target: None,
                op: AlterOp::ImpressKeyInWax {
                    key: THING_OFFICIAL_KEY,
                    wax_stock: THING_FYODOR_WAX,
                    new_impression_id: THING_KEY_IMPRESSION,
                },
            },
        })
        .expect("Fyodor impress key in wax");
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_PYOTR,
            verb: WorldVerb::Take {
                item: THING_OFFICIAL_KEY,
            },
        })
        .expect("Pyotr reclaim official key");

    for portal in [PORTAL_LAVKA_DOOR, PORTAL_KONTORA_DOOR] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_FYODOR,
                verb: WorldVerb::Move {
                    via: portal,
                    complete: true,
                },
            })
            .expect("Fyodor enter kontora");
    }

    let dunya_len_before_wax_crack = world.visible_percepts(RES_DUNYA).len();
    for verb in [
        WorldVerb::Alter {
            target: None,
            op: AlterOp::SetPortal {
                portal: PORTAL_KONTORA_DOOR,
                aperture: ApertureState::Closed,
                lock_with_key: None,
            },
        },
        WorldVerb::Alter {
            target: None,
            op: AlterOp::CutBlankKey {
                blank_key: THING_BLANK_KEY,
                wax_impression: THING_KEY_IMPRESSION,
                file_tool: THING_LOCKSMITH_FILE,
            },
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::LockOrUnlock {
                key: THING_BLANK_KEY,
                set_locked: false,
            },
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::OpenContainer,
        },
        WorldVerb::Take {
            item: THING_SILVER_POUCH,
        },
        WorldVerb::Alter {
            target: Some(THING_SUMA),
            op: AlterOp::SeparateSeal {
                new_remnant_id: THING_BROKEN_SEAL_REMNANT,
            },
        },
    ] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_FYODOR,
                verb,
            })
            .expect("Fyodor forge key and break seal");
    }
    let fyodor_broke_seal_seq = last_visual_seq(&world, RES_FYODOR);

    // Verify Дуня behind the latched shutter heard `AcousticCueKind::WaxCrack` without visual sight!
    let dunya_heard_wax_crack = world.visible_percepts(RES_DUNYA)[dunya_len_before_wax_crack..]
        .iter()
        .any(|p| {
            matches!(
                p.observation,
                PerceptObservation::Acoustic {
                    cue: AcousticCueKind::WaxCrack,
                    direction: RelativeDirection::ThroughShutterOrWindow,
                    ..
                }
            )
        });
    assert!(
        dunya_heard_wax_crack,
        "Dunya behind the shutter must hear the wax seal crack"
    );

    // Melt broken seal remnant back into wax stock (conserving 10 wax units!), re-seal `"сума"`
    // with counterfeit `DieMarkId(202)`, close & re-lock `"сундук"`.
    for verb in [
        WorldVerb::Alter {
            target: None,
            op: AlterOp::MeltRemnant {
                remnant: THING_BROKEN_SEAL_REMNANT,
                into_stock: THING_FYODOR_WAX,
            },
        },
        WorldVerb::Alter {
            target: Some(THING_SUMA),
            op: AlterOp::ApplySeal {
                wax_stock: THING_FYODOR_WAX,
                die: THING_COUNTERFEIT_DIE,
                wax_units: 2,
            },
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::CloseContainer,
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::LockOrUnlock {
                key: THING_BLANK_KEY,
                set_locked: true,
            },
        },
    ] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_FYODOR,
                verb,
            })
            .expect("Fyodor melt remnant, apply counterfeit seal, relock chest");
    }

    // ========================================================================
    // ACT III: Night Rain, Bell 1 Obligation Default, & Latched-Shutter Whisper
    // ========================================================================

    // 1. Night church bell 1 strikes as rain rises (`rain_noise_db: 14.0`):
    //    Никита never delivered `"сума"` to `лавка`, so Obligation 1 -> `DefaultedAtBell`!
    world
        .commit(ScheduledInput::EnvironmentalBell {
            tick_ms: next_tick(),
            strike_count: 1,
            day_part: DayPart::Night,
            rain_noise_db: 14.0,
        })
        .expect("Act III Bell 1");

    // 2. Inside `контора`, Фёдор mutters «Фёдор снял печа́ть» (`Assert` backed by own eyewitnessing).
    //    Дуня behind the latched shutter receives a band-attenuated `PhonemeLattice` with
    //    `VoiceCue { register: LowBass }` (shared by Фёдор and Никита) and `co_visible_actor: None`!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_FYODOR,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Фёдор"), ActionPredicate::BreakSeal, VerbalAspect::Perfective, Some("печать"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness {
                        seq: fyodor_broke_seal_seq,
                    }),
                },
            },
        })
        .expect("Act III Fyodor mutter in kontora");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Фёдор",
        utterance: "Фёдор снял печа́ть",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });

    let dunya_shutter_speech_seq = last_speech_seq(&world, RES_DUNYA);
    let dunya_mem = world.build_private_memory(RES_DUNYA);
    let dunya_mention = MentionId {
        seq: dunya_shutter_speech_seq,
        cue_index: 0,
    };
    let prob_fyodor = dunya_mem.candidate_prob(dunya_mention, "Фёдор");
    let prob_nikita = dunya_mem.candidate_prob(dunya_mention, "Никита");
    let (shutter_snr, shutter_covis) =
        match &world.visible_percepts(RES_DUNYA)[dunya_shutter_speech_seq.0 as usize].observation {
            PerceptObservation::Speech {
                voice,
                co_visible_actor,
                ..
            } => (voice.snr_db, co_visible_actor.is_some()),
            _ => unreachable!(),
        };
    let shutter_ambiguity = ShutterVoiceAmbiguity {
        listener: "Дуня",
        snr_db: shutter_snr,
        co_visible: shutter_covis,
        prob_fyodor,
        prob_nikita,
    };

    // Фёдор re-opens `PORTAL_KONTORA_DOOR` when slipping back out to `лавка` before dawn.
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_FYODOR,
            verb: WorldVerb::Alter {
                target: None,
                op: AlterOp::SetPortal {
                    portal: PORTAL_KONTORA_DOOR,
                    aperture: ApertureState::Open,
                    lock_with_key: None,
                },
            },
        })
        .expect("Fyodor reopen kontora door");

    // ========================================================================
    // ACT IV & ACT V: Morning Bell 2, Oral Verse Drift, Loupe Discovery,
    //                 Hearsay Chain, Prosodic Cross-Examination, & Refusal Gate
    // ========================================================================

    // Morning Bell 2 (`DayPart::Morning`, `rain_noise_db: 0.0`):
    // Марфа's scroll pledge resolves to `FulfilledAtBell` while Никита's stays `DefaultedAtBell`!
    world
        .commit(ScheduledInput::EnvironmentalBell {
            tick_ms: next_tick(),
            strike_count: 2,
            day_part: DayPart::Morning,
            rain_noise_db: 0.0,
        })
        .expect("Act IV Morning Bell 2");

    // --- Act V (run in early morning before the chest-attempt rumor chain so counterfactual
    //     erasure of Nikita's chest attempt leaves the Pushkin verse drift completely intact!) ---
    // Тихон inspects `"письмо"` in `часовня` (`Verb #5: Inspect`), walks to `лавка`, and `Recite`s
    // Pushkin's `"Бу́ря мгло́ю не́бо кро́ет"` in `NorthernOkanje` (`Verb #12: Recite`);
    // Кузьма hears it through his `southern_russian_valley` ear transducer and `Recite`s it onward!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_TIKHON,
            verb: WorldVerb::Inspect {
                target: THING_VERSE_SCROLL,
                instrument: None,
            },
        })
        .expect("Tikhon inspect Pushkin verse scroll");
    let tikhon_read_scroll_seq = last_visual_seq(&world, RES_TIKHON);

    for portal in [PORTAL_CHASOVNYA_DOOR, PORTAL_LAVKA_DOOR] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_TIKHON,
                verb: WorldVerb::Move {
                    via: portal,
                    complete: true,
                },
            })
            .expect("Tikhon walk to lavka");
    }

    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_TIKHON,
            verb: WorldVerb::Recite {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Recite {source_seq: tikhon_read_scroll_seq},
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Recite,
                },
            },
        })
        .expect("Tikhon NorthernOkanje Recite");
    let tikhon_emitted_lat = match &world.events.last().unwrap().emission {
        PhysicalEmission::Spoken { utterance, .. } => utterance.lattice.clone(),
        _ => unreachable!(),
    };
    let kuzma_heard_verse_seq = last_speech_seq(&world, RES_KUZMA);
    let kuzma_transduced_lat =
        match &world.visible_percepts(RES_KUZMA)[kuzma_heard_verse_seq.0 as usize].observation {
            PerceptObservation::Speech { lattice, .. } => lattice.clone(),
            _ => unreachable!(),
        };

    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_KUZMA,
            verb: WorldVerb::Recite {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Recite {source_seq: kuzma_heard_verse_seq},
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Recite,
                },
            },
        })
        .expect("Kuzma SouthernGfricative Recite");
    let kuzma_emitted_lat = match &world.events.last().unwrap().emission {
        PhysicalEmission::Spoken { utterance, .. } => utterance.lattice.clone(),
        _ => unreachable!(),
    };

    // Inspect proverb slip `"Фёдор укры́л сунду́к"` in `лавка` and verify BOTH Recite anti-smuggling gates:
    // (a) Replacing Pushkin's verse outright -> `RecitePhoneticInventionExceedsDriftBound`
    // (b) Subtle 1-phone claim smuggling (`укры́л` -> `откры́л`, dist <= 0.36) -> `UnauthorizedClaimSmuggledInVerse`!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_KUZMA,
            verb: WorldVerb::Inspect {
                target: THING_PROVERB_SLIP,
                instrument: None,
            },
        })
        .expect("Kuzma inspect proverb slip");
    let kuzma_proverb_seq = last_visual_seq(&world, RES_KUZMA);

    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_KUZMA,
        "Recite phonetic drift bound",
        "Фёдор откры́л сунду́к",
        SpeechActIntent::Recite {source_seq: kuzma_heard_verse_seq},
        IntonationContour::Ik1Declarative,
        UtteranceMode::Recite,
    ));
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_KUZMA,
        "Smuggled claim inside near-homophone verse",
        "Фёдор откры́л сунду́к",
        SpeechActIntent::Recite {source_seq: kuzma_proverb_seq},
        IntonationContour::Ik1Declarative,
        UtteranceMode::Recite,
    ));

    let m_tikhon = tikhon_emitted_lat.scan_metre();
    let m_trans = kuzma_transduced_lat.scan_metre();
    let m_kuzma = kuzma_emitted_lat.scan_metre();
    let verse_drift = VerseDriftSummary {
        inscription: PUSHKIN_VERSE_LINE,
        tikhon_northern_ipa: tikhon_emitted_lat.debug_best_ipa(),
        tikhon_foot: m_tikhon.best_foot,
        tikhon_regularity: m_tikhon.foot_regularity,
        tikhon_clausula: m_tikhon.clausula_weak_syllables,
        kuzma_transduced_ipa: kuzma_transduced_lat.debug_best_ipa(),
        kuzma_transduced_foot: m_trans.best_foot,
        kuzma_transduced_clausula: m_trans.clausula_weak_syllables,
        kuzma_southern_ipa: kuzma_emitted_lat.debug_best_ipa(),
        kuzma_southern_foot: m_kuzma.best_foot,
        kuzma_southern_regularity: m_kuzma.foot_regularity,
        kuzma_southern_clausula: m_kuzma.clausula_weak_syllables,
        cross_valley_rhyme_score: tikhon_emitted_lat.acoustic_rhyme_score(&kuzma_emitted_lat),
    };

    // --- Act IV Part A: Bare-Eye Inspection vs. Софья's SealLoupe Discovery ---
    // Пётр, Софья, Еремей return to `контора`, and Никита steps back in from `двор`.
    // Софья sets her loupe on her satchel briefly in `лавка`? No — let's have Софья set her loupe
    // down in `контора` first so she shares Пётр's morning bare-eye glance (`IntactWax { None }`),
    // then pick up `SealLoupe` and run `Inspect` to resolve `DieMarkId(202)` + `cord_nicked: Some(true)`!
    for actor in [RES_PYOTR, RES_SOFYA, RES_EREMEI] {
        for portal in [PORTAL_LAVKA_DOOR, PORTAL_KONTORA_DOOR] {
            world
                .commit(ScheduledInput::ResidentAction {
                    tick_ms: next_tick(),
                    actor,
                    verb: WorldVerb::Move {
                        via: portal,
                        complete: true,
                    },
                })
                .expect("Morning return to kontora");
        }
    }
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_NIKITA,
            verb: WorldVerb::Move {
                via: PORTAL_KONTORA_DOOR,
                complete: true,
            },
        })
        .expect("Nikita enter kontora in morning");

    // Софья sets down her loupe momentarily while Пётр unlocks & opens `"сундук"` and sets `"сума"` out.
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_SOFYA,
            verb: WorldVerb::Put {
                item: THING_SEAL_LOUPE,
                into_container: None,
            },
        })
        .expect("Sofya set loupe on desk");

    for verb in [
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::LockOrUnlock {
                key: THING_OFFICIAL_KEY,
                set_locked: false,
            },
        },
        WorldVerb::Alter {
            target: Some(THING_SUNDUK),
            op: AlterOp::OpenContainer,
        },
        WorldVerb::Take {
            item: THING_SUMA,
        },
        WorldVerb::Put {
            item: THING_SUMA,
            into_container: None,
        },
        WorldVerb::Inspect {
            target: THING_SUMA,
            instrument: None,
        },
    ] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_PYOTR,
                verb,
            })
            .expect("Pyotr morning bare-eye inspection of suma");
    }
    let pyotr_bare_seq = last_visual_seq(&world, RES_PYOTR);
    let sofya_morning_bare_seq = last_visual_seq(&world, RES_SOFYA);

    // Now Софья picks up `SealLoupe` and `Inspect`s `"сума"` with `instrument: Some(THING_SEAL_LOUPE)`!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_SOFYA,
            verb: WorldVerb::Take {
                item: THING_SEAL_LOUPE,
            },
        })
        .expect("Sofya take loupe");
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_SOFYA,
            verb: WorldVerb::Inspect {
                target: THING_SUMA,
                instrument: Some(THING_SEAL_LOUPE),
            },
        })
        .expect("Sofya loupe inspection of suma");
    let sofya_loupe_seq = last_visual_seq(&world, RES_SOFYA);

    let extract_suma_cue = |w: &World, r: ResidentId, seq: PerceptSeq| {
        let PerceptObservation::Visual { objects, .. } = &w.visible_percepts(r)[seq.0 as usize].observation
        else {
            panic!("expected visual percept");
        };
        let cue = objects
            .iter()
            .find(|o| o.apparent_kind == "сума")
            .expect("suma visible in percept");
        (cue.seal, cue.cord_nicked)
    };
    let (bare_seal, bare_nicked) = extract_suma_cue(&world, RES_PYOTR, pyotr_bare_seq);
    let (loupe_seal, loupe_nicked) = extract_suma_cue(&world, RES_SOFYA, sofya_loupe_seq);
    let loupe_contrast = LoupeInspectionContrast {
        bare_eye_observer: "Пётр",
        bare_eye_seal: bare_seal,
        bare_eye_cord_nicked: bare_nicked,
        loupe_observer: "Софья",
        loupe_seal,
        loupe_cord_nicked: loupe_nicked,
    };

    // Софья utters dubitative «сума́ я́кобы запеча́тана» (`DubiousSurfaceFacet`)
    // AND mirative «ока́зывается печа́ть слома́ли» (`Discovery` over morning intact expectation + `TamperedSeal`)!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_SOFYA,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(None, ActionPredicate::SealIntact, VerbalAspect::Perfective, Some("сума"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Dubitative },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::DubiousSurfaceFacet {
                        seq: sofya_loupe_seq,
                    }),
                },
            },
        })
        .expect("Sofya dubitative yakoby");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Софья",
        utterance: "сума́ я́кобы запеча́тана",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });

    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_SOFYA,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(None, ActionPredicate::BreakSeal, VerbalAspect::Perfective, Some("печать"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Mirative },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Discovery {
                        prior_seq: sofya_morning_bare_seq,
                        new_evidence: Box::new(EvidenceTerm::Deduced {
                            rule: DeductionRule::TamperedSeal {
                                seal_seq: sofya_loupe_seq,
                                reference_seq: Some(PerceptSeq(0)),
                            },
                        }),
                    }),
                },
            },
        })
        .expect("Sofya mirative okazyvaetsya");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Софья",
        utterance: "ока́зывается печа́ть слома́ли",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });

    // --- Act IV Part B: Dusk ThinIdentification, Polar ИК-3 Cross-Examination, Aspectual Trap, & Lies ---
    // Архип joins `контора` and honestly reports his dusk silhouette observation («Ники́та уходи́л»)
    // at `AuditGrade::ThinIdentification`, while СВ «Ники́та ушёл» is refused (`AspectualOverclaim`)!
    for portal in [PORTAL_CHASOVNYA_DOOR, PORTAL_KONTORA_DOOR] {
        world
            .commit(ScheduledInput::ResidentAction {
                tick_ms: next_tick(),
                actor: RES_ARKHIP,
                verb: WorldVerb::Move {
                    via: portal,
                    complete: true,
                },
            })
            .expect("Arkhip walk to kontora");
    }
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_ARKHIP,
        "Arkhip perfective overclaim on incomplete doorway turnback",
        "Ники́та ушёл",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Leave, VerbalAspect::Perfective, None, true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Honest(EvidenceTerm::Eyewitness {
            seq: arkhip_dusk_attempt_seq,
        }),
    ));
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_ARKHIP,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Leave, VerbalAspect::Imperfective, None, true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness {
                        seq: arkhip_dusk_attempt_seq,
                    }),
                },
            },
        })
        .expect("Arkhip dusk ThinIdentification");
    let arkhip_grade = world.private_audit_grades.last().unwrap().2.clone();
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Архип",
        utterance: "Ники́та уходи́л",
        contour: IntonationContour::Ik1Declarative,
        grade: arkhip_grade,
    });

    // Софья cross-examines Никита in rising polar prosody ИК-3: «Ники́та откры́л сунду́к» (`Verb #10: Ask`).
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_SOFYA,
            verb: WorldVerb::Ask {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Ask { kind: QuestionKind::PolarYesNo, focus: Some(ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true)) },
                    contour: IntonationContour::Ik3PolarQuestion,
                    mode: UtteranceMode::NonAssertoric,
                },
            },
        })
        .expect("Sofya IK-3 polar question");
    let eremei_heard_ik3_seq = last_speech_seq(&world, RES_EREMEI);

    // Refusal Check #3: Еремей (learner accent!) trying to cite Софья's ИК-3 question as `Testified`
    // that Никита opened the chest is rejected with `QuestionCannotLicenseTestimony`!
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_EREMEI,
        "Learner citing IK-3 polar question as testimony",
        "говоря́т Ники́та откры́л сунду́к",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true), source: EvidentialSource::AnonymousReport, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Honest(EvidenceTerm::Testified {
            seq: eremei_heard_ik3_seq,
        }),
    ));

    // Еремей instead asks an admissible learner-accented wh-question in ИК-2 («кто откры́л сунду́к»).
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_EREMEI,
            verb: WorldVerb::Ask {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Ask { kind: QuestionKind::Who, focus: Some(ClaimProposition::episode(None, ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true)) },
                    contour: IntonationContour::Ik2WhOrEmphasis,
                    mode: UtteranceMode::NonAssertoric,
                },
            },
        })
        .expect("Eremei learner-accented wh-question");
    let pyotr_heard_eremei_seq = last_speech_seq(&world, RES_PYOTR);

    // Refusal Check #4a: Никита trying to claim honest НСВ «Ники́та не открыва́л сунду́к» (denying his
    // own attempt!) is rejected with `ContradictedAttemptDenial`, whereas honest СВ «Ники́та не откры́л сунду́к»
    // is admitted!
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_NIKITA,
        "Nikita denying own imperfective attempt",
        "Ники́та не открыва́л сунду́к",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), false), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Honest(EvidenceTerm::Eyewitness {
            seq: nikita_own_attempt_seq,
        }),
    ));
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_NIKITA,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), false), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness {
                        seq: nikita_own_attempt_seq,
                    }),
                },
            },
        })
        .expect("Nikita honest perfective denial");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Никита",
        utterance: "Ники́та не откры́л сунду́к",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });

    // Check #4b: Фёдор commits an explicit `LoggedLie` (`FlipPolarity`, `SelfProtection`): «Фёдор не снял печа́ть»!
    let fyodor_lie_spec = LieSpec {
        anchor: Some(EvidenceTerm::Eyewitness {
            seq: fyodor_broke_seal_seq,
        }),
        base_claim: ClaimProposition {
            subject: Some(LexicalEntity::PersonName("Фёдор")),
            predicate: ActionPredicate::BreakSeal,
            aspect: VerbalAspect::Perfective,
            object: Some(LexicalEntity::ObjectKind("печать")),
            instrument: None,
            place: None,
            polarity: true,
        },
        edit: LieEdit::FlipPolarity,
        motive: LieMotive::SelfProtection,
    };
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_FYODOR,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Фёдор"), ActionPredicate::BreakSeal, VerbalAspect::Perfective, Some("печать"), false), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Lie(fyodor_lie_spec),
                },
            },
        })
        .expect("Fyodor LoggedLie commit");
    let fyodor_lie_grade = world.private_audit_grades.last().unwrap().2.clone();
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Фёдор",
        utterance: "Фёдор не снял печа́ть",
        contour: IntonationContour::Ik1Declarative,
        grade: fyodor_lie_grade,
    });

    // Refusal Check #5: Uninvolved Самсон at the smithy (`кузница`) trying to lie about an unseen
    // object (`"сундук"`) or measured seal facet (`"не запеча́тана"`) is rejected!
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_SAMSON,
        "Samson lying about unseen object outside epistemic cone",
        "Фёдор откры́л сунду́к",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Фёдор"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Lie(LieSpec {
            anchor: None,
            base_claim: ClaimProposition {
                subject: Some(LexicalEntity::PersonName("Фёдор")),
                predicate: ActionPredicate::Open,
                aspect: VerbalAspect::Perfective,
                object: Some(LexicalEntity::ObjectKind("сундук")),
                instrument: None,
                place: None,
                polarity: true,
            },
            edit: LieEdit::FabricateFromKnownRefs,
            motive: LieMotive::GossipEmbellishment,
        }),
    ));
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_SAMSON,
        "Samson lying about unobserved measured seal facet",
        "не запеча́тана",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(None, ActionPredicate::SealIntact, VerbalAspect::Perfective, None, false), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Lie(LieSpec {
            anchor: None,
            base_claim: ClaimProposition {
                subject: None,
                predicate: ActionPredicate::SealIntact,
                aspect: VerbalAspect::Perfective,
                object: None,
                instrument: None,
                place: None,
                polarity: false,
            },
            edit: LieEdit::FabricateFromKnownRefs,
            motive: LieMotive::GossipEmbellishment,
        }),
    ));

    // --- Act IV Part C: Марфа -> Кузьма (`мол`) -> Лука (`говорят`) Rumor Chain & Hearsay Refusals ---
    // Марфа's perfective overclaim СВ «Ники́та откры́л сунду́к» is refused (`AspectualOverclaim`)!
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_MARFA,
        "Marfa perfective overclaim on imperfective attempt",
        "Ники́та откры́л сунду́к",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Honest(EvidenceTerm::Eyewitness {
            seq: marfa_saw_attempt_seq,
        }),
    ));

    // Марфа honestly reports НСВ in Northern *оканье*: «Ники́та открыва́л сунду́к» in `лавка`!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_MARFA,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness {
                        seq: marfa_saw_attempt_seq,
                    }),
                },
            },
        })
        .expect("Marfa honest imperfective report");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Марфа",
        utterance: "Ники́та открыва́л сунду́к",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });
    let kuzma_heard_marfa_seq = last_speech_seq(&world, RES_KUZMA);

    // Кузьма relays Марфа's words with `мол`: «Ма́рфа мол Ники́та открыва́л сунду́к»!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_KUZMA,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::NamedReport("Марфа"), stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Testified {
                        seq: kuzma_heard_marfa_seq,
                    }),
                },
            },
        })
        .expect("Kuzma mol relay");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Кузьма",
        utterance: "Ма́рфа мол Ники́та открыва́л сунду́к",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });
    let luka_heard_kuzma_seq = last_speech_seq(&world, RES_LUKA);

    // Лука spreads anonymous Southern `[ɣ]` reportative: «говоря́т Ники́та открыва́л сунду́к»!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_LUKA,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::AnonymousReport, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Testified {
                        seq: luka_heard_kuzma_seq,
                    }),
                },
            },
        })
        .expect("Luka govoryat relay");
    admitted_speech.push(AdmittedSpeechEntry {
        event_seq: (world.events.len() - 1) as u64,
        speaker: "Лука",
        utterance: "говоря́т Ники́та открыва́л сунду́к",
        contour: IntonationContour::Ik1Declarative,
        grade: AuditGrade::Sufficient,
    });
    let tikhon_heard_luka_anon_seq = last_speech_seq(&world, RES_TIKHON);
    // Тихон also echoes anonymous `говоря́т` in `лавка` so Лука hears a pure anonymous `говоря́т` token!
    world
        .commit(ScheduledInput::ResidentAction {
            tick_ms: next_tick(),
            actor: RES_TIKHON,
            verb: WorldVerb::Assert {
                proposal: ProposedUtterance {
                    act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::AnonymousReport, stance: EpistemicStance::Vouch },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Testified {
                        seq: tikhon_heard_luka_anon_seq,
                    }),
                },
            },
        })
        .expect("Tikhon govoryat echo");
    let luka_heard_anon_seq = last_speech_seq(&world, RES_LUKA);

    // Refusal Check #1: Лука trying to escalate `говоря́т ...` into unmarked eyewitness `Ники́та открыва́л сунду́к`
    // is rejected (`UnloggedHearsayEscalation`)!
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_LUKA,
        "Luka escalating hearsay into unmarked direct claim",
        "Ники́та открыва́л сунду́к",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Honest(EvidenceTerm::Testified {
            seq: luka_heard_anon_seq,
        }),
    ));

    // Refusal Check #2: Лука trying to launder anonymous `говоря́т ...` into `Пётр мол Ники́та открыва́л сунду́к`
    // is rejected (`UnresolvedSourceForMol("Пётр")`)!
    refusal_checks.push(expect_epistemic_refusal(
        &world,
        RES_LUKA,
        "Luka laundering anonymous govoryat into named Pyotr mol",
        "Пётр мол Ники́та открыва́л сунду́к",
        SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::NamedReport("Пётр"), stance: EpistemicStance::Vouch },
        IntonationContour::Ik1Declarative,
        UtteranceMode::Honest(EvidenceTerm::Testified {
            seq: luka_heard_anon_seq,
        }),
    ));

    // ========================================================================
    // Collect Phonetic Samples & IK-1 vs IK-3 Prosodic Contrast
    // ========================================================================

    let phonetic_samples = vec![
        build_phonetic_sample(
            &world,
            "Latched shutter in night rain",
            "Фёдор",
            RES_DUNYA,
            dunya_shutter_speech_seq,
            "MoscowStandard -> LatchedShutter(14dB rain)",
        ),
        build_phonetic_sample(
            &world,
            "Northern оканье into Southern ear",
            "Марфа",
            RES_KUZMA,
            kuzma_heard_marfa_seq,
            "NorthernOkanje -> southern_russian_valley",
        ),
        build_phonetic_sample(
            &world,
            "Southern [ɣ] reportative into Northern ear",
            "Лука",
            RES_TIKHON,
            tikhon_heard_luka_anon_seq,
            "SouthernGfricative -> northern_tsokanje_valley",
        ),
        build_phonetic_sample(
            &world,
            "Rising ИК-3 polar cross-examination",
            "Софья",
            RES_EREMEI,
            eremei_heard_ik3_seq,
            "MoscowStandard (ИК-3)",
        ),
        build_phonetic_sample(
            &world,
            "Learner palatalization & unreduced-o accent",
            "Еремей",
            RES_PYOTR,
            pyotr_heard_eremei_seq,
            "Learner(merge=0.55, o=0.60, yi=0.45)",
        ),
    ];

    let contrast_words = "Ники́та откры́л сунду́к";
    let ik1_lat = synthesize_russian_lattice(
        contrast_words,
        DialectProfile::MoscowStandard,
        IntonationContour::Ik1Declarative,
        25.0,
    );
    let ik3_lat = synthesize_russian_lattice(
        contrast_words,
        DialectProfile::MoscowStandard,
        IntonationContour::Ik3PolarQuestion,
        25.0,
    );
    let ik_contrast = IkProsodyContrast {
        surface_words: contrast_words,
        ik1_contour: ik1_lat.scan_metre().intonation,
        ik1_parsed_act: world.lexicon.parse_lattice(&ik1_lat, 2)[0].act.clone(),
        ik3_contour: ik3_lat.scan_metre().intonation,
        ik3_parsed_act: world.lexicon.parse_lattice(&ik3_lat, 2)[0].act.clone(),
    };

    // ========================================================================
    // ACT VI: Counterfactual Witness Erasure & Perceptual Indistinguishability
    // ========================================================================

    let (cf_world, raw_skipped) = world
        .replay_without_event(nikita_attempt_event_seq)
        .expect("counterfactual replay preserves conservation");

    let describe_scheduled = |inp: &ScheduledInput| -> String {
        match inp {
            ScheduledInput::EnvironmentalBell { strike_count, .. } => {
                format!("Bell(strike={strike_count})")
            }
            ScheduledInput::ResidentAction { actor, verb, .. } => {
                let who = world.residents[actor].name;
                match verb {
                    WorldVerb::Assert { proposal }
                    | WorldVerb::Ask { proposal }
                    | WorldVerb::Recite { proposal }
                    | WorldVerb::Evade { proposal, .. }
                    | WorldVerb::Pledge { proposal, .. } => {
                        format!("{who}: {:?}", proposal.act)
                    }
                    other => format!("{who}: {other:?}"),
                }
            }
        }
    };

    // Map skipped schedule indices back to human-readable descriptions from `world.events`:
    let skipped_actions: Vec<(usize, String, EngineError)> = raw_skipped
        .into_iter()
        .map(|(sched_idx, err)| {
            let desc = describe_scheduled(&world.events[sched_idx].input);
            (sched_idx, desc, err)
        })
        .collect();

    // Verify NO percept sequence anywhere in `cf_world` licenses Marfa's, Kuzma's, or Luka's rumor!
    let any_seq_admits =
        |w: &World, r: ResidentId, act: SpeechActIntent, use_testimony: bool| -> bool {
        let len = w.visible_percepts(r).len() as u32;
        (0..len).any(|s| {
            let ev = if use_testimony {
                EvidenceTerm::Testified { seq: PerceptSeq(s) }
            } else {
                EvidenceTerm::Eyewitness { seq: PerceptSeq(s) }
            };
            w.verify_utterance_for_resident(
                r,
                &ProposedUtterance {
                    act: act.clone(),
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(ev),
                },
            )
            .is_ok()
        })
    };

    let sofya_tamper_discovery_survived = cf_world.events.iter().any(|ev| {
        matches!(
            &ev.input,
            ScheduledInput::ResidentAction {
                actor: RES_SOFYA,
                verb: WorldVerb::Assert { proposal },
                ..
            } if matches!(proposal.act, SpeechActIntent::Assert { stance: EpistemicStance::Mirative, .. })
        )
    });

    let counterfactual = CounterfactualErasureSummary {
        omitted_event_seq: nikita_attempt_event_seq,
        omitted_description: "Никита дёргает запертый сундук в конторе",
        original_events: world.events.len(),
        counterfactual_events: cf_world.events.len(),
        skipped_actions,
        counterfactual_silver_kopeks: cf_world.ledger.current_silver_kopeks(),
        counterfactual_wax_units: cf_world.ledger.current_wax_units(),
        marfa_rumor_admissible_in_cf: any_seq_admits(
            &cf_world,
            RES_MARFA,
            SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
            false,
        ),
        kuzma_mol_admissible_in_cf: any_seq_admits(
            &cf_world,
            RES_KUZMA,
            SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::NamedReport("Марфа"), stance: EpistemicStance::Vouch },
            true,
        ),
        luka_govoryat_admissible_in_cf: any_seq_admits(
            &cf_world,
            RES_LUKA,
            SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::AnonymousReport, stance: EpistemicStance::Vouch },
            true,
        ),
        sofya_tamper_discovery_survived,
    };

    let (dusk_f, dusk_n, door_f, door_n, obs_arkhip, dusk_clarity) =
        build_dusk_and_door_indistinguishable_pairs();
    let indistinguishability = IndistinguishabilitySummary {
        observer: world.residents[&obs_arkhip].name,
        dusk_silhouette_face_clarity: dusk_clarity,
        dusk_silhouette_indistinguishable: World::indistinguishable(obs_arkhip, &dusk_f, &dusk_n),
        closed_door_rattle_indistinguishable: World::indistinguishable(obs_arkhip, &door_f, &door_n),
    };

    // ========================================================================
    // Conservation & Declared-Reads Audit Summary
    // ========================================================================

    world
        .ledger
        .verify_conservation()
        .expect("final conservation holds");

    let mut wax_in_stock = 0u64;
    let mut wax_in_intact_seals = 0u64;
    let mut wax_in_remnants = 0u64;
    for ve in world.ledger.entries().values() {
        if let LedgerValue::Thing(th) = &ve.value {
            match th.kind {
                ThingKind::WaxStock { units } => wax_in_stock += u64::from(units),
                ThingKind::Container { seal, .. } => {
                    wax_in_intact_seals += u64::from(seal.wax_units())
                }
                ThingKind::WaxRemnant { units, .. } => wax_in_remnants += u64::from(units),
                _ => {}
            }
        }
    }

    let undeclared_read_violations = world
        .events
        .iter()
        .filter(|ev| !ev.actual_reads.is_subset(&ev.declared_reads))
        .count();

    let verb_tag = |v: &WorldVerb| -> u8 {
        match v {
            WorldVerb::Move { .. } => 1,
            WorldVerb::Take { .. } => 2,
            WorldVerb::Put { .. } => 3,
            WorldVerb::Alter { .. } => 4,
            WorldVerb::Inspect { .. } => 5,
            WorldVerb::GrantRight { .. } => 6,
            WorldVerb::Pledge { .. } => 7,
            WorldVerb::Fulfill { .. } => 8,
            WorldVerb::Assert { .. } => 9,
            WorldVerb::Ask { .. } => 10,
            WorldVerb::Evade { .. } => 11,
            WorldVerb::Recite { .. } => 12,
        }
    };
    let mut seen_verbs = std::collections::BTreeSet::new();
    for ev in &world.events {
        if let ScheduledInput::ResidentAction { verb, .. } = &ev.input {
            seen_verbs.insert(verb_tag(verb));
        }
    }

    let obl_status = |id: ObligationId| -> ObligationStatus {
        match &world.ledger.entries()[&LedgerKey::Obligation(id)].value {
            LedgerValue::Obligation(ob) => ob.status,
            _ => unreachable!(),
        }
    };

    let total_percepts: usize = world.percept_logs.values().map(|l| l.len()).sum();
    let conservation = ConservationSummary {
        initial_silver_kopeks: initial_silver,
        final_silver_kopeks: world.ledger.current_silver_kopeks(),
        initial_wax_units: initial_wax,
        final_wax_units: world.ledger.current_wax_units(),
        wax_in_stock,
        wax_in_intact_seals,
        wax_in_remnants,
        total_events: world.events.len(),
        total_percepts,
        undeclared_read_violations,
        distinct_verb_kinds_committed: seen_verbs.len(),
        nikita_obligation_status: obl_status(OBLIGATION_NIKITA_MAILBAG),
        marfa_obligation_status: obl_status(OBLIGATION_MARFA_SCROLL),
    };

    BerezovkaReport {
        world,
        nikita_attempt_event_seq,
        conservation,
        shutter_ambiguity,
        loupe_contrast,
        phonetic_samples,
        ik_contrast,
        verse_drift,
        admitted_speech,
        refusal_checks,
        counterfactual,
        indistinguishability,
    }
}

// ============================================================================
// Unit & Integration Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berezovka_twelve_residents_all_twelve_verbs_and_conservation_laws_hold() {
        let rep = run_berezovka_incident();
        assert_eq!(rep.world.residents.len(), 12);
        assert_eq!(rep.conservation.distinct_verb_kinds_committed, 12);
        assert_eq!(rep.conservation.undeclared_read_violations, 0);

        // Silver & wax conservation across key impression, seal break, remnant melt, and re-sealing:
        assert_eq!(rep.conservation.initial_silver_kopeks, 120);
        assert_eq!(rep.conservation.final_silver_kopeks, 120);
        assert_eq!(rep.conservation.initial_wax_units, 10);
        assert_eq!(rep.conservation.final_wax_units, 10);
        assert_eq!(
            rep.conservation.wax_in_stock
                + rep.conservation.wax_in_intact_seals
                + rep.conservation.wax_in_remnants,
            10
        );

        // Bilateral obligations at Bell 1 vs Bell 2:
        assert_eq!(
            rep.conservation.nikita_obligation_status,
            ObligationStatus::DefaultedAtBell
        );
        assert_eq!(
            rep.conservation.marfa_obligation_status,
            ObligationStatus::FulfilledAtBell
        );
    }

    #[test]
    fn shutter_ambiguity_loupe_resolution_and_epistemic_non_escalation_hold() {
        let rep = run_berezovka_incident();

        // 1. Latched shutter voice ambiguity (`LowBass` shared by Фёдор and Никита):
        assert!(!rep.shutter_ambiguity.co_visible);
        assert!(rep.shutter_ambiguity.snr_db < 18.0);
        assert!(
            (rep.shutter_ambiguity.prob_fyodor - rep.shutter_ambiguity.prob_nikita).abs() < 1e-5
        );
        assert!(rep.shutter_ambiguity.prob_fyodor < TAU_MOL_VOICE_ID);

        // 2. Bare-eye vs SealLoupe inspection of the counterfeit-resealed `"сума"`:
        assert_eq!(
            rep.loupe_contrast.bare_eye_seal,
            Some(ObservedSealCue::IntactWax {
                resolved_mark: None
            })
        );
        assert_eq!(rep.loupe_contrast.bare_eye_cord_nicked, None);
        assert_eq!(
            rep.loupe_contrast.loupe_seal,
            Some(ObservedSealCue::IntactWax {
                resolved_mark: Some(COUNTERFEIT_DIE_MARK)
            })
        );
        assert_eq!(rep.loupe_contrast.loupe_cord_nicked, Some(true));

        // 3. Dusk silhouette yields `ThinIdentification`; Fyodor's denial logs a `LoggedLie`:
        assert!(rep
            .admitted_speech
            .iter()
            .any(|s| s.speaker == "Архип" && s.grade == AuditGrade::ThinIdentification));
        assert_eq!(rep.world.lies_by(RES_FYODOR).len(), 1);
        assert_eq!(
            rep.world.lies_by(RES_FYODOR)[0].edit,
            LieEdit::FlipPolarity
        );

        // 4. All required epistemic & aspectual refusal gates fired cleanly:
        let has_refusal = |pred: fn(&AuditRefusal) -> bool| -> bool {
            rep.refusal_checks.iter().any(|r| pred(&r.refusal))
        };
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::AspectualOverclaim {
                claimed: VerbalAspect::Perfective,
                supported: VerbalAspect::Imperfective
            }
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::UnloggedHearsayEscalation
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::UnresolvedSourceForMol("Пётр")
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::QuestionCannotLicenseTestimony(_)
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::ContradictedAttemptDenial
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::OutsideEpistemicCone("сундук")
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::UnobservedMeasuredFacet("печать")
        )));
        assert!(has_refusal(|r| matches!(
            r,
            AuditRefusal::UnauthorizedClaimSmuggledInVerse
        )));

        // 5. Identical Russian words parse as Assert under ИК-1 vs PolarYesNo Ask under ИК-3:
        assert_eq!(rep.ik_contrast.ik1_contour, IntonationContour::Ik1Declarative);
        assert_eq!(
            rep.ik_contrast.ik3_contour,
            IntonationContour::Ik3PolarQuestion
        );
        assert!(matches!(
            rep.ik_contrast.ik1_parsed_act,
            ParsedSpeechAct::Assert {
                source_kind: EvidentialSource::Direct,
                stance: EpistemicStance::Vouch,
                ..
            }
        ));
        assert!(matches!(
            rep.ik_contrast.ik3_parsed_act,
            ParsedSpeechAct::Ask {
                kind: QuestionKind::PolarYesNo,
                ..
            }
        ));
    }

    #[test]
    fn pushkin_trochee_survives_valley_drift_and_counterfactual_erasure_removes_rumor_chain() {
        let rep = run_berezovka_incident();

        // 1. Oral poetry metre & feminine clausula survive Northern -> Southern sound change:
        assert_eq!(rep.verse_drift.tikhon_foot, PoeticFoot::Trochee);
        assert_eq!(rep.verse_drift.tikhon_clausula, 1);
        assert_eq!(rep.verse_drift.kuzma_transduced_foot, PoeticFoot::Trochee);
        assert_eq!(rep.verse_drift.kuzma_transduced_clausula, 1);
        assert_eq!(rep.verse_drift.kuzma_southern_foot, PoeticFoot::Trochee);
        assert_eq!(rep.verse_drift.kuzma_southern_clausula, 1);
        assert!(
            rep.verse_drift
                .tikhon_northern_ipa
                .contains(Phone::OpenO.ipa()),
            "Tikhon Northern оканье lattice must preserve [ɔ] in «не́бо»: {}",
            rep.verse_drift.tikhon_northern_ipa
        );
        assert!(
            rep.verse_drift
                .kuzma_southern_ipa
                .contains(Phone::Gamma.ipa()),
            "Kuzma Southern lattice must realize [ɣ] in «мгло́ю»: {}",
            rep.verse_drift.kuzma_southern_ipa
        );
        assert!(rep.verse_drift.cross_valley_rhyme_score > 0.65);

        // 2. Counterfactual witness erasure (`replay_without_event`) removes Marfa -> Kuzma -> Luka
        //    rumor chain while preserving silver, wax, and Sofya's loupe discovery!
        assert!(!rep.counterfactual.marfa_rumor_admissible_in_cf);
        assert!(!rep.counterfactual.kuzma_mol_admissible_in_cf);
        assert!(!rep.counterfactual.luka_govoryat_admissible_in_cf);
        assert!(rep.counterfactual.sofya_tamper_discovery_survived);
        assert_eq!(rep.counterfactual.counterfactual_silver_kopeks, 120);
        assert_eq!(rep.counterfactual.counterfactual_wax_units, 10);
        assert!(rep.counterfactual.skipped_actions.len() >= 4);

        // 3. Perceptual indistinguishability (`World::indistinguishable`) for Фёдор vs Никита:
        assert!(rep.indistinguishability.dusk_silhouette_face_clarity < 0.65);
        assert!(rep.indistinguishability.dusk_silhouette_indistinguishable);
        assert!(rep.indistinguishability.closed_door_rattle_indistinguishable);
    }
}

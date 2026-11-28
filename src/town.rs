//! Reusable residents, routes and initial stock of Berezovka.
use crate::ledger::*;
use crate::percept::{DayPart, PitchRegister};
use crate::phoneme::{BandAttenuation, SoundChangeTransducer};
use crate::russian::DialectProfile;
use crate::world::{ResidentProfile, World};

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
pub const PLACE_FERRY: PlaceId = PlaceId(7);
pub const PORTAL_FERRY: PortalId = PortalId(6);
pub const PORTAL_HEARTH: PortalId = PortalId(7);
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
            RES_PYOTR | RES_NIKITA | RES_MARFA => (&["Пётр", "Никита", "Марфа", "Фёдор", "Софья"], &["контора", "часовня", "лавка", "переправа"]),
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
    build_station(false, WORLD_SEED_BEREZOVKA)
}

/// In the inhabited town the back room has a street entrance and the yard leads to the ferry.
pub fn build_inhabited_berezovka(seed: u64) -> World {
    build_station(true, seed)
}

fn build_station(inhabited: bool, seed: u64) -> World {
    let mut ledger = WorldLedger::new();
    let gen = EventId::GENESIS;

    #[rustfmt::skip]
    let places = [
        (PLACE_KONTORA, "Почтовая контора", "контора", true, 0.82, 28.0, false),
        (PLACE_GORNITSA, "Задняя горница", "горница", true, 0.76, 27.0, false),
        (PLACE_DVOR, "Постоялый двор", "двор", false, 0.12, 31.0, true),
        (PLACE_LAVKA, "Лавка Кузьмы", "лавка", true, 0.80, 28.0, false),
        (PLACE_KUZNITSA, "Кузница Самсона", "кузница", true, 0.78, 34.0, false),
        (PLACE_CHASOVNYA, "Придорожная часовня", "часовня", true, 0.75, 27.0, true),
    ];
    let ferry = (
        PLACE_FERRY,
        "Речная переправа",
        "переправа",
        false,
        0.14,
        29.0,
        true,
    );
    for (id, name, archetype, indoor, base_light, ambient_noise_db, sky_visible) in
        places.into_iter().chain(inhabited.then_some(ferry))
    {
        let pl = PlaceState {
            id,
            name,
            archetype,
            indoor,
            base_light,
            ambient_noise_db,
            sky_visible,
        };
        ledger
            .insert_genesis(LedgerKey::Place(pl.id), LedgerValue::Place(pl), gen)
            .expect("valid genesis place");
    }

    #[rustfmt::skip]
    let portals = [
        (PORTAL_SHUTTER, PLACE_KONTORA, PLACE_GORNITSA, "ставень", ApertureState::Shuttered, BandAttenuation::OPEN_QUIET_ROOM, BandAttenuation::closed_timber_door(29.0)),
        (PORTAL_KONTORA_DOOR, PLACE_KONTORA, PLACE_DVOR, "дверь конторы", ApertureState::Open, BandAttenuation::open_distance(2.0, 29.0), BandAttenuation::closed_timber_door(30.0)),
        (PORTAL_LAVKA_DOOR, PLACE_DVOR, PLACE_LAVKA, "дверь лавки", ApertureState::Open, BandAttenuation::open_distance(2.5, 29.0), BandAttenuation::closed_timber_door(30.0)),
        (PORTAL_KUZNITSA_GATE, PLACE_DVOR, PLACE_KUZNITSA, "ворота кузницы", ApertureState::Closed, BandAttenuation::open_distance(3.0, 34.0), BandAttenuation::closed_timber_door(34.0)),
        (PORTAL_CHASOVNYA_DOOR, PLACE_DVOR, PLACE_CHASOVNYA, "паперть часовни", ApertureState::Open, BandAttenuation::open_distance(2.5, 28.0), BandAttenuation::closed_timber_door(29.0)),
    ];
    let street = [
        (PORTAL_FERRY, PLACE_FERRY, "спуск к реке"),
        (PORTAL_HEARTH, PLACE_GORNITSA, "крыльцо горницы"),
    ];
    let entrances = street
        .into_iter()
        .filter(|_| inhabited)
        .map(|(id, place, name)| {
            (
                id,
                PLACE_DVOR,
                place,
                name,
                ApertureState::Open,
                BandAttenuation::open_distance(3.0, 29.0),
                BandAttenuation::closed_timber_door(30.0),
            )
        });
    for (id, place_a, place_b, name, aperture, band_when_open, band_when_closed) in
        portals.into_iter().chain(entrances)
    {
        let po = PortalState {
            id,
            place_a,
            place_b,
            name,
            aperture,
            band_when_open,
            band_when_closed,
            lock_tumblers: None,
            locked: false,
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        };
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
    use Custody::{AtPlace, HeldBy, Inside};
    use ThingKind::*;
    #[rustfmt::skip]
    let stock = [
        (THING_SUMA, "сума", AtPlace(PLACE_KONTORA), Container { open: false, lock_tumblers: None, locked: false, seal: SealFacet::Sealed { mark: OFFICIAL_UYEZD_MARK, wax_units: 2 }, cord_nicked: false }),
        (THING_SUNDUK, "сундук", AtPlace(PLACE_KONTORA), Container { open: false, lock_tumblers: Some(OFFICIAL_CHEST_BITTING), locked: true, seal: SealFacet::Unsealed, cord_nicked: false }),
        (THING_SILVER_POUCH, "серебро", Inside(THING_SUNDUK), SilverPouch { kopeks: 120 }),
        (THING_OFFICIAL_KEY, "ключ", HeldBy(RES_PYOTR), KeyMetal { bitting: Some(OFFICIAL_CHEST_BITTING) }),
        (THING_OFFICIAL_DIE, crate::percept::REFERENCE_DIE, HeldBy(RES_PYOTR), SealDie { mark: OFFICIAL_UYEZD_MARK }),
        (THING_STATION_WAX, "воск", AtPlace(PLACE_KONTORA), WaxStock { units: 4 }),
        (THING_LOCKSMITH_FILE, "напильник", HeldBy(RES_FYODOR), Tool { instrument: InstrumentKind::LocksmithFile }),
        (THING_BLANK_KEY, "ключ", HeldBy(RES_FYODOR), KeyMetal { bitting: None }),
        (THING_FYODOR_WAX, "воск", HeldBy(RES_FYODOR), WaxStock { units: 4 }),
        (THING_COUNTERFEIT_DIE, "печать", HeldBy(RES_FYODOR), SealDie { mark: COUNTERFEIT_DIE_MARK }),
        (THING_LANTERN, "фонарь", HeldBy(RES_ARKHIP), Tool { instrument: InstrumentKind::Lantern }),
        (THING_SEAL_LOUPE, "лупа", HeldBy(RES_SOFYA), Tool { instrument: InstrumentKind::SealLoupe }),
        (THING_VERSE_SCROLL, "письмо", AtPlace(PLACE_KONTORA), Document { inscription: PUSHKIN_VERSE_LINE }),
        (THING_PROVERB_SLIP, "письмо", AtPlace(PLACE_LAVKA), Document { inscription: PROVERB_NEAR_HOMOPHONE }),
    ];
    for (id, apparent_kind, custody, kind) in stock {
        let item = ThingState {
            id,
            apparent_kind,
            custody,
            kind,
        };
        ledger
            .insert_genesis(LedgerKey::Thing(id), LedgerValue::Thing(item), gen)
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
        .insert_genesis(
            LedgerKey::WeatherRainDb,
            LedgerValue::WeatherRainDb(0.0),
            gen,
        )
        .expect("valid genesis rain");

    World::new(
        seed,
        if inhabited {
            DayPart::Night
        } else {
            DayPart::Dusk
        },
        Some(OFFICIAL_UYEZD_MARK),
        ledger,
        berezovka_residents(),
    )
    .expect("valid Berezovka world conservation")
}

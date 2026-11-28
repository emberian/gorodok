//! Reusable residents, routes and initial stock of Berezovka.
use crate::ledger::*;
use crate::percept::{DayPart, PitchRegister};
use crate::phoneme::{BandAttenuation, SoundChangeTransducer};
use crate::russian::DialectProfile;
use crate::world::{World, ResidentProfile};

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
    use DialectProfile::*;
    use PitchRegister::*;
    #[rustfmt::skip]
    let profiles = [
        (RES_PYOTR, "Пётр", "станционный смотритель", MoscowStandard, "шинель", "средний", Baritone, 122, None),
        (RES_FYODOR, "Фёдор", "замочник", MoscowStandard, "тулуп", "высокий", LowBass, 96, None),
        (RES_MARFA, "Марфа", "ключница", NorthernOkanje, "платок", "средний", HighSoprano, 156, None),
        (RES_NIKITA, "Никита", "ямщик", SouthernGfricative, "тулуп", "высокий", LowBass, 96, None),
        (RES_SAMSON, "Самсон", "кузнец", NorthernOkanje, "фартук", "высокий", Baritone, 112, None),
        (RES_KUZMA, "Кузьма", "лавочник", SouthernGfricative, "кафтан", "средний", TenorContralto, 134, Some(SoundChangeTransducer::southern_russian_valley())),
        (RES_ARKHIP, "Архип", "сторож", MoscowStandard, "армяк", "сутулый", Baritone, 118, None),
        (RES_SOFYA, "Софья", "учительница", MoscowStandard, "шаль", "средний", HighSoprano, 162, None),
        (RES_EREMEI, "Еремей", "аптекарь", Learner { hard_soft_merge: 0.55, unreduced_o: 0.60, yi_merge: 0.45 }, "сюртук", "сутулый", TenorContralto, 140, None),
        (RES_DUNYA, "Дуня", "белошвейка", MoscowStandard, "сарафан", "средний", HighSoprano, 160, None),
        (RES_TIKHON, "Тихон", "дьячок-сказитель", NorthernOkanje, "ряса", "сутулый", TenorContralto, 128, Some(SoundChangeTransducer::northern_tsokanje_valley())),
        (RES_LUKA, "Лука", "перевозчик", SouthernGfricative, "армяк", "средний", Baritone, 116, None),
    ];
    profiles.into_iter().map(|(id, name, role, dialect, coat, stature, voice_register, spectral_brightness, ear_transducer)| ResidentProfile {
        id, name, role, dialect, coat, stature, voice_register, spectral_brightness, ear_transducer,
    }).collect()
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
    let ferry = (PLACE_FERRY, "Речная переправа", "переправа", false, 0.14, 29.0, true);
    for (id, name, archetype, indoor, base_light, ambient_noise_db, sky_visible) in places.into_iter().chain(inhabited.then_some(ferry)) {
        let pl = PlaceState { id, name, archetype, indoor, base_light, ambient_noise_db, sky_visible };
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
    let street = [(PORTAL_FERRY, PLACE_FERRY, "спуск к реке"), (PORTAL_HEARTH, PLACE_GORNITSA, "крыльцо горницы")];
    let entrances = street.into_iter().filter(|_| inhabited).map(|(id, place, name)|
        (id, PLACE_DVOR, place, name, ApertureState::Open, BandAttenuation::open_distance(3.0, 29.0), BandAttenuation::closed_timber_door(30.0)));
    for (id, place_a, place_b, name, aperture, band_when_open, band_when_closed) in portals.into_iter().chain(entrances) {
        let po = PortalState { id, place_a, place_b, name, aperture, band_when_open, band_when_closed, lock_tumblers: None, locked: false, band_when_shuttered: BandAttenuation::latched_shutter(0.0) };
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
            "печать",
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
        seed,
        if inhabited {DayPart::Night} else {DayPart::Dusk},
        Some(OFFICIAL_UYEZD_MARK),
        ledger,
        berezovka_residents(),
    )
    .expect("valid Berezovka world conservation")
}


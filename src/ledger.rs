//! Conserved + capability world store, closed physical facets, bilateral deadline obligations,
//! and Declared-Reads enforcement (`ReadSnapshot`) over content-addressed `EventId`s.
//!
//! Design invariants:
//! 1. **Physics never consults `Right`**: locks, seals, wax impressions, key filing, and
//!    apertures operate strictly on physical facets (`BittingId`, `DieMarkId`, `WaxStock`,
//!    `InstrumentKind`), never on institutional `RightEntry` appointments.
//! 2. **Conservation across `Alter` ops**: total wax units (`WaxStock` + intact `SealFacet::Sealed`
//!    + `WaxRemnant`), total silver kopeks (`SilverPouch`), and non-fungible conserved hardware
//!    (`Container`, `KeyMetal`, `SealDie`, `Tool`) remain invariant across all non-genesis writes.
//! 3. **Declared-Reads Law**: `ReadSnapshot::get` refuses undeclared keys with
//!    `LedgerRefusal::UndeclaredRead` and records exact `(LedgerKey, u64, EventId)` dependencies
//!    for causal event parent construction.

use crate::hash::{Digest32, Hasher};
use crate::phoneme::BandAttenuation;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

// ============================================================================
// Strongly Typed Identifiers
// ============================================================================

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct EventId(pub Digest32);

impl EventId {
    pub const GENESIS: Self = Self(Digest32::ZERO);

    pub fn hash_into(&self, h: &mut Hasher) {
        h.digest(&self.0);
    }
}

impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ev:{}", self.0.short_hex())
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PlaceId(pub u32);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PortalId(pub u32);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ThingId(pub u64);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ResidentId(pub u32);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RightId(pub u64);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ObligationId(pub u64);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BittingId(pub u32);

#[derive(borsh::BorshSerialize, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DieMarkId(pub u32);

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct LawId(pub u32);

// ============================================================================
// Conservation Ontology, Places, Portals, & Custody
// ============================================================================

/// Ontological conservation discipline governing how ledger entities may be created,
/// split, copied, or transferred.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ConservationClass {
    /// Physical mass and artifacts: silver kopeks, wax stock, intact seals, broken wax remnants,
    /// keys, containers, seal dies, and instruments.
    Conserved,
    /// Orthographic text inscriptions that can be transcribed onto another sheet without
    /// consuming the source inscription.
    Copyable,
    /// Institutional appointments, custody commissions, and station passes governed by
    /// `GrantMode` authority rules rather than physical mechanics.
    Right,
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlaceState {
    pub id: PlaceId,
    pub name: &'static str,
    pub archetype: &'static str,
    pub indoor: bool,
    pub base_light: f32,
    pub ambient_noise_db: f32,
    pub sky_visible: bool,
}

impl PlaceState {
    /// Computes effective local illumination in `[0.0, 1.0]` from daylight (`0.0..=1.0`) and
    /// whether a lit `Lantern` is present in the place.
    pub fn effective_light(&self, daylight_factor: f32, lantern_present: bool) -> f32 {
        let sky_term = if !self.indoor {
            daylight_factor.clamp(0.0, 1.0)
        } else if self.sky_visible {
            daylight_factor.clamp(0.0, 1.0) * 0.55
        } else {
            0.0
        };
        let lantern_boost = if lantern_present { 0.45 } else { 0.0 };
        (self.base_light.clamp(0.0, 1.0).max(sky_term) + lantern_boost).clamp(0.0, 1.0)
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.u32(self.id.0);
        h.field_str(self.name);
        h.field_str(self.archetype);
        h.u8(u8::from(self.indoor));
        h.f32_canon(self.base_light);
        h.f32_canon(self.ambient_noise_db);
        h.u8(u8::from(self.sky_visible));
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ApertureState {
    Open,
    Closed,
    Shuttered,
}

impl ApertureState {
    fn tag(self) -> u8 {
        match self {
            ApertureState::Open => 1,
            ApertureState::Closed => 2,
            ApertureState::Shuttered => 3,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct PortalState {
    pub id: PortalId,
    pub place_a: PlaceId,
    pub place_b: PlaceId,
    pub name: &'static str,
    pub aperture: ApertureState,
    pub lock_tumblers: Option<BittingId>,
    pub locked: bool,
    pub band_when_open: BandAttenuation,
    pub band_when_closed: BandAttenuation,
    pub band_when_shuttered: BandAttenuation,
}

impl PortalState {
    /// Returns the frequency-band attenuation for the current `ApertureState`, elevating the
    /// ambient noise floor by `extra_rain_db.max(0.0)`.
    pub fn current_attenuation(&self, extra_rain_db: f32) -> BandAttenuation {
        let mut band = match self.aperture {
            ApertureState::Open => self.band_when_open,
            ApertureState::Closed => self.band_when_closed,
            ApertureState::Shuttered => self.band_when_shuttered,
        };
        band.ambient_noise_db += extra_rain_db.max(0.0);
        band
    }

    /// Optical transmittance across this portal (`1.0` open, `0.0` closed door, `0.12` shuttered slit).
    pub fn visual_transmittance(&self) -> f32 {
        match self.aperture {
            ApertureState::Open => 1.0,
            ApertureState::Closed => 0.0,
            ApertureState::Shuttered => 0.12,
        }
    }

    pub fn other_side(&self, from: PlaceId) -> Option<PlaceId> {
        if self.place_a == from {
            Some(self.place_b)
        } else if self.place_b == from {
            Some(self.place_a)
        } else {
            None
        }
    }

    pub fn connects(&self, a: PlaceId, b: PlaceId) -> bool {
        (self.place_a == a && self.place_b == b) || (self.place_a == b && self.place_b == a)
    }

    /// Purely physical lock toggle using a key's cut `BittingId` (never consults `Right`!).
    /// Returns `true` iff the lock bolts yielded and changed state.
    pub fn try_set_locked_with_key(&mut self, key_bitting: Option<BittingId>, target_locked: bool) -> bool {
        if self.aperture == ApertureState::Open && target_locked {
            return false;
        }
        match (self.lock_tumblers, key_bitting) {
            (Some(tumblers), Some(cut)) if tumblers == cut => {
                self.locked = target_locked;
                true
            }
            _ => false,
        }
    }

    /// Purely physical aperture transition (refuses opening when `locked == true`).
    pub fn try_set_aperture(&mut self, next: ApertureState) -> bool {
        if self.locked && next == ApertureState::Open {
            return false;
        }
        self.aperture = next;
        true
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.u32(self.id.0);
        h.u32(self.place_a.0);
        h.u32(self.place_b.0);
        h.field_str(self.name);
        h.u8(self.aperture.tag());
        match self.lock_tumblers {
            Some(b) => {
                h.u8(1);
                h.u32(b.0);
            }
            None => h.u8(0),
        }
        h.u8(u8::from(self.locked));
        self.band_when_open.hash_into(h);
        self.band_when_closed.hash_into(h);
        self.band_when_shuttered.hash_into(h);
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Custody {
    AtPlace(PlaceId),
    HeldBy(ResidentId),
    Inside(ThingId),
}

impl Custody {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            Custody::AtPlace(p) => {
                h.u8(1);
                h.u32(p.0);
            }
            Custody::HeldBy(r) => {
                h.u8(2);
                h.u32(r.0);
            }
            Custody::Inside(t) => {
                h.u8(3);
                h.u64(t.0);
            }
        }
    }
}

// ============================================================================
// Closed Physical Thing Facets (Zero Institutional Right Coupling)
// ============================================================================

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum InstrumentKind {
    Lantern,
    SealLoupe,
    EarHorn,
    LocksmithFile,
}

impl InstrumentKind {
    pub fn canonical_russian_kind(self) -> &'static str {
        match self {
            InstrumentKind::Lantern => "фонарь",
            InstrumentKind::SealLoupe => "лупа",
            InstrumentKind::EarHorn => "рожок",
            InstrumentKind::LocksmithFile => "напильник",
        }
    }

    fn tag(self) -> u8 {
        match self {
            InstrumentKind::Lantern => 1,
            InstrumentKind::SealLoupe => 2,
            InstrumentKind::EarHorn => 3,
            InstrumentKind::LocksmithFile => 4,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ImpressionSpec {
    SealMark(DieMarkId),
    KeyBitting(BittingId),
}

impl ImpressionSpec {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            ImpressionSpec::SealMark(d) => {
                h.u8(1);
                h.u32(d.0);
            }
            ImpressionSpec::KeyBitting(b) => {
                h.u8(2);
                h.u32(b.0);
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum SealFacet {
    Unsealed,
    Sealed { mark: DieMarkId, wax_units: u16 },
}

impl SealFacet {
    pub fn is_sealed(self) -> bool {
        matches!(self, SealFacet::Sealed { .. })
    }

    pub fn wax_units(self) -> u16 {
        match self {
            SealFacet::Unsealed => 0,
            SealFacet::Sealed { wax_units, .. } => wax_units,
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            SealFacet::Unsealed => h.u8(0),
            SealFacet::Sealed { mark, wax_units } => {
                h.u8(1);
                h.u32(mark.0);
                h.u16(*wax_units);
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ThingKind {
    Container {
        open: bool,
        lock_tumblers: Option<BittingId>,
        locked: bool,
        seal: SealFacet,
        cord_nicked: bool,
    },
    KeyMetal {
        bitting: Option<BittingId>,
    },
    SealDie {
        mark: DieMarkId,
    },
    WaxStock {
        units: u16,
    },
    WaxRemnant {
        impression: ImpressionSpec,
        units: u16,
        broken_seal: bool,
    },
    Document {
        inscription: &'static str,
    },
    SilverPouch {
        kopeks: u32,
    },
    Tool {
        instrument: InstrumentKind,
    },
}

impl ThingKind {
    pub fn conservation_class(&self) -> ConservationClass {
        match self {
            ThingKind::Document { .. } => ConservationClass::Copyable,
            ThingKind::Container { .. }
            | ThingKind::KeyMetal { .. }
            | ThingKind::SealDie { .. }
            | ThingKind::WaxStock { .. }
            | ThingKind::WaxRemnant { .. }
            | ThingKind::SilverPouch { .. }
            | ThingKind::Tool { .. } => ConservationClass::Conserved,
        }
    }

    pub fn wax_units(&self) -> u64 {
        match self {
            ThingKind::Container { seal, .. } => u64::from(seal.wax_units()),
            ThingKind::WaxStock { units } => u64::from(*units),
            ThingKind::WaxRemnant { units, .. } => u64::from(*units),
            _ => 0,
        }
    }

    pub fn silver_kopeks(&self) -> u64 {
        match self {
            ThingKind::SilverPouch { kopeks } => u64::from(*kopeks),
            _ => 0,
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            ThingKind::Container {
                open,
                lock_tumblers,
                locked,
                seal,
                cord_nicked,
            } => {
                h.u8(1);
                h.u8(u8::from(*open));
                match lock_tumblers {
                    Some(b) => {
                        h.u8(1);
                        h.u32(b.0);
                    }
                    None => h.u8(0),
                }
                h.u8(u8::from(*locked));
                seal.hash_into(h);
                h.u8(u8::from(*cord_nicked));
            }
            ThingKind::KeyMetal { bitting } => {
                h.u8(2);
                match bitting {
                    Some(b) => {
                        h.u8(1);
                        h.u32(b.0);
                    }
                    None => h.u8(0),
                }
            }
            ThingKind::SealDie { mark } => {
                h.u8(3);
                h.u32(mark.0);
            }
            ThingKind::WaxStock { units } => {
                h.u8(4);
                h.u16(*units);
            }
            ThingKind::WaxRemnant {
                impression,
                units,
                broken_seal,
            } => {
                h.u8(5);
                impression.hash_into(h);
                h.u16(*units);
                h.u8(u8::from(*broken_seal));
            }
            ThingKind::Document { inscription } => {
                h.u8(6);
                h.field_str(inscription);
            }
            ThingKind::SilverPouch { kopeks } => {
                h.u8(7);
                h.u32(*kopeks);
            }
            ThingKind::Tool { instrument } => {
                h.u8(8);
                h.u8(instrument.tag());
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ThingState {
    pub id: ThingId,
    /// Surface category matching `RussianLexicon` canonical object strings (e.g. `"сума"`, `"сундук"`,
    /// `"печать"`, `"ключ"`, `"воск"`, `"письмо"`, `"серебро"`, `"фонарь"`, `"лупа"`).
    pub apparent_kind: &'static str,
    pub custody: Custody,
    pub kind: ThingKind,
}

impl ThingState {
    pub fn wax_units(&self) -> u64 {
        self.kind.wax_units()
    }

    pub fn silver_kopeks(&self) -> u64 {
        self.kind.silver_kopeks()
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.u64(self.id.0);
        h.field_str(self.apparent_kind);
        self.custody.hash_into(h);
        self.kind.hash_into(h);
    }
}

// ============================================================================
// Purely Physical Conserved Transitions
// ============================================================================

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PhysicalFailure {
    InvalidTargetKind,
    InvalidInstrument,
    InsufficientWax { available: u16, requested: u16 },
    InsufficientSilver { available: u32, requested: u32 },
    ContainerOpenCannotSeal,
    ContainerAlreadySealed,
    ContainerNotSealed,
    ContainerSealedOrLocked,
    WrongKeyOrUnkeyedLock,
    BlankKeyHasNoBitting,
    KeyAlreadyCut,
    ImpressionHasNoBitting,
}

/// Separates an intact `SealFacet::Sealed` on `container`, setting `seal = Unsealed` and
/// `cord_nicked = true`, and returning the conserved `WaxRemnant { broken_seal: true }` with the
/// exact `wax_units` and `DieMarkId` from the broken seal.
pub fn break_container_seal(
    container: &mut ThingState,
    remnant_id: ThingId,
    remnant_custody: Custody,
) -> Result<ThingState, PhysicalFailure> {
    match &mut container.kind {
        ThingKind::Container {
            seal, cord_nicked, ..
        } => match *seal {
            SealFacet::Sealed { mark, wax_units } => {
                *seal = SealFacet::Unsealed;
                *cord_nicked = true;
                Ok(ThingState {
                    id: remnant_id,
                    apparent_kind: "воск",
                    custody: remnant_custody,
                    kind: ThingKind::WaxRemnant {
                        impression: ImpressionSpec::SealMark(mark),
                        units: wax_units,
                        broken_seal: true,
                    },
                })
            }
            SealFacet::Unsealed => Err(PhysicalFailure::ContainerNotSealed),
        },
        _ => Err(PhysicalFailure::InvalidTargetKind),
    }
}

/// Applies a wax seal to a closed, unsealed `Container` using `die` (`SealDie`) and deducting
/// `wax_units` from `wax_stock` (`WaxStock`). Note that any pre-existing `cord_nicked` scar from a
/// prior tampering event persists under the fresh seal!
pub fn apply_seal_from_wax(
    container: &mut ThingState,
    wax_stock: &mut ThingState,
    die: &ThingState,
    seal_wax_units: u16,
) -> Result<(), PhysicalFailure> {
    if seal_wax_units == 0 {
        return Err(PhysicalFailure::InsufficientWax {
            available: 0,
            requested: 0,
        });
    }
    let die_mark = match die.kind {
        ThingKind::SealDie { mark } => mark,
        _ => return Err(PhysicalFailure::InvalidInstrument),
    };
    let stock_units = match &mut wax_stock.kind {
        ThingKind::WaxStock { units } => units,
        _ => return Err(PhysicalFailure::InvalidTargetKind),
    };
    if *stock_units < seal_wax_units {
        return Err(PhysicalFailure::InsufficientWax {
            available: *stock_units,
            requested: seal_wax_units,
        });
    }
    match &mut container.kind {
        ThingKind::Container { open, seal, .. } => {
            if *open {
                return Err(PhysicalFailure::ContainerOpenCannotSeal);
            }
            if seal.is_sealed() {
                return Err(PhysicalFailure::ContainerAlreadySealed);
            }
            *stock_units -= seal_wax_units;
            *seal = SealFacet::Sealed {
                mark: die_mark,
                wax_units: seal_wax_units,
            };
            Ok(())
        }
        _ => Err(PhysicalFailure::InvalidTargetKind),
    }
}

/// Presses a cut key (`KeyMetal { bitting: Some(b) }`) into soft `WaxStock`, deducting
/// `impression_units` from `wax_stock` and producing a conserved `WaxRemnant` with
/// `ImpressionSpec::KeyBitting(b)` and `broken_seal: false`.
pub fn impress_key_into_wax(
    key: &ThingState,
    wax_stock: &mut ThingState,
    impression_units: u16,
    remnant_id: ThingId,
    remnant_custody: Custody,
) -> Result<ThingState, PhysicalFailure> {
    if impression_units == 0 {
        return Err(PhysicalFailure::InsufficientWax {
            available: 0,
            requested: 0,
        });
    }
    let bitting = match key.kind {
        ThingKind::KeyMetal { bitting: Some(b) } => b,
        ThingKind::KeyMetal { bitting: None } => return Err(PhysicalFailure::BlankKeyHasNoBitting),
        _ => return Err(PhysicalFailure::InvalidInstrument),
    };
    let stock_units = match &mut wax_stock.kind {
        ThingKind::WaxStock { units } => units,
        _ => return Err(PhysicalFailure::InvalidTargetKind),
    };
    if *stock_units < impression_units {
        return Err(PhysicalFailure::InsufficientWax {
            available: *stock_units,
            requested: impression_units,
        });
    }
    *stock_units -= impression_units;
    Ok(ThingState {
        id: remnant_id,
        apparent_kind: "воск",
        custody: remnant_custody,
        kind: ThingKind::WaxRemnant {
            impression: ImpressionSpec::KeyBitting(bitting),
            units: impression_units,
            broken_seal: false,
        },
    })
}

/// Cuts a blank key (`KeyMetal { bitting: None }`) using a `LocksmithFile` and a wax key impression
/// (`WaxRemnant { impression: KeyBitting(b), .. }`), conserving both the key and the wax remnant.
pub fn file_blank_key_from_wax_impression(
    blank_key: &mut ThingState,
    file_tool: &ThingState,
    wax_impression: &ThingState,
) -> Result<BittingId, PhysicalFailure> {
    match file_tool.kind {
        ThingKind::Tool {
            instrument: InstrumentKind::LocksmithFile,
        } => {}
        _ => return Err(PhysicalFailure::InvalidInstrument),
    }
    let target_bitting = match wax_impression.kind {
        ThingKind::WaxRemnant {
            impression: ImpressionSpec::KeyBitting(b),
            ..
        } => b,
        _ => return Err(PhysicalFailure::ImpressionHasNoBitting),
    };
    match &mut blank_key.kind {
        ThingKind::KeyMetal { bitting } => {
            if bitting.is_some() {
                return Err(PhysicalFailure::KeyAlreadyCut);
            }
            *bitting = Some(target_bitting);
            Ok(target_bitting)
        }
        _ => Err(PhysicalFailure::InvalidTargetKind),
    }
}

/// Purely physical lock operation on a `Container` using `key` (`KeyMetal`).
/// Never consults institutional `Right`s!
pub fn try_toggle_container_lock(
    container: &mut ThingState,
    key: &ThingState,
    target_locked: bool,
) -> Result<(), PhysicalFailure> {
    let key_bitting = match key.kind {
        ThingKind::KeyMetal { bitting: Some(b) } => b,
        ThingKind::KeyMetal { bitting: None } => return Err(PhysicalFailure::WrongKeyOrUnkeyedLock),
        _ => return Err(PhysicalFailure::InvalidInstrument),
    };
    match &mut container.kind {
        ThingKind::Container {
            open,
            lock_tumblers,
            locked,
            ..
        } => {
            if *open && target_locked {
                return Err(PhysicalFailure::ContainerSealedOrLocked);
            }
            if *lock_tumblers == Some(key_bitting) {
                *locked = target_locked;
                Ok(())
            } else {
                Err(PhysicalFailure::WrongKeyOrUnkeyedLock)
            }
        }
        _ => Err(PhysicalFailure::InvalidTargetKind),
    }
}

/// Purely physical open/close operation on a `Container` (refuses opening if locked or sealed!).
pub fn try_set_container_open(container: &mut ThingState, target_open: bool) -> Result<(), PhysicalFailure> {
    match &mut container.kind {
        ThingKind::Container {
            open, locked, seal, ..
        } => {
            if target_open && (*locked || seal.is_sealed()) {
                return Err(PhysicalFailure::ContainerSealedOrLocked);
            }
            *open = target_open;
            Ok(())
        }
        _ => Err(PhysicalFailure::InvalidTargetKind),
    }
}

/// Conserved silver transfer between two `SilverPouch` instances.
pub fn transfer_silver_kopeks(
    src_pouch: &mut ThingState,
    dst_pouch: &mut ThingState,
    amount: u32,
) -> Result<(), PhysicalFailure> {
    let src_k = match &mut src_pouch.kind {
        ThingKind::SilverPouch { kopeks } => kopeks,
        _ => return Err(PhysicalFailure::InvalidTargetKind),
    };
    if *src_k < amount {
        return Err(PhysicalFailure::InsufficientSilver {
            available: *src_k,
            requested: amount,
        });
    }
    let dst_k = match &mut dst_pouch.kind {
        ThingKind::SilverPouch { kopeks } => kopeks,
        _ => return Err(PhysicalFailure::InvalidTargetKind),
    };
    *src_k -= amount;
    *dst_k = dst_k.checked_add(amount).ok_or(PhysicalFailure::InvalidTargetKind)?;
    Ok(())
}

// ============================================================================
// Institutional Rights & Bilateral Deadline Obligations
// ============================================================================

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum RightScope {
    OfficialCustody(ThingId),
    StationOffice(PlaceId),
}

impl RightScope {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            RightScope::OfficialCustody(t) => {
                h.u8(1);
                h.u64(t.0);
            }
            RightScope::StationOffice(p) => {
                h.u8(2);
                h.u32(p.0);
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GrantMode {
    Transfer,
    IssueChild,
    RevokeChild(RightId),
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RightEntry {
    pub id: RightId,
    pub holder: ResidentId,
    pub scope: RightScope,
    pub parent: Option<RightId>,
    pub revocable: bool,
    pub active: bool,
}

impl RightEntry {
    pub fn hash_into(&self, h: &mut Hasher) {
        h.u64(self.id.0);
        h.u32(self.holder.0);
        self.scope.hash_into(h);
        match self.parent {
            Some(p) => {
                h.u8(1);
                h.u64(p.0);
            }
            None => h.u8(0),
        }
        h.u8(u8::from(self.revocable));
        h.u8(u8::from(self.active));
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ObligationSpec {
    CustodyAt {
        item: ThingId,
        target_place: PlaceId,
    },
    SealedIntact {
        item: ThingId,
        expected_mark: DieMarkId,
    },
    RightHeld {
        right: RightId,
        holder: ResidentId,
    },
}

impl ObligationSpec {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            ObligationSpec::CustodyAt { item, target_place } => {
                h.u8(1);
                h.u64(item.0);
                h.u32(target_place.0);
            }
            ObligationSpec::SealedIntact {
                item,
                expected_mark,
            } => {
                h.u8(2);
                h.u64(item.0);
                h.u32(expected_mark.0);
            }
            ObligationSpec::RightHeld { right, holder } => {
                h.u8(3);
                h.u64(right.0);
                h.u32(holder.0);
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ObligationStatus {
    Offered,
    Accepted,
    Refused,
    LapsedAtBell,
    FulfilledAtBell,
    DefaultedAtBell,
}

impl ObligationStatus {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            ObligationStatus::Refused
                | ObligationStatus::LapsedAtBell
                | ObligationStatus::FulfilledAtBell
                | ObligationStatus::DefaultedAtBell
        )
    }

    fn tag(self) -> u8 {
        match self {
            ObligationStatus::Offered => 1,
            ObligationStatus::Accepted => 2,
            ObligationStatus::Refused => 3,
            ObligationStatus::LapsedAtBell => 4,
            ObligationStatus::FulfilledAtBell => 5,
            ObligationStatus::DefaultedAtBell => 6,
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ObligationEntry {
    pub id: ObligationId,
    pub promisee: ResidentId,
    pub promisor: ResidentId,
    pub spec: ObligationSpec,
    pub deadline_bell: u64,
    pub status: ObligationStatus,
    /// Must be `true` for an `Accepted` obligation to resolve to `FulfilledAtBell` at the deadline
    /// bell, preventing an idle promisor from taking credit when an unrelated bystander moves the item.
    pub touched_by_promisor: bool,
    pub statute: Option<LawId>,
}

impl ObligationEntry {
    pub fn accept(&mut self, actor: ResidentId) -> bool {
        if self.status == ObligationStatus::Offered && actor == self.promisor {
            self.status = ObligationStatus::Accepted;
            true
        } else {
            false
        }
    }

    pub fn refuse(&mut self, actor: ResidentId) -> bool {
        if self.status == ObligationStatus::Offered && actor == self.promisor {
            self.status = ObligationStatus::Refused;
            true
        } else {
            false
        }
    }

    pub fn record_actor_touch(&mut self, actor: ResidentId) {
        if actor == self.promisor && matches!(self.status, ObligationStatus::Offered | ObligationStatus::Accepted) {
            self.touched_by_promisor = true;
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.u64(self.id.0);
        h.u32(self.promisee.0);
        h.u32(self.promisor.0);
        self.spec.hash_into(h);
        h.u64(self.deadline_bell);
        h.u8(self.status.tag());
        h.u8(u8::from(self.touched_by_promisor));
        match self.statute {
            Some(law) => {
                h.u8(1);
                h.u32(law.0);
            }
            None => h.u8(0),
        }
    }
}

// ============================================================================
// Versioned Ledger Store, Conservation Verifier, & Declared-Reads Snapshot
// ============================================================================

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum LedgerKey {
    ResidentPlace(ResidentId),
    Place(PlaceId),
    Portal(PortalId),
    Thing(ThingId),
    Right(RightId),
    Obligation(ObligationId),
    WeatherRainDb,
    BellCounter,
}

impl LedgerKey {
    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            LedgerKey::ResidentPlace(r) => {
                h.u8(1);
                h.u32(r.0);
            }
            LedgerKey::Place(p) => {
                h.u8(2);
                h.u32(p.0);
            }
            LedgerKey::Portal(p) => {
                h.u8(3);
                h.u32(p.0);
            }
            LedgerKey::Thing(t) => {
                h.u8(4);
                h.u64(t.0);
            }
            LedgerKey::Right(r) => {
                h.u8(5);
                h.u64(r.0);
            }
            LedgerKey::Obligation(o) => {
                h.u8(6);
                h.u64(o.0);
            }
            LedgerKey::WeatherRainDb => h.u8(7),
            LedgerKey::BellCounter => h.u8(8),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum LedgerValue {
    ResidentPlace(PlaceId),
    Place(PlaceState),
    Portal(PortalState),
    Thing(ThingState),
    Right(RightEntry),
    Obligation(ObligationEntry),
    WeatherRainDb(f32),
    BellCounter(u64),
}

impl LedgerValue {
    pub fn matches_key(&self, key: &LedgerKey) -> bool {
        match (key, self) {
            (LedgerKey::ResidentPlace(_), LedgerValue::ResidentPlace(_)) => true,
            (LedgerKey::Place(k), LedgerValue::Place(v)) => *k == v.id,
            (LedgerKey::Portal(k), LedgerValue::Portal(v)) => *k == v.id,
            (LedgerKey::Thing(k), LedgerValue::Thing(v)) => *k == v.id,
            (LedgerKey::Right(k), LedgerValue::Right(v)) => *k == v.id,
            (LedgerKey::Obligation(k), LedgerValue::Obligation(v)) => *k == v.id,
            (LedgerKey::WeatherRainDb, LedgerValue::WeatherRainDb(_)) => true,
            (LedgerKey::BellCounter, LedgerValue::BellCounter(_)) => true,
            _ => false,
        }
    }

    pub fn conservation_class(&self) -> Option<ConservationClass> {
        match self {
            LedgerValue::Thing(t) => Some(t.kind.conservation_class()),
            LedgerValue::Right(_) => Some(ConservationClass::Right),
            _ => None,
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        match self {
            LedgerValue::ResidentPlace(p) => {
                h.u8(1);
                h.u32(p.0);
            }
            LedgerValue::Place(pl) => {
                h.u8(2);
                pl.hash_into(h);
            }
            LedgerValue::Portal(po) => {
                h.u8(3);
                po.hash_into(h);
            }
            LedgerValue::Thing(th) => {
                h.u8(4);
                th.hash_into(h);
            }
            LedgerValue::Right(ri) => {
                h.u8(5);
                ri.hash_into(h);
            }
            LedgerValue::Obligation(ob) => {
                h.u8(6);
                ob.hash_into(h);
            }
            LedgerValue::WeatherRainDb(db) => {
                h.u8(7);
                h.f32_canon(*db);
            }
            LedgerValue::BellCounter(bell) => {
                h.u8(8);
                h.u64(*bell);
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct VersionedEntry {
    pub version: u64,
    pub last_writer: EventId,
    pub value: LedgerValue,
}

impl VersionedEntry {
    pub fn hash_into(&self, h: &mut Hasher) {
        h.u64(self.version);
        self.last_writer.hash_into(h);
        self.value.hash_into(h);
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum HardwareSignature {
    Container { lock_tumblers: Option<BittingId> },
    KeyMetal,
    SealDie(DieMarkId),
    Tool(InstrumentKind),
}

impl HardwareSignature {
    fn from_thing_kind(kind: &ThingKind) -> Option<Self> {
        match kind {
            ThingKind::Container { lock_tumblers, .. } => Some(HardwareSignature::Container {
                lock_tumblers: *lock_tumblers,
            }),
            ThingKind::KeyMetal { .. } => Some(HardwareSignature::KeyMetal),
            ThingKind::SealDie { mark } => Some(HardwareSignature::SealDie(*mark)),
            ThingKind::Tool { instrument } => Some(HardwareSignature::Tool(*instrument)),
            ThingKind::WaxStock { .. }
            | ThingKind::WaxRemnant { .. }
            | ThingKind::Document { .. }
            | ThingKind::SilverPouch { .. } => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConservationViolation {
    KeyValueMismatch(LedgerKey),
    WaxMismatch {
        expected_units: u64,
        actual_units: u64,
    },
    SilverMismatch {
        expected_kopeks: u64,
        actual_kopeks: u64,
    },
    MissingConservedHardware {
        id: ThingId,
        expected: HardwareSignature,
    },
    UnaccountedConservedHardware {
        id: ThingId,
        found: HardwareSignature,
    },
    TransmutedHardware {
        id: ThingId,
        expected: HardwareSignature,
        actual: HardwareSignature,
    },
    CustodyCycle(ThingId),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LedgerRefusal {
    UndeclaredRead(LedgerKey),
    KeyValueMismatch(LedgerKey),
    UnexpectedType(LedgerKey),
    StaleReadDependency {
        key: LedgerKey,
        expected_version: u64,
        actual_version: Option<u64>,
    },
    UnauthorizedRightOp(RightId),
    Conservation(ConservationViolation),
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct WorldLedger {
    entries: BTreeMap<LedgerKey, VersionedEntry>,
    expected_wax_units: u64,
    expected_silver_kopeks: u64,
    expected_hardware: BTreeMap<ThingId, HardwareSignature>,
}

impl WorldLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> &BTreeMap<LedgerKey, VersionedEntry> {
        &self.entries
    }

    pub fn get_untracked(&self, key: &LedgerKey) -> Option<&VersionedEntry> {
        self.entries.get(key)
    }

    pub fn resident_place(&self, id: ResidentId) -> Option<PlaceId> {
        match self.entries.get(&LedgerKey::ResidentPlace(id)) {
            Some(VersionedEntry { value: LedgerValue::ResidentPlace(p), .. }) => Some(*p),
            _ => None,
        }
    }

    pub fn place(&self, id: PlaceId) -> Option<&PlaceState> {
        match self.entries.get(&LedgerKey::Place(id)) {
            Some(VersionedEntry { value: LedgerValue::Place(p), .. }) => Some(p),
            _ => None,
        }
    }

    pub fn portal(&self, id: PortalId) -> Option<&PortalState> {
        match self.entries.get(&LedgerKey::Portal(id)) {
            Some(VersionedEntry { value: LedgerValue::Portal(p), .. }) => Some(p),
            _ => None,
        }
    }

    pub fn thing(&self, id: ThingId) -> Option<&ThingState> {
        match self.entries.get(&LedgerKey::Thing(id)) {
            Some(VersionedEntry { value: LedgerValue::Thing(t), .. }) => Some(t),
            _ => None,
        }
    }

    pub fn rain_noise_db(&self) -> f32 {
        match self.entries.get(&LedgerKey::WeatherRainDb) {
            Some(VersionedEntry { value: LedgerValue::WeatherRainDb(db), .. }) => *db,
            _ => 0.0,
        }
    }

    pub fn expected_wax_units(&self) -> u64 {
        self.expected_wax_units
    }

    pub fn expected_silver_kopeks(&self) -> u64 {
        self.expected_silver_kopeks
    }

    /// Inserts or replaces a genesis entry (`version = 1`) and updates the ledger's conserved
    /// wax, silver, and hardware baseline accordingly.
    pub fn insert_genesis(
        &mut self,
        key: LedgerKey,
        value: LedgerValue,
        genesis_event: EventId,
    ) -> Result<(), LedgerRefusal> {
        if !value.matches_key(&key) {
            return Err(LedgerRefusal::KeyValueMismatch(key));
        }
        self.entries.insert(
            key,
            VersionedEntry {
                version: 1,
                last_writer: genesis_event,
                value,
            },
        );
        self.recompute_conservation_baseline();
        self.verify_conservation().map_err(LedgerRefusal::Conservation)
    }

    fn recompute_conservation_baseline(&mut self) {
        let mut wax = 0u64;
        let mut silver = 0u64;
        let mut hw = BTreeMap::new();
        for entry in self.entries.values() {
            if let LedgerValue::Thing(th) = &entry.value {
                wax += th.wax_units();
                silver += th.silver_kopeks();
                if let Some(sig) = HardwareSignature::from_thing_kind(&th.kind) {
                    hw.insert(th.id, sig);
                }
            }
        }
        self.expected_wax_units = wax;
        self.expected_silver_kopeks = silver;
        self.expected_hardware = hw;
    }

    /// Constructs a Declared-Reads `ReadSnapshot` restricted strictly to `declared_reads`.
    pub fn read_snapshot(&self, declared_reads: BTreeSet<LedgerKey>) -> ReadSnapshot<'_> {
        ReadSnapshot::new(self, declared_reads)
    }

    /// Computes total wax units currently present across all `WaxStock`, intact `SealFacet::Sealed`,
    /// and `WaxRemnant` entries.
    pub fn current_wax_units(&self) -> u64 {
        self.entries
            .values()
            .filter_map(|e| match &e.value {
                LedgerValue::Thing(t) => Some(t.wax_units()),
                _ => None,
            })
            .sum()
    }

    /// Computes total silver kopeks currently present across all `SilverPouch` entries.
    pub fn current_silver_kopeks(&self) -> u64 {
        self.entries
            .values()
            .filter_map(|e| match &e.value {
                LedgerValue::Thing(t) => Some(t.silver_kopeks()),
                _ => None,
            })
            .sum()
    }

    /// Verifies all conservation laws, key/value invariants, and custody acyclicity.
    pub fn verify_conservation(&self) -> Result<(), ConservationViolation> {
        let mut actual_wax = 0u64;
        let mut actual_silver = 0u64;
        let mut seen_hw: BTreeMap<ThingId, HardwareSignature> = BTreeMap::new();

        for (key, entry) in &self.entries {
            if !entry.value.matches_key(key) {
                return Err(ConservationViolation::KeyValueMismatch(*key));
            }
            if let LedgerValue::Thing(th) = &entry.value {
                actual_wax += th.wax_units();
                actual_silver += th.silver_kopeks();
                if let Some(sig) = HardwareSignature::from_thing_kind(&th.kind) {
                    seen_hw.insert(th.id, sig);
                }
                if self.has_custody_cycle(th.id) {
                    return Err(ConservationViolation::CustodyCycle(th.id));
                }
            }
        }

        if actual_wax != self.expected_wax_units {
            return Err(ConservationViolation::WaxMismatch {
                expected_units: self.expected_wax_units,
                actual_units: actual_wax,
            });
        }
        if actual_silver != self.expected_silver_kopeks {
            return Err(ConservationViolation::SilverMismatch {
                expected_kopeks: self.expected_silver_kopeks,
                actual_kopeks: actual_silver,
            });
        }

        for (&id, &expected_sig) in &self.expected_hardware {
            match seen_hw.get(&id) {
                None => {
                    return Err(ConservationViolation::MissingConservedHardware {
                        id,
                        expected: expected_sig,
                    });
                }
                Some(&actual_sig) if actual_sig != expected_sig => {
                    return Err(ConservationViolation::TransmutedHardware {
                        id,
                        expected: expected_sig,
                        actual: actual_sig,
                    });
                }
                Some(_) => {}
            }
        }
        for (&id, &found_sig) in &seen_hw {
            if !self.expected_hardware.contains_key(&id) {
                return Err(ConservationViolation::UnaccountedConservedHardware {
                    id,
                    found: found_sig,
                });
            }
        }

        Ok(())
    }

    fn has_custody_cycle(&self, start: ThingId) -> bool {
        let mut cur = start;
        let mut hops = 0usize;
        let max_hops = self.entries.len() + 1;
        while let Some(VersionedEntry {
            value: LedgerValue::Thing(th),
            ..
        }) = self.entries.get(&LedgerKey::Thing(cur))
        {
            match th.custody {
                Custody::Inside(parent) => {
                    if parent == start {
                        return true;
                    }
                    cur = parent;
                    hops += 1;
                    if hops > max_hops {
                        return true;
                    }
                }
                Custody::AtPlace(_) | Custody::HeldBy(_) => return false,
            }
        }
        false
    }

    /// Resolves the physical station `PlaceId` of `item` across `AtPlace`, `HeldBy` (via
    /// `ResidentPlace`), and nested `Inside(container)` chains.
    pub fn effective_thing_place(&self, item: ThingId) -> Option<PlaceId> {
        let mut cur = item;
        let mut hops = 0usize;
        let max_hops = self.entries.len() + 1;
        while let Some(VersionedEntry {
            value: LedgerValue::Thing(th),
            ..
        }) = self.entries.get(&LedgerKey::Thing(cur))
        {
            match th.custody {
                Custody::AtPlace(p) => return Some(p),
                Custody::HeldBy(r) => {
                    return match self.entries.get(&LedgerKey::ResidentPlace(r)) {
                        Some(VersionedEntry {
                            value: LedgerValue::ResidentPlace(p),
                            ..
                        }) => Some(*p),
                        _ => None,
                    };
                }
                Custody::Inside(parent) => {
                    cur = parent;
                    hops += 1;
                    if hops > max_hops {
                        return None;
                    }
                }
            }
        }
        None
    }

    /// Applies an atomic batch of non-genesis `Alter` writes attributed to `writer`, verifying
    /// optional optimistic read-version dependencies and enforcing conservation atomically
    /// (on any violation, `self` remains completely unchanged).
    pub fn apply_alter(
        &mut self,
        writer: EventId,
        expected_deps: &[(LedgerKey, u64, EventId)],
        writes: Vec<(LedgerKey, LedgerValue)>,
    ) -> Result<(), LedgerRefusal> {
        for (dep_key, expected_ver, expected_writer) in expected_deps {
            match self.entries.get(dep_key) {
                Some(entry) if entry.version == *expected_ver && entry.last_writer == *expected_writer => {}
                other => {
                    return Err(LedgerRefusal::StaleReadDependency {
                        key: *dep_key,
                        expected_version: *expected_ver,
                        actual_version: other.map(|e| e.version),
                    });
                }
            }
        }

        for (k, v) in &writes {
            if !v.matches_key(k) {
                return Err(LedgerRefusal::KeyValueMismatch(*k));
            }
        }

        let mut candidate = self.clone();
        for (k, v) in writes {
            let next_ver = candidate
                .entries
                .get(&k)
                .map_or(1, |prev| prev.version.saturating_add(1));
            candidate.entries.insert(
                k,
                VersionedEntry {
                    version: next_ver,
                    last_writer: writer,
                    value: v,
                },
            );
        }

        candidate
            .verify_conservation()
            .map_err(LedgerRefusal::Conservation)?;
        *self = candidate;
        Ok(())
    }

    /// Executes an institutional `GrantMode` transition (`Transfer`, `IssueChild`, `RevokeChild`)
    /// by `actor` using `authority_right_id`.
    pub fn apply_right_grant(
        &mut self,
        writer: EventId,
        actor: ResidentId,
        authority_right_id: RightId,
        mode: GrantMode,
        new_holder_or_child: Option<(RightId, ResidentId, bool)>,
    ) -> Result<(), LedgerRefusal> {
        let auth = match self.entries.get(&LedgerKey::Right(authority_right_id)) {
            Some(VersionedEntry {
                value: LedgerValue::Right(r),
                ..
            }) if r.active && r.holder == actor => r.clone(),
            _ => return Err(LedgerRefusal::UnauthorizedRightOp(authority_right_id)),
        };

        let mut writes = Vec::new();
        match mode {
            GrantMode::Transfer => {
                let (_, target_holder, _) =
                    new_holder_or_child.ok_or(LedgerRefusal::UnauthorizedRightOp(authority_right_id))?;
                let mut updated = auth;
                updated.holder = target_holder;
                writes.push((LedgerKey::Right(authority_right_id), LedgerValue::Right(updated)));
            }
            GrantMode::IssueChild => {
                let (child_id, grantee, revocable) =
                    new_holder_or_child.ok_or(LedgerRefusal::UnauthorizedRightOp(authority_right_id))?;
                if self.entries.contains_key(&LedgerKey::Right(child_id)) {
                    return Err(LedgerRefusal::UnauthorizedRightOp(child_id));
                }
                let child = RightEntry {
                    id: child_id,
                    holder: grantee,
                    scope: auth.scope,
                    parent: Some(auth.id),
                    revocable,
                    active: true,
                };
                writes.push((LedgerKey::Right(child_id), LedgerValue::Right(child)));
            }
            GrantMode::RevokeChild(child_id) => {
                let child = match self.entries.get(&LedgerKey::Right(child_id)) {
                    Some(VersionedEntry {
                        value: LedgerValue::Right(c),
                        ..
                    }) if c.parent == Some(auth.id) && c.revocable && c.active => c.clone(),
                    _ => return Err(LedgerRefusal::UnauthorizedRightOp(child_id)),
                };
                let mut to_revoke = vec![child.id];
                let mut idx = 0usize;
                while idx < to_revoke.len() {
                    let cur_parent = to_revoke[idx];
                    for entry in self.entries.values() {
                        if let LedgerValue::Right(r) = &entry.value {
                            if r.active && r.parent == Some(cur_parent) && !to_revoke.contains(&r.id) {
                                to_revoke.push(r.id);
                            }
                        }
                    }
                    idx += 1;
                }
                for rid in to_revoke {
                    if let Some(VersionedEntry {
                        value: LedgerValue::Right(r),
                        ..
                    }) = self.entries.get(&LedgerKey::Right(rid))
                    {
                        let mut deactivated = r.clone();
                        deactivated.active = false;
                        writes.push((LedgerKey::Right(rid), LedgerValue::Right(deactivated)));
                    }
                }
            }
        }

        self.apply_alter(writer, &[], writes)
    }

    /// Advances the church `BellCounter` to `new_bell` and evaluates every obligation whose
    /// `deadline_bell == new_bell` **exactly once** at that bell:
    /// - `Offered` -> `LapsedAtBell`
    /// - `Accepted` -> `FulfilledAtBell` iff `touched_by_promisor == true` AND `spec` holds in the
    ///   ledger at this exact bell; otherwise `DefaultedAtBell`.
    /// Terminal statuses (`Refused`, `LapsedAtBell`, `FulfilledAtBell`, `DefaultedAtBell`) never
    /// change at subsequent bells even if items are moved back later.
    pub fn strike_bell_and_evaluate_obligations(
        &mut self,
        writer: EventId,
        new_bell: u64,
    ) -> Result<Vec<(ObligationId, ObligationStatus)>, LedgerRefusal> {
        let mut writes: Vec<(LedgerKey, LedgerValue)> =
            vec![(LedgerKey::BellCounter, LedgerValue::BellCounter(new_bell))];
        let mut resolved = Vec::new();

        let due_obligations: Vec<ObligationEntry> = self
            .entries
            .values()
            .filter_map(|e| match &e.value {
                LedgerValue::Obligation(ob) if ob.deadline_bell == new_bell && !ob.status.is_terminal() => {
                    Some(ob.clone())
                }
                _ => None,
            })
            .collect();

        for mut ob in due_obligations {
            let next_status = match ob.status {
                ObligationStatus::Offered => ObligationStatus::LapsedAtBell,
                ObligationStatus::Accepted => {
                    if ob.touched_by_promisor && self.obligation_spec_satisfied_now(&ob.spec) {
                        ObligationStatus::FulfilledAtBell
                    } else {
                        ObligationStatus::DefaultedAtBell
                    }
                }
                terminal => terminal,
            };
            ob.status = next_status;
            resolved.push((ob.id, next_status));
            writes.push((LedgerKey::Obligation(ob.id), LedgerValue::Obligation(ob)));
        }

        self.apply_alter(writer, &[], writes)?;
        Ok(resolved)
    }

    pub fn obligation_spec_satisfied_now(&self, spec: &ObligationSpec) -> bool {
        match spec {
            ObligationSpec::CustodyAt { item, target_place } => {
                self.effective_thing_place(*item) == Some(*target_place)
            }
            ObligationSpec::SealedIntact {
                item,
                expected_mark,
            } => match self.entries.get(&LedgerKey::Thing(*item)) {
                Some(VersionedEntry {
                    value: LedgerValue::Thing(th),
                    ..
                }) => matches!(
                    th.kind,
                    ThingKind::Container {
                        seal: SealFacet::Sealed { mark, .. },
                        cord_nicked: false,
                        ..
                    } if mark == *expected_mark
                ),
                _ => false,
            },
            ObligationSpec::RightHeld { right, holder } => {
                match self.entries.get(&LedgerKey::Right(*right)) {
                    Some(VersionedEntry {
                        value: LedgerValue::Right(r),
                        ..
                    }) => r.active && r.holder == *holder,
                    _ => false,
                }
            }
        }
    }

    /// Canonical content digest of the entire versioned world store.
    pub fn state_digest(&self) -> Digest32 {
        let mut h = Hasher::with_domain("gorodok.ledger.state/v1");
        h.u64(self.entries.len() as u64);
        for (k, v) in &self.entries {
            k.hash_into(&mut h);
            v.hash_into(&mut h);
        }
        h.u64(self.expected_wax_units);
        h.u64(self.expected_silver_kopeks);
        h.finish()
    }
}

/// Enforces the **Declared-Reads Law**: every ledger lookup during action resolution or
/// perception sampling must be pre-declared in `declared_reads`, recording `actual_reads` and
/// `(LedgerKey, version, last_writer)` dependencies for `CausalEvent.parents`.
pub struct ReadSnapshot<'a> {
    ledger: &'a WorldLedger,
    declared_reads: BTreeSet<LedgerKey>,
    actual_reads: BTreeSet<LedgerKey>,
    dependencies: BTreeMap<LedgerKey, (u64, EventId)>,
}

impl<'a> ReadSnapshot<'a> {
    pub fn new(ledger: &'a WorldLedger, declared_reads: BTreeSet<LedgerKey>) -> Self {
        Self {
            ledger,
            declared_reads,
            actual_reads: BTreeSet::new(),
            dependencies: BTreeMap::new(),
        }
    }

    pub fn get(&mut self, key: &LedgerKey) -> Result<Option<&'a VersionedEntry>, LedgerRefusal> {
        if !self.declared_reads.contains(key) {
            return Err(LedgerRefusal::UndeclaredRead(*key));
        }
        self.actual_reads.insert(*key);
        let found = self.ledger.entries.get(key);
        if let Some(entry) = found {
            self.dependencies
                .insert(*key, (entry.version, entry.last_writer));
        }
        Ok(found)
    }

    pub fn get_place(&mut self, id: PlaceId) -> Result<Option<&'a PlaceState>, LedgerRefusal> {
        let key = LedgerKey::Place(id);
        match self.get(&key)? {
            None => Ok(None),
            Some(VersionedEntry {
                value: LedgerValue::Place(p),
                ..
            }) => Ok(Some(p)),
            Some(_) => Err(LedgerRefusal::UnexpectedType(key)),
        }
    }

    pub fn get_portal(&mut self, id: PortalId) -> Result<Option<&'a PortalState>, LedgerRefusal> {
        let key = LedgerKey::Portal(id);
        match self.get(&key)? {
            None => Ok(None),
            Some(VersionedEntry {
                value: LedgerValue::Portal(p),
                ..
            }) => Ok(Some(p)),
            Some(_) => Err(LedgerRefusal::UnexpectedType(key)),
        }
    }

    pub fn get_thing(&mut self, id: ThingId) -> Result<Option<&'a ThingState>, LedgerRefusal> {
        let key = LedgerKey::Thing(id);
        match self.get(&key)? {
            None => Ok(None),
            Some(VersionedEntry {
                value: LedgerValue::Thing(t),
                ..
            }) => Ok(Some(t)),
            Some(_) => Err(LedgerRefusal::UnexpectedType(key)),
        }
    }

    pub fn get_resident_place(&mut self, id: ResidentId) -> Result<Option<PlaceId>, LedgerRefusal> {
        let key = LedgerKey::ResidentPlace(id);
        match self.get(&key)? {
            None => Ok(None),
            Some(VersionedEntry {
                value: LedgerValue::ResidentPlace(p),
                ..
            }) => Ok(Some(*p)),
            Some(_) => Err(LedgerRefusal::UnexpectedType(key)),
        }
    }

    pub fn get_right(&mut self, id: RightId) -> Result<Option<&'a RightEntry>, LedgerRefusal> {
        let key = LedgerKey::Right(id);
        match self.get(&key)? {
            None => Ok(None),
            Some(VersionedEntry {
                value: LedgerValue::Right(r),
                ..
            }) => Ok(Some(r)),
            Some(_) => Err(LedgerRefusal::UnexpectedType(key)),
        }
    }

    pub fn get_obligation(
        &mut self,
        id: ObligationId,
    ) -> Result<Option<&'a ObligationEntry>, LedgerRefusal> {
        let key = LedgerKey::Obligation(id);
        match self.get(&key)? {
            None => Ok(None),
            Some(VersionedEntry {
                value: LedgerValue::Obligation(o),
                ..
            }) => Ok(Some(o)),
            Some(_) => Err(LedgerRefusal::UnexpectedType(key)),
        }
    }

    pub fn declared_reads(&self) -> &BTreeSet<LedgerKey> {
        &self.declared_reads
    }

    pub fn actual_reads(&self) -> &BTreeSet<LedgerKey> {
        &self.actual_reads
    }

    /// Exact `(LedgerKey, version, writer_event_id)` triples read during this snapshot.
    pub fn dependencies(&self) -> Vec<(LedgerKey, u64, EventId)> {
        self.dependencies
            .iter()
            .map(|(&k, &(ver, ev))| (k, ver, ev))
            .collect()
    }

    /// Sorted, deduplicated causal parent `EventId`s read during this snapshot.
    pub fn causal_parents(&self) -> Vec<EventId> {
        let mut set = BTreeSet::new();
        for &(_, ev) in self.dependencies.values() {
            set.insert(ev);
        }
        set.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::digest_bytes;

    fn sample_event(tag: &[u8]) -> EventId {
        EventId(digest_bytes(tag))
    }

    fn build_station_genesis() -> WorldLedger {
        let mut ledger = WorldLedger::new();
        let gen = sample_event(b"genesis");

        let kontora = PlaceState {
            id: PlaceId(1),
            name: "Почтовая контора",
            archetype: "контора",
            indoor: true,
            base_light: 0.40,
            ambient_noise_db: 28.0,
            sky_visible: true,
        };
        let dvor = PlaceState {
            id: PlaceId(2),
            name: "Постоялый двор",
            archetype: "двор",
            indoor: false,
            base_light: 0.15,
            ambient_noise_db: 34.0,
            sky_visible: true,
        };
        let shutter = PortalState {
            id: PortalId(10),
            place_a: PlaceId(1),
            place_b: PlaceId(2),
            name: "Оконный ставень конторы",
            aperture: ApertureState::Shuttered,
            lock_tumblers: Some(BittingId(77)),
            locked: true,
            band_when_open: BandAttenuation::OPEN_QUIET_ROOM,
            band_when_closed: BandAttenuation::closed_timber_door(30.0),
            band_when_shuttered: BandAttenuation::latched_shutter(0.0),
        };

        ledger
            .insert_genesis(LedgerKey::Place(PlaceId(1)), LedgerValue::Place(kontora), gen)
            .unwrap();
        ledger
            .insert_genesis(LedgerKey::Place(PlaceId(2)), LedgerValue::Place(dvor), gen)
            .unwrap();
        ledger
            .insert_genesis(
                LedgerKey::Portal(PortalId(10)),
                LedgerValue::Portal(shutter),
                gen,
            )
            .unwrap();

        // Mailbag sealed with 12 units of crown wax + 38 units of loose wax stock = 50 total wax.
        let bag = ThingState {
            id: ThingId(100),
            apparent_kind: "сума",
            custody: Custody::AtPlace(PlaceId(2)),
            kind: ThingKind::Container {
                open: false,
                lock_tumblers: Some(BittingId(77)),
                locked: true,
                seal: SealFacet::Sealed {
                    mark: DieMarkId(9),
                    wax_units: 12,
                },
                cord_nicked: false,
            },
        };
        let wax = ThingState {
            id: ThingId(101),
            apparent_kind: "воск",
            custody: Custody::AtPlace(PlaceId(1)),
            kind: ThingKind::WaxStock { units: 38 },
        };
        let cut_key = ThingState {
            id: ThingId(102),
            apparent_kind: "ключ",
            custody: Custody::HeldBy(ResidentId(1)),
            kind: ThingKind::KeyMetal {
                bitting: Some(BittingId(77)),
            },
        };
        let blank_key = ThingState {
            id: ThingId(103),
            apparent_kind: "ключ",
            custody: Custody::HeldBy(ResidentId(2)),
            kind: ThingKind::KeyMetal { bitting: None },
        };
        let die = ThingState {
            id: ThingId(104),
            apparent_kind: "печать",
            custody: Custody::AtPlace(PlaceId(1)),
            kind: ThingKind::SealDie { mark: DieMarkId(9) },
        };
        let file_tool = ThingState {
            id: ThingId(105),
            apparent_kind: "напильник",
            custody: Custody::HeldBy(ResidentId(2)),
            kind: ThingKind::Tool {
                instrument: InstrumentKind::LocksmithFile,
            },
        };
        let pouch_a = ThingState {
            id: ThingId(106),
            apparent_kind: "серебро",
            custody: Custody::HeldBy(ResidentId(1)),
            kind: ThingKind::SilverPouch { kopeks: 140 },
        };
        let pouch_b = ThingState {
            id: ThingId(107),
            apparent_kind: "серебро",
            custody: Custody::HeldBy(ResidentId(2)),
            kind: ThingKind::SilverPouch { kopeks: 60 },
        };

        for th in [bag, wax, cut_key, blank_key, die, file_tool, pouch_a, pouch_b] {
            ledger
                .insert_genesis(LedgerKey::Thing(th.id), LedgerValue::Thing(th), gen)
                .unwrap();
        }

        // ResidentId(1) holds institutional custody right, yet ResidentId(2) has no rights!
        let right = RightEntry {
            id: RightId(500),
            holder: ResidentId(1),
            scope: RightScope::OfficialCustody(ThingId(100)),
            parent: None,
            revocable: true,
            active: true,
        };
        ledger
            .insert_genesis(LedgerKey::Right(RightId(500)), LedgerValue::Right(right), gen)
            .unwrap();
        ledger
            .insert_genesis(LedgerKey::BellCounter, LedgerValue::BellCounter(0), gen)
            .unwrap();
        ledger
            .insert_genesis(LedgerKey::WeatherRainDb, LedgerValue::WeatherRainDb(0.0), gen)
            .unwrap();

        ledger
    }

    #[test]
    fn wax_seal_break_re_seal_key_impression_and_silver_preserve_conservation() {
        let mut ledger = build_station_genesis();
        assert_eq!(ledger.expected_wax_units(), 50);
        assert_eq!(ledger.expected_silver_kopeks(), 200);
        assert_eq!(ledger.verify_conservation(), Ok(()));

        // 1. Attempting to vanish an intact seal without creating a broken WaxRemnant MUST fail!
        let mut bad_bag = match &ledger.entries()[&LedgerKey::Thing(ThingId(100))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        if let ThingKind::Container { seal, .. } = &mut bad_bag.kind {
            *seal = SealFacet::Unsealed;
        }
        let err = ledger.apply_alter(
            sample_event(b"bad_vanish"),
            &[],
            vec![(LedgerKey::Thing(ThingId(100)), LedgerValue::Thing(bad_bag))],
        );
        assert_eq!(
            err,
            Err(LedgerRefusal::Conservation(ConservationViolation::WaxMismatch {
                expected_units: 50,
                actual_units: 38,
            }))
        );

        // 2. Properly separating the intact seal marks `cord_nicked = true` and yields a conserved
        //    12-unit `WaxRemnant { broken_seal: true }`.
        let mut bag = match &ledger.entries()[&LedgerKey::Thing(ThingId(100))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        let broken_remnant =
            break_container_seal(&mut bag, ThingId(201), Custody::AtPlace(PlaceId(2))).unwrap();
        assert!(matches!(
            broken_remnant.kind,
            ThingKind::WaxRemnant {
                impression: ImpressionSpec::SealMark(DieMarkId(9)),
                units: 12,
                broken_seal: true,
            }
        ));
        ledger
            .apply_alter(
                sample_event(b"break_seal"),
                &[],
                vec![
                    (LedgerKey::Thing(ThingId(100)), LedgerValue::Thing(bag.clone())),
                    (
                        LedgerKey::Thing(ThingId(201)),
                        LedgerValue::Thing(broken_remnant),
                    ),
                ],
            )
            .unwrap();
        assert_eq!(ledger.current_wax_units(), 50);

        // 3. Pressing the cut key into soft wax consumes 4 units of WaxStock into a KeyBitting
        //    remnant (`broken_seal: false`), then filing the blank key unlocks the bag purely by
        //    physical `BittingId(77)` regardless of `RightEntry` holder!
        let cut_key = match &ledger.entries()[&LedgerKey::Thing(ThingId(102))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        let mut wax_stock = match &ledger.entries()[&LedgerKey::Thing(ThingId(101))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        let mut blank_key = match &ledger.entries()[&LedgerKey::Thing(ThingId(103))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        let file_tool = match &ledger.entries()[&LedgerKey::Thing(ThingId(105))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        let die = match &ledger.entries()[&LedgerKey::Thing(ThingId(104))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };

        let key_wax = impress_key_into_wax(
            &cut_key,
            &mut wax_stock,
            4,
            ThingId(202),
            Custody::HeldBy(ResidentId(2)),
        )
        .unwrap();
        assert!(matches!(
            key_wax.kind,
            ThingKind::WaxRemnant {
                impression: ImpressionSpec::KeyBitting(BittingId(77)),
                units: 4,
                broken_seal: false,
            }
        ));

        let filed_bitting =
            file_blank_key_from_wax_impression(&mut blank_key, &file_tool, &key_wax).unwrap();
        assert_eq!(filed_bitting, BittingId(77));

        // ResidentId(2)'s filed duplicate key physically unlocks and opens the bag!
        try_toggle_container_lock(&mut bag, &blank_key, false).unwrap();
        try_set_container_open(&mut bag, true).unwrap();
        try_set_container_open(&mut bag, false).unwrap();
        try_toggle_container_lock(&mut bag, &blank_key, true).unwrap();

        // Re-sealing with 10 units from WaxStock leaves `cord_nicked == true` intact!
        apply_seal_from_wax(&mut bag, &mut wax_stock, &die, 10).unwrap();
        if let ThingKind::Container {
            cord_nicked, seal, ..
        } = bag.kind
        {
            assert!(cord_nicked, "prior cord nick must persist under fresh wax");
            assert_eq!(
                seal,
                SealFacet::Sealed {
                    mark: DieMarkId(9),
                    wax_units: 10
                }
            );
        } else {
            panic!("expected container");
        }

        // Copyable orthographic Document inscription can be added without violating conservation,
        // and silver kopek transfer preserves 200 kopeks!
        let copy_doc = ThingState {
            id: ThingId(203),
            apparent_kind: "письмо",
            custody: Custody::HeldBy(ResidentId(2)),
            kind: ThingKind::Document {
                inscription: "Секретный пакет в уезд",
            },
        };
        let mut pouch_a = match &ledger.entries()[&LedgerKey::Thing(ThingId(106))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        let mut pouch_b = match &ledger.entries()[&LedgerKey::Thing(ThingId(107))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        transfer_silver_kopeks(&mut pouch_a, &mut pouch_b, 35).unwrap();

        ledger
            .apply_alter(
                sample_event(b"tamper_and_re_seal"),
                &[],
                vec![
                    (LedgerKey::Thing(ThingId(100)), LedgerValue::Thing(bag)),
                    (LedgerKey::Thing(ThingId(101)), LedgerValue::Thing(wax_stock)),
                    (LedgerKey::Thing(ThingId(103)), LedgerValue::Thing(blank_key)),
                    (LedgerKey::Thing(ThingId(202)), LedgerValue::Thing(key_wax)),
                    (LedgerKey::Thing(ThingId(203)), LedgerValue::Thing(copy_doc)),
                    (LedgerKey::Thing(ThingId(106)), LedgerValue::Thing(pouch_a)),
                    (LedgerKey::Thing(ThingId(107)), LedgerValue::Thing(pouch_b)),
                ],
            )
            .unwrap();

        // 24 (WaxStock) + 10 (new seal) + 12 (broken seal remnant) + 4 (key impression) == 50!
        assert_eq!(ledger.current_wax_units(), 50);
        assert_eq!(ledger.current_silver_kopeks(), 200);
        assert_eq!(ledger.verify_conservation(), Ok(()));
    }

    #[test]
    fn declared_reads_snapshot_refuses_undeclared_keys_and_tracks_exact_parents() {
        let mut ledger = build_station_genesis();
        let ev_rain = sample_event(b"rain_squall");
        ledger
            .apply_alter(
                ev_rain,
                &[],
                vec![(LedgerKey::WeatherRainDb, LedgerValue::WeatherRainDb(14.0))],
            )
            .unwrap();

        let declared: BTreeSet<LedgerKey> = [
            LedgerKey::Place(PlaceId(1)),
            LedgerKey::Portal(PortalId(10)),
            LedgerKey::WeatherRainDb,
        ]
        .into_iter()
        .collect();

        let mut snap = ledger.read_snapshot(declared);
        let portal = snap.get_portal(PortalId(10)).unwrap().unwrap();
        assert_eq!(portal.visual_transmittance(), 0.12);

        let rain = match snap.get(&LedgerKey::WeatherRainDb).unwrap().unwrap().value {
            LedgerValue::WeatherRainDb(db) => db,
            _ => unreachable!(),
        };
        let band = portal.current_attenuation(rain);
        assert!((band.ambient_noise_db - 44.0).abs() < 1e-4);

        // Reading an undeclared Thing key MUST fail with `UndeclaredRead` and leave `actual_reads` clean!
        let undeclared_key = LedgerKey::Thing(ThingId(100));
        assert_eq!(
            snap.get(&undeclared_key),
            Err(LedgerRefusal::UndeclaredRead(undeclared_key))
        );
        assert!(!snap.actual_reads().contains(&undeclared_key));
        assert_eq!(snap.actual_reads().len(), 2);

        let deps = snap.dependencies();
        assert_eq!(deps.len(), 2);
        let parents = snap.causal_parents();
        assert_eq!(parents.len(), 2);
        assert!(parents.contains(&ev_rain));
    }

    #[test]
    fn obligations_require_promisor_touch_and_evaluate_once_at_deadline_bell() {
        let mut ledger = build_station_genesis();
        let gen = sample_event(b"obl_setup");

        // Case 1: Bystander moves bag to Kontora (PlaceId(1)), promisor never touched it -> DefaultedAtBell!
        let obl_bystander = ObligationEntry {
            id: ObligationId(1),
            promisee: ResidentId(1),
            promisor: ResidentId(3),
            spec: ObligationSpec::CustodyAt {
                item: ThingId(100),
                target_place: PlaceId(1),
            },
            deadline_bell: 2,
            status: ObligationStatus::Accepted,
            touched_by_promisor: false,
            statute: Some(LawId(1)),
        };

        // Case 2: Unaccepted offer -> LapsedAtBell at bell 2!
        let obl_lapsed = ObligationEntry {
            id: ObligationId(2),
            promisee: ResidentId(1),
            promisor: ResidentId(4),
            spec: ObligationSpec::SealedIntact {
                item: ThingId(100),
                expected_mark: DieMarkId(9),
            },
            deadline_bell: 2,
            status: ObligationStatus::Offered,
            touched_by_promisor: false,
            statute: None,
        };

        // Case 3: Promisor touches and delivers bag before bell 2, then someone moves it back to
        // Dvor (PlaceId(2)) BEFORE bell 3 -> NOT sticky, so DefaultedAtBell at bell 3!
        let obl_moved_back = ObligationEntry {
            id: ObligationId(3),
            promisee: ResidentId(1),
            promisor: ResidentId(2),
            spec: ObligationSpec::CustodyAt {
                item: ThingId(100),
                target_place: PlaceId(1),
            },
            deadline_bell: 3,
            status: ObligationStatus::Accepted,
            touched_by_promisor: true,
            statute: None,
        };

        for ob in [obl_bystander, obl_lapsed, obl_moved_back] {
            ledger
                .apply_alter(gen, &[], vec![(LedgerKey::Obligation(ob.id), LedgerValue::Obligation(ob))])
                .unwrap();
        }

        // Bystander moves bag to PlaceId(1) before bell 2.
        let mut bag_at_kontora = match &ledger.entries()[&LedgerKey::Thing(ThingId(100))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        bag_at_kontora.custody = Custody::AtPlace(PlaceId(1));
        ledger
            .apply_alter(
                sample_event(b"bystander_carry"),
                &[],
                vec![(
                    LedgerKey::Thing(ThingId(100)),
                    LedgerValue::Thing(bag_at_kontora.clone()),
                )],
            )
            .unwrap();

        let res_bell_2 = ledger
            .strike_bell_and_evaluate_obligations(sample_event(b"bell_2"), 2)
            .unwrap();
        assert_eq!(
            res_bell_2,
            vec![
                (ObligationId(1), ObligationStatus::DefaultedAtBell),
                (ObligationId(2), ObligationStatus::LapsedAtBell),
            ]
        );

        // Now move bag back to PlaceId(2) before bell 3 -> ObligationId(3) is NOT sticky!
        bag_at_kontora.custody = Custody::AtPlace(PlaceId(2));
        ledger
            .apply_alter(
                sample_event(b"moved_back_before_bell_3"),
                &[],
                vec![(LedgerKey::Thing(ThingId(100)), LedgerValue::Thing(bag_at_kontora))],
            )
            .unwrap();

        let res_bell_3 = ledger
            .strike_bell_and_evaluate_obligations(sample_event(b"bell_3"), 3)
            .unwrap();
        assert_eq!(
            res_bell_3,
            vec![(ObligationId(3), ObligationStatus::DefaultedAtBell)]
        );

        // Moving bag back to PlaceId(1) AFTER bell 3 does NOT retroactively flip DefaultedAtBell!
        let mut bag_late = match &ledger.entries()[&LedgerKey::Thing(ThingId(100))].value {
            LedgerValue::Thing(t) => t.clone(),
            _ => unreachable!(),
        };
        bag_late.custody = Custody::AtPlace(PlaceId(1));
        ledger
            .apply_alter(
                sample_event(b"late_return"),
                &[],
                vec![(LedgerKey::Thing(ThingId(100)), LedgerValue::Thing(bag_late))],
            )
            .unwrap();
        let res_bell_4 = ledger
            .strike_bell_and_evaluate_obligations(sample_event(b"bell_4"), 4)
            .unwrap();
        assert!(res_bell_4.is_empty());
        let final_ob3 = match &ledger.entries()[&LedgerKey::Obligation(ObligationId(3))].value {
            LedgerValue::Obligation(o) => o,
            _ => unreachable!(),
        };
        assert_eq!(final_ob3.status, ObligationStatus::DefaultedAtBell);
    }

    #[test]
    fn right_delegation_and_cascading_revocation_work() {
        let mut ledger = build_station_genesis();
        ledger
            .apply_right_grant(
                sample_event(b"issue_deputy"),
                ResidentId(1),
                RightId(500),
                GrantMode::IssueChild,
                Some((RightId(501), ResidentId(2), true)),
            )
            .unwrap();
        ledger
            .apply_right_grant(
                sample_event(b"issue_subdeputy"),
                ResidentId(2),
                RightId(501),
                GrantMode::IssueChild,
                Some((RightId(502), ResidentId(3), true)),
            )
            .unwrap();

        assert!(ledger.obligation_spec_satisfied_now(&ObligationSpec::RightHeld {
            right: RightId(502),
            holder: ResidentId(3),
        }));

        // Revoking child 501 cascades to grandchild 502!
        ledger
            .apply_right_grant(
                sample_event(b"revoke_deputy"),
                ResidentId(1),
                RightId(500),
                GrantMode::RevokeChild(RightId(501)),
                None,
            )
            .unwrap();

        assert!(!ledger.obligation_spec_satisfied_now(&ObligationSpec::RightHeld {
            right: RightId(501),
            holder: ResidentId(2),
        }));
        assert!(!ledger.obligation_spec_satisfied_now(&ObligationSpec::RightHeld {
            right: RightId(502),
            holder: ResidentId(3),
        }));
    }
}

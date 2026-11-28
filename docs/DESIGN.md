# Design: Per-Resident Percept Logs, Phoneme Lattices, and Orthogonal Verbs

## 1. Problem Statement and Non-Negotiable Commitments

`gorodok` is a persistent small Russian town of roughly a dozen inhabitants over an event-sourced world record. Three architectural laws govern the substrate (`README.md`, `START.md`):

1. **Per-resident percept logs, never global history reads.** Each inhabitant sees only its own append-only log of what its body sensed (conditioned on place, medium, and held instruments) and what was said to it. The world maintains no separate mutable "belief table" as ground truth; what resident $P$ could know at cut $t$ is a function of $P$'s percept log up to $t$.
2. **Spoken utterances are phoneme lattices with prosody, never orthographic text or 1-best phone strings.** Every spoken act enters the acoustic channel and lands in each listener's percept log as a weighted directed acyclic graph over IPA phones with 20 ms frame timestamps, log-posterior weights, vowel-band energy, duration, and $f_0$ pitch contour. Accent (e.g., Northern *оканье* vs. Moscow *аканье*, Southern `[ɣ]`, learner palatalization or vowel-reduction errors), Russian intonation constructions (**ИК-1** declarative vs. **ИК-3** polar question on identical words), acoustic muffling through walls or shutters, and syllabo-tonic poetic metre survive intact in the record.
3. **Strict epistemic non-escalation with auditable lies, over a small fixed verb repertoire.** An inhabitant can colour tone, evade, report hearsay with Russian evidential markers (`мол`, `дескать`, `говорят`, `якобы`, `оказывается`), deduce from prior percepts, or commit an explicit `LoggedLie`, **but can never assert or leak world state outside its witnessed, testified, or deduced history**—not even by negating un-witnessed facts inside a lie.

---

## 2. Why Existing Priors Do Not Supply This

### 2.1 Workshop repositories
- **Present-state capability membranes** (`FrustumMembrane`) prove static non-interference (`frustum_noninterference`, `hidden_cell_mutation_invisible`) over a *single snapshot* `World.look`. Present-state reachability is neither necessary nor sufficient for historical perception: closing a shutter at $t_2$ erases present reachability of an act witnessed at $t_1$, while opening a door at $t_3$ exposes current room state without distinguishing who saw the act that produced it.
- **Total-order journals** (`fn`, `delvetalk2`) store one canonical sequence of turns without per-observer perception logs or event read-sets. Painting "while you were away" from a room's public journal hands a newcomer facts nobody told them.
- **On-device Russian pronunciation analysis** (`ZIPA-CR-NS-Small` 50 Hz CTC posteriors + Moscow-norm `RussianG2P` + syllable prosody) produces frame-level log-posteriors `(frames × vocab, 20 ms/frame)` and $f_0$/loudness/duration features, then collapses them into per-target pronunciation verdicts (`good`, `close`, `substituted`, `missing`) rather than retaining a reusable phoneme lattice for downstream listeners, dialogue parsing, or sound-change transduction.

### 2.2 Lessons from Crawford's Storytron/SWAT and Mixon's *Shattertown Sky*
Reading Chris Crawford's post-mortems (*Negative Lessons from Storytron*, 2010; *What Went Wrong*, 2012; *Why I am ending further work on interactive storytelling*, 2018; *Sentences are Fundamental*, 2018), Laura J. Mixon's Erasmatron essays (*Shattertown Sky v1.0: A Post-Partum*, 1997; *I Can't Believe I Did That*, 1997; *ePilgrim's Progress*, 1997), and the Java source of `SWAT` exposes four structural failure modes to avoid:

1. **Per-verb $\times$ per-role $\times$ per-option script explosion.** Mixon authored **596 verbs** in *Shattertown Sky* (up to 16 `Role`s per verb, up to 8 `Option`s per role, plus 6 Tinkertoy Text viewpoints per verb). By month ten her verb creation stalled and she drowned in manual verb-to-verb linkages inside a *"big, three-dimensional blob"* full of dangling *"consequence-o's"*. In `SWAT`, every `Role.Option` required Sappho tree scripts for `acceptable`, `desirable`, and per-`OptionWordSocket` `acceptableScript`/`desirableScript`: only four people ever learned SWAT well enough to start a world, and zero finished one.
2. **Coupling witness logic and reaction dispatch inside every verb.** In `SWAT`, `Verb.Witnesses` and `Role.assumeRoleIfScript` forced authors to wire who noticed an action and which follow-up verbs became available (`Interpreter.java:1502`: `// For Swat 1.0, ReactingActor is ALWAYS a witness!`).
3. **Global `historyBook` pointer leaks.** `SWAT`'s `Engine` stored a single global `ArrayList<Sentence> historyBook` (`Engine.java:43`) where each `Sentence` carried `ArrayList<Boolean> whoKnows` and `ArrayList<Float> belief`, and scripts indexed `getHistoryBookPage(iPageNumber)` directly. Passing an `Event` word-socket in gossip handed the receiver the integer index of the true global `Sentence`, making genuine perceptual ambiguity (hearing a muffled voice or mistaking a silhouette at dusk—Wilson's 1998 pointer-leak problem) impossible to express.
4. **Menu sentence assembly (`Deikto`) vs. parser puzzles.** Assembling multi-clause sentences from nested popup menus alienated players, while rigid string parsers rejected natural phrasing.

**Design consequence for `gorodok`:**
- Authors **never** write new engine verbs, per-verb witness rules, or role-linkage graphs.
- Witnessing is **one uniform physical/acoustic observation law** evaluated automatically on every committed `CausalEvent` as a function of topology, acoustic attenuation, lighting, and each observer's body and held items.
- The action space is a **fixed 12-verb orthogonal basis** (4 spatial/custody verbs, 4 institutional/inspection verbs, 4 communicative speech-act frames carried inside `Utter`), parameterized by conserved ledger items, obligations, and spoken phoneme lattices.

---

## 3. Concrete Data Structures

### 3.1 World Causal Graph and Conserved Ledger (`world`, `causal`)

State is never mutated out-of-band; the primary object is a content-addressed DAG of `CausalEvent` nodes over typed `LedgerEntry` items:

```rust
pub struct EventId(pub [u8; 32]); // BLAKE3 digest of canonical event bytes
pub struct ThingId(pub u64);
pub struct PlaceId(pub u32);
pub struct PortalId(pub u32);
pub struct ResidentId(pub u32);
pub struct LawId(pub u32);

pub enum ConservationClass {
    Conserved, // Physical items, silver kopeks, wax seals: created/destroyed only by named law
    Copyable,  // Inscriptions, ledger lines
    Right,     // Held capabilities: keys, passes, offices, revocable grants
}

pub struct CausalEvent {
    pub id: EventId,
    pub seq: u64,                       // Deterministic tie-broken topological index
    pub tick_ms: u64,                   // Monotone world milliseconds (never handed raw to residents)
    pub place: PlaceId,
    pub actor: Option<ResidentId>,      // None for environmental events (bell, dusk, storm)
    pub verb: WorldVerb,
    pub read_set: BTreeSet<LedgerKey>,  // Every ledger entry consulted by the law clause
    pub consumed: Vec<LedgerKey>,       // Entries spent or superseded
    pub produced: Vec<LedgerEntry>,     // New or updated entries with version lineage
    pub parents: Vec<EventId>,          // Direct causal predecessors (last writers of read_set ∪ consumed)
    pub law_clause: LawId,
    pub emission: SensoryEmission,      // Visual cues + acoustic/phoneme emission at `place`
}
```

**Invariant (Declared Reads):** Law evaluation runs against a restricted `ReadSnapshot` constructed *solely* from `read_set ∪ consumed`. Any attempt by a law clause to read an undeclared key fails closed (`Refusal::UndeclaredRead`), ensuring `parents` and causal cones (`ancestors(e)`, `descendants(e)`) are exact by construction.

### 3.2 Two-Faced Percept Log: Zero Pointer Leaks (`percept`)

To satisfy both Wilson's 1998 anti-pointer-leak requirement ("identity is an inference, not an object pointer") and exact causal auditing (`could_have_known`), each resident's `PerceptLog` stores `SealedPercept` records with a strict type boundary:

```rust
pub struct PerceptSeq(pub u64); // Resident-local 0, 1, 2, ... ordinal
pub struct LocalRef(pub u32);   // Resident-private acquaintance/object hypothesis slot

pub struct InhabitantPercept {
    pub seq: PerceptSeq,
    pub subjective_day_part: DayPart, // Observable sky/bell phase, NOT raw engine tick_ms
    pub place_impression: PlaceCue,   // Observable room features, NOT raw PlaceId if blindfolded
    pub modality: PerceptModality,
}

pub enum PerceptModality {
    Visual {
        actors_seen: Vec<VisualActorCue>, // Coat, stature, gait, face clarity in [0, 1]
        objects_seen: Vec<VisualObjectCue>, // Apparent kind, seal state, fine detail gated by held tool
        motion: PerceivedMotion,
    },
    Speech {
        voice: VoiceCue,                  // Baseline f0 Hz, timber descriptor, apparent direction, SNR dB
        speaker_vis: Option<VisualActorCue>, // Present only if speaker is visually in line-of-sight
        lattice: PhonemeLattice,          // Attenuated & listener-transduced phone lattice!
    },
    Acoustic {
        cue: NonSpeechSound,              // Footsteps, lock click, post-bell, shatter + direction/SNR
    },
    Tactile {
        held_cues: Vec<VisualObjectCue>,  // Weight, intactness, seal impression under held loupe/lantern
    },
}

pub struct ProvenanceSeal {
    pub cause_event: EventId,
    pub world_tick_ms: u64,
    pub attenuation_db: f32,
    pub observer_holdings: Vec<ThingId>,  // What held instruments shaped this percept
    pub chain_digest: [u8; 32],           // Hash-chain over (prev_digest, canonical(InhabitantPercept), cause_event)
}

pub struct SealedPercept {
    pub visible: InhabitantPercept,       // Handed to ResidentController
    pub(crate) seal: ProvenanceSeal,      // Crate-private to World & EpistemicAuditor; unprojectable by residents
}
```

A resident's controller signature is strictly:
`fn decide(log: &[InhabitantPercept], memory: &mut PrivateMemory) -> ProposedAction`
No `ResidentId`, `ThingId`, `EventId`, or `World` reference can cross that boundary. Two worlds $W_1, W_2$ whose histories produce identical `&[InhabitantPercept]` slices for resident $P$ (`indistinguishable(P, W_1, W_2)`) are guaranteed by type to induce identical decisions from any deterministic controller.

### 3.3 The Phoneme Lattice (`phoneme`)

Grounded in ZIPA's 50 Hz CR-CTC output geometry (Zhu et al., ACL 2025, `arXiv:2505.23170`) and Russian acoustic phonetics:

```rust
pub struct NodeId(pub u16);

pub struct LatticeNode {
    pub frame_20ms: u16, // Offset from utterance onset in 20 ms frames (50 frames/s)
}

pub struct ArcProsody {
    pub duration_ms: u16,        // Voiced/segment span in ms
    pub energy_db: f32,          // Vowel-band peak level (dBFS, 300-3000 Hz)
    pub pitch_st: Option<f32>,   // Median f0 in semitones relative to speaker median (None if unvoiced)
    pub pitch_slope_st: f32,     // End-minus-start f0 movement across nucleus (carries IK-1 / IK-2 / IK-3!)
}

pub struct LatticeArc {
    pub src: NodeId,             // Invariant: src.0 < dst.0 and nodes[src].frame_20ms < nodes[dst].frame_20ms
    pub dst: NodeId,
    pub phone: Phone,            // Canonical IPA phone or ProsodicBreak (# word / || phrase)
    pub log_prob: f32,           // Log-posterior weight in nats (<= 0.0) in log semiring (LSE, +)
    pub prosody: ArcProsody,
}

pub struct PhonemeLattice {
    pub nodes: Vec<LatticeNode>, // Topological order; start = NodeId(0), end = NodeId(nodes.len() - 1)
    pub arcs: Vec<LatticeArc>,   // Sorted by (src, dst, -log_prob)
    pub total_frames: u16,
    pub snr_db: f32,
}
```

#### Core Lattice Operations
1. **`from_ctc_posteriors(log_probs: &[f32], frames: usize, vocab: &[Phone], beam_nats: f32) -> PhonemeLattice`**:
   Converts a `frames × vocab` 50 Hz CTC log-posterior tensor (blank = 0) into a pruned phoneme lattice, collapsing consecutive frame repeats while preserving competing phone arcs within `beam_nats` of the frame/span leader (e.g., retaining both `[o]` and `[ɐ]`, `[tʲ]` and `[t]`, `[ɨ]` and `[i]`, `[ɡ]` and `[ɣ]`).
2. **`synthesize_russian(utterance: &SpokenRussianSpec, dialect: DialectProfile, contour: IntonationContour) -> PhonemeLattice`**:
   Generates a realistic multi-arc `PhonemeLattice` from stress-marked Russian words under an explicit speaker `DialectProfile`:
   - `MoscowStandard` (*аканье*: unstressed `о/а` $\to$ `[ɐ]` pretonic / `[ə]` elsewhere; *иканье*: unstressed `е/я` after soft $\to$ `[ɪ]`; final devoicing and regressive voicing assimilation),
   - `NorthernOkanje` (*оканье*: unstressed `о` retained as `[o]`/`[ɔ]`, preserving morphological `о`/`а` distinctions audible to philologists and townsfolk),
   - `SouthernGfricative` (`г` $\to$ `[ɣ]`, strong *яканье*),
   - `LearnerAccent` (configurable palatalization drop `Cʲ` $\to$ `C`, `[ɨ]` $\to$ `[i]`, unreduced unstressed `[o]`, misplaced stress),
   with Bryzgunova intonation contours (**ИК-1** declarative fall `-3.5 st` on stressed nucleus, **ИК-2** wh-question/emphatic peak+fall, **ИК-3** polar yes/no question sharp rise `+5.5 st` on stressed nucleus).
3. **`transmit_channel(&self, loss_db: f32, muffled: bool, ear_shift: Option<&SoundChangeTransducer>) -> PhonemeLattice`**:
   Applies physical acoustic attenuation (distance, closed door/shutter low-pass) by dispersing posterior mass from attenuated phones (especially high-frequency sibilants/fricatives `s/ʂ/ɕː/x/f` and palatalization `ʲ`) onto articulatory neighbors (`Phone::articulatory_distance <= r`) and adding noise floor, then composes with optional listener/community `SoundChangeTransducer` ($A \to B \;/\; L \_ R$).
4. **`scan_metre(&self) -> MetreProfile`**:
   Extracts the posterior-weighted sequence of syllabic vowel nuclei, computes per-syllable prominence from `duration_ms`, `energy_db`, `pitch_st`, and vowel fullness (`[o]/[e]/[a]` vs. `[ɐ]/[ə]/[ɪ]`), and scores fit against the five classical Russian syllabo-tonic metres (trochee *хорей*, iamb *ямб*, dactyl *дактиль*, amphibrach *амфибрахий*, anapest *анапест*) plus accentual *дольник*—enabling oral poetry / spell drift without ever converting the lattice to text.
5. **`parse_russian(&self, lexicon: &RussianLexicon) -> Vec<LatticeParseHypothesis>`**:
   Intersects the phoneme lattice (across all dialectal pronunciation variants in `RussianLexicon`) with a morphological-aspectual-evidential grammar, combining acoustic log-posterior + prosodic intonation (**ИК-1/2/3**) to return ranked typed speech-act hypotheses (`Assert`, `Ask`, `Pledge`, `Evade`, `Recite`) with posterior probabilities. When a muffled shutter makes two parses comparable in posterior mass, *both* survive as weighted hypotheses!

---

## 4. Orthogonal Verb Repertoire and Russian Epistemic Semantics

### 4.1 The 12-Verb Basis (`verbs`)

| Family | Verb | Read / Write Footprint | Observable Emission |
|---|---|---|---|
| **Spatial & Custody** | `Move { via: PortalId }` | Reads portal state + actor place; updates actor place | Departure/arrival visual cue + footsteps across adjacent portals |
| | `Take { item, from }` | Reads container lock/seal; moves conserved custody to actor | Visual reach + rustle/clink |
| | `Put { item, into }` | Moves conserved custody from actor to target | Visual placement + sound |
| | `Alter { target, op, tool }` | Lock/unlock/seal/unseal/open/close/pry; checks held `Right`/tool | Visual state change + distinct lock/wax/splinter sound |
| **Institutional & Sensory** | `Inspect { target, tool }` | Reads fine object facets gated by held `tool` (loupe, lantern, scale) | Visual scrutiny cue; private high-detail `Tactile`/`Visual` percept to actor |
| | `GrantRight { to, right }` | Attenuates/transfers held `Right` entry | Handover gesture |
| | `Pledge { to, spec, by }` | Mints bilateral `Obligation` entry upon audible delivery | Coupled with spoken `Utter` |
| | `Fulfill { obligation, with }` | Consumes/marks `Obligation` fulfilled against conserved proof | Visible settlement |
| **Communicative (`Utter`)** | `Assert { prop, aspect, evidential, backing }` | Reads nothing from `World`; audited strictly against speaker's `PerceptLog`! | `PhonemeLattice` into room + cross-portal acoustic propagation |
| | `Ask { query }` | Polar (**ИК-3**) or wh-question (`кто/где/когда/чем/откуда`) | `PhonemeLattice` with interrogative prosody |
| | `Evade { topic, style }` | Deflects or pleads ignorance without asserting unbacked facts | `PhonemeLattice` |
| | `Recite { verse_lattice }` | Performs metrical oral sequence; wears/drifts across performances | `PhonemeLattice` with full foot/prosody structure |

### 4.2 Russian Aspect and Evidential Xenomarkers (`epistemic`)

Grounded in Slavic aspectology and Russian xenomarker semantics (Arutyunova 2000; Plungian 2008; Apresyan & Shmelev 2017; Paducheva 2019; Dobrovol'skij, Zalizniak & Levontina 2026):

1. **Verbal Aspect (`VerbalAspect`)**:
   - `Perfective` (*совершенный вид*, e.g. *откры́л*, *взял*, *слома́л*, *ушёл*): asserts a bounded event reaching its internal result boundary ($S_{\text{pre}} \to S_{\text{post}}$ witnessed or deduced).
   - `Imperfective` (*несовершенный вид*, e.g. *открыва́л*, *брал*, *лома́л*, *уходи́л*): asserts either an ongoing/uncompleted process witnessed mid-act (*актуально-длительное*) or general-factual / annulled-result engagement (*общефактическое*).
   - **Aspectual trap for liars and cross-examination:** Witnessing someone *trying* a latch (*дёргал засов*, НСВ) without seeing it open does **not** license an honest `Direct + Perfective` assertion (*откры́л засов*, СВ)! Claiming СВ from an НСВ-only percept is caught by the Epistemic Auditor as an aspectual over-claim unless logged as an explicit `LoggedLie`.

2. **Evidential / Epistemic Stance Markers (`EvidentialMarker`)**:
   - `Direct` (unmarked indicative): speaker vouches from direct perception (`Witnessed`) or tight inference (`Deduced`).
   - `Mol` (`мол` / `дескать` / `-де`): attributed quotative/implicature xenomarker—speaker attributes the proposition to a specific prior speaker (`Testified` from a perceived voice/acquaintance).
   - `Govoryat` (`говоря́т` / `по слу́хам`): communal/anonymous reportative—speaker reports prior testimony without naming or vouching for the source.
   - `Yakoby` (`я́кобы` / `бу́дто бы`): dubitative reportative—speaker reports prior testimony while explicitly disclaiming belief or signaling skepticism (licensed when `Testified` exists, especially when contradicted by another percept in speaker's log!).
   - `Okazyvaetsya` (`ока́зывается`): mirative discovery—newly learned fact from fresh inspection or testimony contrary to prior expectation.

### 4.3 The Epistemic Non-Escalation Gate (`EpistemicAuditor`)

Before any resident's `Utter` is admitted (or when auditing an untrusted external LLM speech renderer's proposed Russian utterance), `EpistemicAuditor::verify_utterance` enforces four hard rules:

1. **Percept-Cone Closure of Referents:** Every entity/place/item cue referenced in the utterance must map to a `LocalRef` previously established in `speaker_percept_log` (or town-initial common lexicon). Naming an un-encountered object or un-witnessed event—even inside a negation, question, or `LoggedLie`—is **rejected** (`AuditViolation::OutsideEpistemicCone`). Liars cannot act as oracles for hidden world state.
2. **Evidence Sufficiency for Honest Claims:**
   - `Direct` requires `Witnessed(seq)` (with aspect compatibility: `Perfective` requires result-bearing perception) or `Deduced { premises, rule }` where `rule` validly entails the claim from `premises ⊆ speaker_percept_log`.
   - `Mol` / `Govoryat` / `Yakoby` require `Testified(seq)` where `speaker_percept_log[seq]` is a `PerceptModality::Speech` whose lattice gives non-negligible posterior mass ($\ge \tau_{\text{hear}}$) to the reported proposition.
3. **No Silent Epistemic Escalation:** Promoting hearsay (`Testified` only) into an unmarked `Direct` eyewitness claim without a valid `Deduced` proof is rejected as `AuditViolation::UnloggedHearsayEscalation`, unless explicitly committed as a `LoggedLie` (`LieKind::HearsayAsEyewitness`).
4. **Auditable `LoggedLie` Commitments:** A deliberate lie (`LieKind::Fabrication`, `OmissionDenial`, `FalseAttribution`, `AspectualDistortion`, `HearsayAsEyewitness`) is admitted *only* if (a) all its constituent concepts/referents already belong to `speaker_percept_log`, and (b) a `LieRecord` naming the contradicted percepts, `LieKind`, and `motive` is appended to the resident's private audit ledger (allowing cross-examination and counterfactual replay tests to distinguish honest error, muffled mishearing, hearsay propagation, and perjury!).

---

## 5. Concrete Costs and Failure Modes

### 5.1 Space and Time Costs
- **`LatticeArc` size:** `src: u16` (2 B) + `dst: u16` (2 B) + `phone: u8` (1 B) + padding/flags (3 B) + `log_prob: f32` (4 B) + `duration_ms: u16` (2 B) + `energy_db: f16/f32` (4 B) + `pitch_st: f32` (4 B) + `pitch_slope_st: f32` (4 B) = **26–28 bytes/arc** in memory (20 bytes packed on disk).
- **Per-utterance lattice footprint:** A 3-second spoken Russian sentence (~150 frames at 50 Hz, ~22 canonical phones, beam width ~3.5 arcs/segment) contains ~30 nodes and ~75–90 arcs $\approx$ **2.4 KB** in memory (~1.8 KB serialized). Compare: raw 16 kHz 16-bit audio = **96 KB** (40$\times$ larger, unindexed); UTF-8 text = **~70 B** (destroys accent, vowel reduction, **ИК** intonation, muffled ambiguity, and metre).
- **48-hour 12-resident town run:** At ~400 spoken utterances and ~1,200 physical events across 48 simulated hours, with average co-location 3.2 observers/event, total percepts across all 12 residents $\approx 5,120$ entries, including ~1,280 received lattices $\approx$ **3.5 MB total RAM/disk** for the entire town's complete causal + phonetic percept history.
- **Query complexities:**
  - `commit_event` + `observe`: $O(|R_e| + |W_e| + |\text{NearbyObservers}(p)| \cdot |A_{\text{lat}}|)$ — microseconds per event.
  - `could_have_known(resident, event_id, up_to_tick)`: backward BFS from `event_id` vs. causal seals in `PerceptLog[..=up_to_tick]`, $O(|E_{\text{cone}}| + |\text{Log}(P)|)$.
  - `parse_russian(lattice, lexicon)`: WFST / dynamic-programming composition over topologically sorted lattice DAG, $O(|A_{\text{lat}}| \cdot \text{branching}_{\text{lex}})$ — sub-millisecond per utterance.

### 5.2 Named Failure Modes and How the Kernel Defends Against Them
1. **Unnamed state reads in law clauses** $\to$ silent provenance corruption. *Defense:* law clauses receive only `RestrictedView(declared_read_set)`; undeclared lookups return `Err(Refusal::UndeclaredRead)`.
2. **Engine ID leakage into cognition (Wilson's 1998 failure)** $\to$ impossible mistaken identity or omniscient speaker recognition through walls. *Defense:* `SealedPercept` splits `InhabitantPercept` (cues + lattices only) from crate-private `ProvenanceSeal`; controllers never touch `EventId`, `ResidentId`, or `ThingId`.
3. **Liar-as-oracle leakage** $\to$ an agent "lies" about hidden state it could not know, leaking information by negation. *Defense:* referent/vocabulary closure check requires every `LoggedLie` to be built strictly from `LocalRef`s already in the speaker's own `InhabitantPercept` history.
4. **1-best phonetic smoothing (Zhu et al. 2025 §7 failure)** $\to$ dialectal accents, L2 errors, and muffled ambiguity vanish before listeners hear them. *Defense:* `from_ctc_posteriors` and `transmit_channel` retain multi-path weighted lattices in the log semiring; listeners store the received lattice itself, not a decoded transcript.
5. **Over-pruned lattice beam under heavy muffling** $\to$ true phone path pruned away at -18 dB SNR while a spurious lexical match survives with artificially normalized high posterior. *Defense:* lattices retain explicit `snr_db` and an `<unk>` / acoustic-background arc budget so low-SNR utterances degrade toward flat high-entropy posteriors (` Evade / Unclear`) rather than overconfident hallucinations.

Event IDs and provenance commitments use 32-byte BLAKE3 digests. Each record
type supplies its versioned context to BLAKE3 derive-key mode. Variable-width
fields carry little-endian length prefixes. Upgrading from the original hash
changes event IDs and requires replaying the chain from genesis.

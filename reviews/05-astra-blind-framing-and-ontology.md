> **Provenance:** Independent blind architectural and ontology critique written by **GPT-6.2 Astra** in a physically isolated directory containing only `START.md`, `sources/`, and the Wave 1 `src/*.rs` files (with zero access to `docs/DESIGN.md`, `HORSESHIT.md`, `reviews/01..04`, or git history).

# What can a resident of Gorodok have grounds to say?

Пётр says «отнесу́ суму́ напо́чту» (“I’ll take the bag to the post office”). The recognizer’s own entry for «напо́чту» denotes *контора*. The committed offer makes **Никита** responsible for getting the bag to **лавка**, the shop, by the first bell. The words, the people bound by them, and the destination live in different arguments. The auditor can accept the words and the ledger can conserve every kopek while the town enforces a contract nobody uttered. This failure is already in the main incident. (`src/town.rs:975–1017`, `src/russian.rs:1038–1040,1122–1123,1639–1652`, `src/world.rs:742–769`.)

The architectural unit I would keep is a **change that makes a difference to a particular observer**. Rain can make a voice harder to recognize. A marriage announcement can change whom one trusts without establishing that a wedding took place. A listener can carry a couplet home while losing a word. Each requires a world event, a situated record, and a way to express precisely what that record supports. Putting the name of the incident in all three makes the demonstration work and makes the next incident a kernel change.

`START.md:21–36` puts the local percept log and speech lattice first. The supplied notes ask for differently defensible accounts and knowledge of what somebody else could know (`sources/11-astra-ltu.md:5–15,19–29`), a working market and transferable social obligations (`sources/12-astra-hn.md:5–15,19–29`), and performances and archives that can diverge through transmission (`sources/15-astra-games.md:5–15,19–29,33–43`). Carbon’s post-station is a proposed production of that system. Its warning that every new verb multiplies authoring work applies equally to hand-written Rust matches (`sources/02-carbon-ltu-hn.md:7–17`). The findings below are source-level traces in this checkout. Examples of proposed behavior are marked separately from existing incident data.

## I. Five things a resident might try to say today

**Where the boundaries actually are.** `ThingState::apparent_kind` is deliberately a string matching canonical Russian dictionary entries. `ThingKind` is a closed sum of container, metal key, die, wax stock, wax remnant, document, silver pouch, and tool. It is possible to give a thing a new *name* without acquiring new mechanics. `ConservationClass` distinguishes conserved things, copyable inscriptions, and rights. Actual accounting adds wax in three representations, silver in one, and checks particular hardware identities. An entire `Document` falls on the copyable side, including its physical carrier. Obligations have no conservation class. (`src/ledger.rs:75–85,294–319,345–406,475–482,1017–1023,1079–1100,1278–1339,2041–2079`.)

`ObservedActionKind` does **not** occur in the supplied Rust. The operative types are `VisualTransitionKind::{CompletedAction, AttemptedOrOngoing, StaticPresence}`, carrying the **language module’s** `ActionPredicate`, and `PerceptObservation::Visual` carrying that transition beside `ObjectFacetCue` records. `ObservedSealCue` even contains an optional `DieMarkId`. In the opposite direction the auditor works from three `DeductionRule` constructors and the parser builds `ClaimProposition` from an optional subject, one of twelve predicates, aspect, optional object/instrument/place, and polarity. `RussianLexicon` owns a private vector populated by `town_default`. Changing the story can require coordinated changes to a material, its projection, its canonical hash tags, the grammar, and the proof checker. (`src/percept.rs:188–228,384–414,518–539`, `src/russian.rs:822–864,913–959,963–1134`, `src/epistemic.rs:30–57`.)

### 1. «Дождь идёт» and «На реке тронулся лёд»

*What exists.* The ledger really contains `WeatherRainDb(f32)`. The environmental input bundles rain, day part, and bell strikes. A bell advances the counter and writes the nonnegative noise level. In the incident rain rises to 14 at night. It raises the receiving noise floor, including a different indoor contribution. A resident might hear a murmur in place of a previously intelligible voice. `DayPart` can be observed given access to the sky or bell. This is a consequential environmental change. (`src/ledger.rs:946–955,991–1000`, `src/world.rs:137–150,516–533,572–579,1597–1602,1695–1710,1808–1831`, `src/town.rs:1389–1398`, `src/percept.rs:47–62`.)

*What the resident can warrant.* There is no rain measurement among the emitted cues. A reduced SNR alone has several causes. The acoustic vocabulary offers footsteps, mechanism sounds, a wax crack, a bell, and a murmur. There is no field sample of precipitation, water/ice continuity, or fracture on the visible surface. Calling `BreakSeal` “ice broke” would make the witness rule demand evidence about wax. `лома́л` and `слома́ли` are mapped specifically to `BreakSeal`. The lexicon includes the ferry as a place, but the proposition has neither a weather predicate nor a subjectless environmental change with an affected river. A Russian string can pass through grapheme-to-phone synthesis. No honest assertion in this grammar denotes either example, even if an accidental acoustic match produces some other act. Intriguingly, the town **can recite about a storm**. That ability comes from a different warrant (see case 5). (`src/percept.rs:215–228,465–472,518–539`, `src/russian.rs:594–601,822–835,855–863,1009–1017,1124–1125`, `src/epistemic.rs:267–290,611–652`.)

### 2. «Он должен мне два пуда зерна с прошлой осени»

Silver really moves. A pouch holds an integer number of kopeks, and a library function transfers an amount between two pouches. The scheduled verbs can move the whole pouch. The transfer helper occurs in the ledger and its test, with no corresponding quantity transfer in `WorldVerb`. Grain and silver are *both* entries in the recognition lexicon. Only silver has stock accounting. The perceiver projects a pouch as an apparent kind with all detailed fields empty. Seeing it supplies no observed count. (`src/ledger.rs:359–375,392–405,727–749,2059–2066`, `src/world.rs:81–133`, `src/percept.rs:329–339`, `src/russian.rs:1097–1104`.)

The institutional model has real parties, offers, acceptance, and terminal outcomes. Its three terms are custody of one identified item at a place, an intact mark on an item, and who holds a right. Settlement samples the condition at a numbered bell and requires a promisor-touch bit. The world sets that bit for matching custody promises on take/put. `Fulfill` itself reads a key and commits an event with no writes. A bystander can deliver the bag after the promisor once handled it. Conversely, a genuine earlier delivery can cease to count if somebody moves it before the bell. That is an intelligible *custody-at-deadline* contract. It cannot express an outstanding fungible balance, payment of one of two puds, or a debt continuing across a season. No `ClaimProposition` argument denotes creditor, agreed amount/unit, inception interval, or duration. An evidential particle around “returned the silver” cannot supply those terms. The pledge split in the opening paragraph also permits a speech act and side effect to disagree even within the supported vocabulary. (`src/ledger.rs:811–825,852–921,1534–1578`, `src/world.rs:541–557,701–714,751–769,1168–1196,2025–2044`, `src/russian.rs:848–886`.)

### 3. Marriage, illness, and the reason someone missed liturgy

The existing rumour chain is genuine within its repertoire. Марфа offers her observation of Никита’s attempt, Кузьма repeats it with `мол`, and Лука passes it on with `говорят`. The listener stores the received lattice. To repeat a claim the checker reparses the cited local speech percept, accumulates matching assertoric posterior mass, and tests named attribution separately. A polar question about the attempt cannot by itself satisfy that test. (`src/town.rs:2003–2088`, `src/world.rs:1646–1694`, `src/epistemic.rs:707–796,1464–1479`.)

Change the payload and the chain stops at its first link. `Nurse` supports the stress contrast *вы́ходил* / *выходи́л*. It denotes a completed act of nursing in that example. It supplies neither a symptom nor a state “is ill”. The chapel is a place, and the bell is audible. There is no service with a delimited attendance interval, no marriage relation or prospective marriage, and no constructor for “because”. Missing a glimpse of someone at the chapel cannot establish absence throughout liturgy, much less its cause. The only direct eyewitness checker first requires a *visual* percept. `DeductionRule` offers two endpoint inspections, seal tampering, or a lone suspect, with no testimony operator over an arbitrary proposition. Relabeling a `Document` as a marriage record could make its inscription readable and recitable. It still would not make an attributable marriage rumour available to `Testified`. A speaker needs to be able to repeat **that a marriage is reported** in a town where the principle of marriage exists, even if no wedding ever occurs in its ledger. (`src/russian.rs:822–846,855–886,1025–1027,1124–1125`, `src/percept.rs:302–316,465–472`, `src/epistemic.rs:32–57,460–481,726–765,934–959`.)

### 4. «Если бы Марфа была во дворе в сумерках, она бы уже знала, кто пришёл»

Марфа and «дворе́» are lexical material, dusk is an optional sensory cue, and the phonology even groups `бы` as an enclitic. `World::indistinguishable` compares two visible logs for one resident. `replay_without_event` rebuilds the world and reruns a schedule with one input removed. The town constructs two pairs of worlds in which Архип observes alternative culprits. Both operations are available to the **engine**. None constructs an argument available to another resident about Марфа’s possible histories. (`src/russian.rs:54–57,1059–1060,1116–1118`, `src/percept.rs:47–62`, `src/world.rs:386–388,429–449`, `src/town.rs:725–728,811–850`.)

There is no scoped antecedent, “already” time, question binder, knowledge operator, or alternative-history index in `ClaimProposition`. The interpreter keeps the first verb, sets a global wh flag, and makes an `Ask` out of a wh-word. The embedded «кто» here is the object of knowing. The speaker is asserting a conditional about *knowing the answer*. A parser that merely treated the rest as filler and issued a wh-question would also change the speech act. Even perfect grammar would leave a proof obligation. Two dusk histories can show Марфа the same coat and silhouette while different people arrive. A proof of opportunity to see is weaker than a proof of identifying who arrived. (`src/russian.rs:838–846,855–886,1495–1510,1521–1533,1617–1637`, `src/percept.rs:138–169,957–1019`, `src/epistemic.rs:32–57`.)

### 5. A couplet carried from one valley to another

This case goes substantially further. Stress, duration, energy, and pitch movement live on a timed weighted DAG. Metrical scansion uses arc posteriors, and rhyme compares distributions over tails. Dialect transduction splits arc weights. The resident who heard a performance has an actual sound-bearing source to cite. `Recite` accepts either a local speech percept or the first readable inscription in the cited visual scene. It compares Viterbi segmental strings using normalized articulatory edit distance (limit 0.36). An output assertion with posterior at least 0.28 needs the same source proposition at mass at least 0.15. This admits nearby wording while bounding replacement of a whole poem. Out-of-lexicon verse with no assertoric parse can pass the distance check. There is no requirement that the prior speech actually was verse. (`src/phoneme.rs:637–655,699–728,1553–1569,1645–1680,1963–1972,2069–2105`, `src/epistemic.rs:20–22,934–992,1239–1271`.)

Тихон and Кузьма both submit the **same** `PUSHKIN_VERSE_LINE` in the script. Кузьма’s local heard sequence authorizes the second performance, but the score fed to his mouth comes from the author’s constant. The example measures pronunciation and metrical persistence. It does not generate a new wording from a resident’s uncertain memory. The proverb fixture really checks an attempt to turn «укрыл» into «открыл». The comparison ignores stance/source when propositions match, and its distance strips prosody, so passing that comparison cannot establish faithful attribution or metre. `Recite` commits a spoken emission without an effect on anything except its observers here. There is no local tradition, source choice between competing versions, or charm whose use changes with transmission. (`src/town.rs:98–99,1485–1499,1513–1557,1559–1612`, `src/world.rs:653–685`, `src/epistemic.rs:961–991`.)

## II. Which laws survive a change of town?

| Keep the principle | What the current implementation commits us to |
|---|---|
| Stable bodies, custody, restricted contact, balanced transfers | `Custody` and acyclic containment transfer to any setting. The helpers also separate mechanical fit from legal permission. The cast-iron classification of key/die/tool identities, wax totals, and silver totals is a station inventory. Breaking a seal *necessarily* nicks the cord, and filing reads an exact bitting out of precisely one kind of wax. Nothing represents the cord as a manipulable body. Reach is uneven even today. `OpenContainer` checks the actor’s position exists and reads the target, but never compares their locations. (`src/ledger.rs:193–212,236–240,524–549,604–674,679–723,1342–1399`, `src/world.rs:1260–1293`.) |
| A transaction has a read footprint and reproducible effects | `ReadSnapshot::get` rejects undeclared keys and captures version and last writer on hits. Missing keys enter `actual_reads` without a version dependency. `apply_alter` has a real staged conservation check. The world passes an empty dependency slice at commit. Bell declaration inspects raw store contents, and sensing reads holdings, rain, locations, portals, and light outside any snapshot. Its “sampled versions” are post-commit versions of *action* reads. Add or move a lantern and a seal can become legible without that lantern writer entering the observation’s dependency list. Counting whether recorded reads are a subset of declarations cannot find unrecorded reads. (`src/ledger.rs:1405–1450,1630–1661,1746–1761`, `src/world.rs:479–517,1535–1555,1559–1592,1834–1849,1859–1906`, `src/town.rs:2334–2338`.) |
| A resident sees a gap-free local sequence with engine provenance sealed | Keep `MentionId`, the two faces of `SealedPercept`, and the distinction between “resisted” and why. Today’s `DieMarkId` is globally comparable once revealed. Memory keys intactness by *apparent kind*, so a second bag can revise expectations about the first. All residents’ real names/profiles, every place archetype, and the official mark are supplied as context. Even if common knowledge is appropriate for this station, a new settlement needs an explicit origin for that common knowledge. Passing `PrivateMemory` to a world-free auditor does not by itself prove where it came from. (`src/percept.rs:37–44,188–194,493–506,608–614,644–652,704–750,792–825,1055–1067,1169–1209`, `src/world.rs:255–270,332–368`.) |
| Evidence bounds resolution in a particular modality | Compose attenuation, retain missed cues, and distinguish an attempt from a witnessed result. Currently a successful *close* and a successful *lock toggle* both emit `CompletedAction(Open)`. At visual clarity 0.18 the observer gets the transition verbatim. In darkness an audible break is delivered already classified as `WaxCrack`. The ledger can be shut while the latest visual evidence licenses “opened”. A bell also has a special indoor/outdoor route of its own. These are classifications made upstream of the witness. (`src/world.rs:1270–1291,1294–1318,1335–1341,1605–1636,1738–1795`, `src/percept.rs:402–414,465–472`, `src/epistemic.rs:517–541`.) |
| A causal record and an evidential argument each have a cut one can inspect | The event digest includes sequence, time, selected metadata, keys, writes and parent sets. It omits the input and emission. Two different lines spoken from the same pre-state, by the same speaker at the same tick in alternative runs, can have identical event IDs without a hash collision. Speech ancestors collect *all* causes in the speaker’s prefix. Replay reuses scheduled proposals with local sequence indices which can shift after erasure. These operations are helpful for exploring examples but cannot certify exactly which observation licensed particular words. (`src/hash.rs:73–92,148–160`, `src/world.rs:429–448,653–685,1521–1555,1989–2001,2081–2123`.) |
| Publicly inspectable inference, uncertainty, source chains, and intentional distortion | `StateChangeBetween` has a good anonymous-conclusion principle. Its code matches closed/open by kind and accepts *any* broken remnant in the later scene. `ExclusiveAccess` sees one resident at **one** sample in the interval. It checks neither continuous coverage nor even the object’s presence in that sample. Another person can act between views. `DubiousSurfaceFacet` can authorize an unrelated dubitative direct claim about familiar referents because the matching seal check receives no proposed proposition. These belong in the list of counterexamples to a proof checker. (`src/epistemic.rs:418–429,588–623,657–701,1029–1063,1065–1111`.) |

A minimally warranted version of “they broke the seal” needs an identified object across the interval, an observed change, and a rule ruling out alternative origins of that change. A mismatched impression by itself establishes only a mismatch. Putting the word *tampered* on a perception has already decided what the resident was supposed to investigate.

## III. A small world on which those differences can happen

Use a versioned table of bodies, quantities, surfaces, connections, local fields, and agreements. A room, a hand-held bag, and a resident can each carry an inventory. An enclosure adds an interior and one or more gates. A tool is a body with contact or sensing properties. An agreement refers to the same bodies and commodities as a transfer, but has its own lifecycle. This is a discrete model at the scale of encounters. It needs enough geometry to distinguish two patterns or two sides of a barrier. It needs no molecular dynamics.

The following is a proposed Rust schema. Its command and patch types are private to the engine. Resident input supplies only local handles. A compiler for a checked speech act can resolve terms for an offer or answer. Resolution must find the same parties, goods, and deadline in the checked act and the agreed uptake. The world interface accepts no separate terms from the caller. The physical/social trusted core has one store, one transaction validator, and a finite transition table below. The line constraint applies to this kernel. Russian, the phoneme library, storage codecs, story content, and resident reasoning are clients. A practical sub-600-line audit budget is 140 lines for types, 90 for the tracked table and atomic publication, 165 for spatial/material transitions, 85 for agreements, and 90 for projection/receipts (570 in total). The size estimate is for a prospective implementation.

```rust
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Id(u64);                          // engine namespace only
type Tick = u64;
type Units = u64;
type Material = u16;                     // catalogue gives one base unit per material
type Field = u16;                        // immutable dimension + range + observables
type Content = [u8; 32];                 // canonical immutable content
type Bands = [u16; 3];                   // tenths of a dB, three frequency bands

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Point(Id, u8);                    // body + surface patch
#[derive(Clone, Copy)]
enum Position { Root, In(Id), HeldBy(Id) }
#[derive(Clone, Copy)]
enum Region { Interior(Id), OutsideOf(Id) }
#[derive(Clone, Copy)]
struct Relief([i8; 8]);                  // bounded physical feature samples
#[derive(Clone, Copy)]
struct Surface {
    relief: Relief, hardness: u8, cohesion: u8, detail_scale: u8,
}
#[derive(Clone, Copy)]
struct TransferFn { loss: Bands, optical_permille: u16 }
struct Gate {
    ends: [Region; 2], lips: [Point; 2], opening: u8,
    shut: TransferFn, open: TransferFn,
    socket: Option<(Relief, bool)>,       // matching recess, bolt engaged
}
struct Bond { ends: [Point; 2], carrier: Id, strength: u16 }
struct Tool { abrasion: u8, light: u16, magnification: u8, hearing_gain: Bands }

#[derive(Clone, Debug, PartialEq, Eq)]
enum Due<R> { By(Tick), AtSignal(R, u32), OnDemand }
#[derive(Clone, Debug, PartialEq, Eq)]
enum Duty<R> {
    Pay { material: Material, units: Units },
    Deliver { body: R, to: R },           // credited transfer
    KeepAt { body: R, site: R },          // condition at a deadline
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Terms<R> { debtor: R, creditor: R, duty: Duty<R>, due: Due<R> }
enum Phase { Offered, Active, Discharged, Refused, Expired }
struct Agreement {
    terms: Terms<Id>, phase: Phase, offered: Tick, accepted: Option<Tick>,
    paid: Units, overdue_since: Option<Tick>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Index { Children(Id), Gates(Id), Bonds(Point), DueAt(Tick), Subscribers(Id) }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Slot {
    Pos(Id), Space(Id), Stock(Id, Material), Skin(Point), Gate(Id), Bond(Id),
    Tool(Id), Field(Id, Field), Counter(Id), Marking(Point), Agreement(Id), Grant(Id),
    Members(Index), Receipt(Content),
}
enum Value {
    Pos(Position), Space, Stock(Units), Skin(Surface), Gate(Gate), Bond(Bond),
    Tool(Tool), Field(i32), Counter(u32), Marking(Content), Agreement(Agreement),
    Grant { holder: Id, scope: Id, parent: Option<Id>, active: bool },
    Members(BTreeSet<Id>), Receipt(Content),
}
#[derive(Clone, Copy, Eq, PartialEq)]
struct Version { generation: u64, writer: Option<Content> }
struct Cell { version: Version, value: Option<Value> }   // retains tombstones
struct ReadSnapshot<'a> {
    base: &'a BTreeMap<Slot, Cell>, allow: BTreeSet<Slot>,
    used: BTreeMap<Slot, Version>,
}
impl<'a> ReadSnapshot<'a> {
    fn get(&mut self, s: Slot) -> Result<Option<&'a Value>, Slot> {
        if !self.allow.contains(&s) { return Err(s); }
        let c = self.base.get(&s);
        let v = c.map_or(Version { generation: 0, writer: None }, |c| c.version);
        self.used.insert(s, v);
        Ok(c.and_then(|cell| cell.value.as_ref()))
    }
}
struct AuthorizedVoice { score: Content, act: Content, proof_cut: Content }
enum Working { Press, Abrade }
enum Op {
    Speak(AuthorizedVoice), Inspect(Point),
    Place { body: Id, at: Position },
    Portion { material: Material, units: Units, from: Id, to: Id },
    Work { mode: Working, tool: Point, stock: Point, model: Option<Point> },
    Join { ends: [Point; 2], carrier: Id }, Stress { bond: Id, load: u16 },
    Aperture { gate: Id, opening: u8 }, Bolt { gate: Id, tool: Point, engage: bool },
    Force { site: Id, field: Field, value: i32 },
    Offer(Terms<Id>), Answer { offer: Id, accept: bool },
    Credit { offer: Id, transfer: Content }, Settle { offer: Id },
}
enum Medium { Sight, Sound, Touch }
enum Pattern { Profile(Relief), Bands(Bands), Motion(i16), Level(i32), Voice(Content) }
struct Signal { site: Id, at: Tick, medium: Medium, pattern: Pattern, scale: u16 }
struct Patch { slot: Slot, after: Option<Value> }
struct Change {
    command: Content, law: Content, at: Tick, actor: Option<Id>,
    reads: BTreeMap<Slot, Version>, writes: Vec<Patch>, emits: Vec<Signal>,
}
struct ObservationReceipt {
    event: Content, observer: Id, reads: BTreeMap<Slot, Version>,
    model: Content, draw: u64, previous: Content, visible_digest: Content,
}
```

Each body has exactly one `Pos(id)` row. A resident is a body with registered sensory and grasp capabilities. `Space(id)` makes a body's interior occupiable. `OutsideOf(bag)` resolves through the bag's current custody to its surrounding region, so carrying the bag moves its boundary. A doorway can instead have two fixed interior endpoints. `Point` is a private address for work and connectivity. Its sampled relief is a *value*. Many surfaces may yield the same value. A `Marking` references copyable pattern data on a surface. Copying consumes access and a destination substrate. No conservation exemption attaches to the substrate. Material, morphology, and dictionary symbols have separate namespaces. In particular, recognising the word “silver” gives nobody an account balance.

### Transition laws and the permitted writes

| Operation | Guard and effect in the candidate transaction |
|---|---|
| Place or take a portion | Trace holder/containment chains through tracked reads. A mover crosses a traversable gate, or reaches across an accessible boundary to grasp/deposit within reach. `HeldBy` requires a body that can grasp. Interior edges terminate at spaces. Reject cycles, dangling endpoints, and unreachable participants, including tools and templates. Move the body and its children as one subtree. `Portion(m,n,A,B)` requires distinct accessible accounts, `n > 0`, adequate stock and checked arithmetic. Debit and credit together. |
| Join, stress, open | Join consumes the availability of an accessible binding segment on a real carrier with appropriate cohesion. Attach its contact points and register the bond in both adjacency buckets. Positive-strength bonds constitute links. A closed gate can open only if its bolt is free and there is no intact restraint path between its lips. Check connectivity through dedicated restraint links, including internal continuity of binding segments. Applying load past a segment’s material threshold ruptures that link and alters the affected surfaces. A lower load can reduce its remaining strength. Surface damage and loose matter remain available for later inspection. A mere change of `opening` cannot repair a bond. |
| Press, abrade, fit | Contact between a raised surface and a softer one writes a quantized complementary relief, limited by compliance and contact resolution. Abrasion needs an abrasive tool harder than the worked surface and an accessible model for a copied form. It removes stock to an explicit swarf account and moves the relief toward a feasible cut under the model’s tolerance. A matching tool surface can engage/release a gate socket by complementary fit and tolerance. Re-engaging requires a closed gate. No controller may supply an arbitrary desired pattern. Fit, official authorization, and recognizing the tool remain independent. |
| Local fields and signals | A scheduled, versioned forcing can change a field of its declared dimension at a site. Only environmental authorities can supply forcings. Calibrated material data can translate a change in field/load into a `Stress` input. Quiescent conditions can be sampled as well as changes. Emit motion, changes of light/shape, sound bands, touch, or an uttered score from the actual operation and local state. A failed reachable attempt may emit effort and resistance with zero material writes. Distant invalid targets give no tactile evidence about their state. |
| Offer, answer, settle | An interpreted and authorized offer creates a **fresh** agreement with both parties and exact terms. Only the addressed counterparty can accept/refuse an offer, from a local token resolving the same offer and terms. The prospective debtor must assent, whether as issuer or respondent. Accepted terms are immutable. Credit a payment only alongside the successful commodity transfer to the creditor in the same transaction, or use a unique, unspent transfer receipt with the same parties/material. Cap credit at the outstanding amount. Delivery likewise uses a matching transfer. `KeepAt` samples location at its due boundary. A missed payment marks arrears while the unpaid principal remains collectible. An expired unaccepted offer has no principal. |

**Accounting.** The table has a single balance law for each commodity `m`. Sum `after − before` in a checked wide signed accumulator over **all changed** `Stock(_, m)` keys. Require zero, including on creation, splitting, melting, and retirement. Give any modeled exterior source/sink its own account. Genesis fixes the baseline. Counts of minted solid bodies and material mass are different invariants. Preallocate persistent bodies or derive fresh IDs from a command and output ordinal, allow creation only by authorized split/assembly from debited stock, forbid ID reuse, and retire only empty bodies after detaching all edges. A bag's contents contribute once to stock, independent of who holds it. Reliefs can be copied without debiting the original relief. Issuing a debt increases a claim and matching liability represented by *one* agreement. It does not mint the promised material.

The validator can check all materials with one function. It receives the coalesced stock changes from the kernel overlay, including carriers created or retired in this operation. Absent balances contribute zero.

```rust
fn balanced(changes: impl IntoIterator<Item = (Material, Units, Units)>) -> bool {
    let mut delta = BTreeMap::<Material, i128>::new();
    for (material, before, after) in changes {
        let total = delta.entry(material).or_default();
        let difference = i128::from(after) - i128::from(before);
        let Some(next) = total.checked_add(difference) else { return false };
        *total = next;
    }
    delta.values().all(|total| *total == 0)
}
```

**Footprints and atomicity.** Keep the map private to the kernel. A transition receives `get` and a staging overlay, including read-your-own-writes within a batch. Only the kernel constructs patches, indexes, receipts, and signals. Read the prior version for every written slot (including absence). Membership is itself versioned. Discover a region's children, incident gates, or all bonds at a point by reading the bucket, then the members. Resolving a moving enclosure also reads its holder chain. A relationship update replaces membership in the same commit. Inserts into a previously empty bucket invalidate an earlier negative search. Candidates are bounded by region, topology, or an explicit time window. For dynamic traversal, start with the named root slots, suspend on a required key, extend the declaration along the observed link or bucket, then rerun on the pinned basis. An invalid caller grant or resource limit aborts the operation. The planner has no raw-store iterator with which to make untracked choices.

Before publication, compare **every** recorded version (including tombstones) with the store, validate slot/value correspondence, reachability, conservation and social guards on the overlay, then install all writes, maintained indexes, and the event together. Failed validation discards the stage. Replaying an already committed command with the same digest returns its receipt. Reusing the nonce with different terms fails. Pin immutable material, field, and language catalogues by content hash. Mutable skills and tools require tracked slots. Canonically hash the whole request, pinned law/catalogue version, time, versioned footprint, writes, outcome, and emitted content. A `Receipt` is indexed by a precomputed command key and records the resulting event hash *after* hashing the change, avoiding a self-referential digest. Preserve the original point-in-time basis for delayed observations. A settlement worker reads due buckets and a versioned signal subscription for bell-relative deadlines. Clock advance processes every due boundary it crosses. Institutional grants can use the same guarded updates and delegation lineage. A grant is never an input to material fit.

**One path from stimulus to percept.** For each eligible observer, run a second snapshot on the event’s projection basis. Read source and receiver regions, boundary paths, ambient fields, held sensor characteristics, and the relevant observable surface patches. For example, accumulate band losses per path, compare received band energy with local noise, multiply optical transmittances and illumination, and quantize surface detail to the effective optical scale after magnification. Take the best permitted path per modality under a fixed public rule. Block touch across inaccessible boundaries. Use the same path law for bells, ice cracks, a snapping thread, and speech. A scored voice carries the existing phone lattice. Decode from the sampled signal including its degraded timing/prosody. An observer may record a short high-frequency crack with several candidate causes. A die impression below resolution yields an unresolved outline. Two different makers can produce visibly identical marks. Footprints of tests for missed observations remain engine-private. Only a successful sample appends a gap-free local sequence. No hidden event count, `Point`, `Id`, emitter category, participant’s intent, true source lattice, or `ObservationReceipt` crosses that boundary.

Record projected samples as modality, local cue index, measured feature bands and resolution. Downstream recognition assigns local tracks. The receipt records the projection’s own version dependencies as well as the generating event. A lantern placed after yesterday’s observation cannot improve it retrospectively. Conversely, changing the lantern *before* the observation can change the reading without changing the physical contents of the bag. A tool with the same optical gain as the loupe produces the same resolved detail at the same distance and light. For a concrete footprint, suppose the impression and the die remain untouched. Bringing a lamp into the yard writes its position and the yard’s membership bucket. A subsequent reading of the impression depends on that bucket, the lamp’s output, the gate state, the observer’s holdings, and the surface version. The original stamping event has no dependency on a lamp brought in later. An engine can now explain both why the mark exists and why Марфа could read it today.

### Constructing the examples

* **Mailbag.** Create a bag with a mouth gate, two surface patches on its lips, and an interior. Thread a cord segment between anchors, attach a portion of wax to the fastening and press a die into it. The fastening graph specifies which bonds actually restrain the lips. In one construction the wax bridges the closure, in another it merely bears a decorative imprint. Breaking decorative wax need never nick the cord. After someone severs the load-bearing path and rebinds it with fresh wax, the new relief and old frayed fibres can both remain. All portions, including scraps, still balance. “Counterfeit” requires an observed comparison and a warranted convention about the authorized mark.
* **Key.** Press one hard patterned surface into soft stock. Use that local pattern as a model for working a second body. Excess material goes into the swarf account. The socket tests the resulting relief. Coarse wax can yield a poor fit. Two adequate copies can open the same gate. Mechanical success alone identifies neither the operator nor the maker.
* **River and weather.** Give river ice water stock in solid form (its cohesion and surface properties encode the modeled phase) and joins between pieces. Apply the local load from a forcing, fracture a join, conserve the water stock, and project motion and sound separately on each bank. Disconnection can be evidenced without anybody having seen its cause. Rain intensity is a time-varying local field with observable impacts on a roof, a water surface, and the listening channel. A person under shelter can have excellent evidence for a noise increase and poor evidence for what caused it.
* **Debt.** Record an accepted `Pay { material: grain, units: 200 }` agreement. For this example the commodity catalogue defines one measure as 100 base units. Anchor its acceptance to last autumn using the town calendar. A receipt for 75 units makes 125 outstanding. A silver transfer affects a silver agreement and stock in silver units. It cannot silently discharge the grain debt at a narrator-supplied exchange rate. Conversion requires agreed new terms. The debtor, a creditor who saw the receipt, and a neighbor who heard of the loan have different grounds for reporting that balance.

Marriage, illness, and liturgy belong in typed domain vocabularies and resident histories. A particular institution can define the acts necessary to contract a marriage. A diagnosis needs a warrant beyond the observation of a symptom. A service has a place and interval. None of these needs a new branch in `Surface`, `ReadSnapshot`, or the channel. A new kind of physical coupling *does* require a physical law when it changes what can happen. An open vocabulary should not become a privileged “set any fact” instruction.

## IV. Start speech with something the resident can mean

### What today’s auditor checks

`UtteranceProposal` contains an authored `String`, a caller-chosen contour, and a mode. Honest mode supplies an evidence term but **no intended proposition**. Lie mode does have a base proposition and edit. `verify_utterance` synthesizes the string at SNR 26, requests six parses, and usually audits only `first()`. `AuthorizedUtterance` carries the outgoing lattice, one primary act, and a private grade. Residents receive that lattice through the channel and do not inherit its grade. This already puts the speech surface on the correct side of the listener boundary. It leaves the grammar free to erase a commitment before it reaches the speaker’s auditor. (`src/epistemic.rs:61–77,108–160,196–220,266–325`, `src/world.rs:1646–1688`.)

The parser is more interesting than “five-slot SVO” suggests. It scores stress-sensitive pronunciations across dialects, accepts nominative/accusative/instrumental cues and OVS, groups equivalent acts, distinguishes source from dubitative stance, and recognizes a rising ИК-3. Its semantic interpreter is a **clause-wide accumulator**. The first verb survives, the last ordinary object/place wins, prepositions disappear, and one `не` negates the whole frame. Two nominatives plus `мол` assign source and subject by list order. A refusal token wins over everything else. An ignorance token can turn a token sequence containing an assertion into `Evade`. One contour is chosen for the whole lattice. Thus, given the lexical sequence «погляди́м — Фёдор откры́л сунду́к», `interpret_tokens` yields `Evade` and the nonassertoric branch checks no warrant for the second clause. This follows from the two functions, independent of how often that sequence wins acoustically. (`src/russian.rs:1137–1207,1214–1243,1385–1406,1490–1561,1570–1637,1670–1759`, `src/phoneme.rs:1841–1863`, `src/epistemic.rs:256–264`.)

There are two distinct ways an unsupported detail can survive recognition.

* A witness to a completed action is checked for a canonical target/instrument in certain slots, but the check omits `place`. The attempt branch also omits instrument. Testimony compares predicate, polarity, subject, optionally object, and a coarse aspect relation. It omits **both** place and instrument, and drops the heard stance. If the speaker already knows the key and the shop as referents, “they say he opened the chest **in the shop with a key**” can inherit the posterior for “he opened the chest”. Knowing what a key is supplies no evidence that one was used. (`src/epistemic.rs:331–364,517–542,543–569,743–765`.)
* Matching report masses are pooled across sources. A Boolean remembers whether *any* direct parse contributed, and a single variable holds a named source. After pooled mass reaches 0.28, a weak direct branch can enable a named attribution using a separate voice threshold of 0.52. It never measures the joint mass for **this speaker asserting these words with this force and these qualifiers**. And `ThinIdentification` is a private grade, so a named, unhedged statement can sound just as certain downstream as a clear identification. (`src/epistemic.rs:20–28,117–125,500–515,726–732,748–765,771–796`, `src/town.rs:1789–1791,1817–1834`.)

Intentional deception also needs a stricter contract. `FlipPolarity` checks subject, predicate, object and reversed polarity, leaving aspect, place and instrument free. `FabricateFromKnownRefs` can return a logged lie with no episode anchor after the general referent checks and a special veto on `SealIntact`. The record says which edit the controller requested. It does not establish that this was the only change in the spoken claim. (`src/epistemic.rs:90–114,297–325,810–822,890–904`.)

### A resident language with typed scope and local evidence

Use an interned, sort-checked term language. Give a dictionary sense a typed relation signature, with stable argument roles (e.g. debtor, creditor, amount, effective interval). Add vocabulary by defining a relation, its argument sorts, any valid observational or institutional introduction rules, and its realization. Gossip may use a relation with no direct witness rule. The resident can hypothesize or report it. Introducing a relation into a content pack supplies no evidence that it holds. Here is the semantic interface in Rust. A private elaborator closes binders, checks signatures and units, interns nodes, and issues `Checked`. Raw syntax at the parser boundary has no authority.

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Sort { Person, Body, Site, Occasion, Interval, Amount, Performance, Agreement, Proposition }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LocalRef { track: u32, sort: Sort }       // scoped to one resident and log
struct Relation { name: String, roles: Vec<(String, Sort)> }
type Sense = u32;                                // index in a versioned public lexicon
type LocalCut = u32;
type ProofId = u32;                              // earlier node of this proof DAG
type RuleId = u16;

enum Term {
    Ref(LocalRef), Bound(u16),                   // de Bruijn index
    Quantity(Material, Units), Calendar(u32),    // interval known under a local calendar
}
enum TimeOp { At, During, Since, By }
enum Viewpoint { InProgress, Habitual, GeneralFactual, Bounded }
enum Source { Unresolved, Named(Term) }
enum Prop {
    ContentOf(Term),                            // only a proposition-valued term
    Atom(Sense, Vec<Term>), Not(Box<Prop>), And(Vec<Prop>), Exists(Sort, Box<Prop>),
    Time(TimeOp, Term, Box<Prop>), View(Viewpoint, Box<Prop>),
    Because(Box<Prop>, Box<Prop>),              // effect, asserted explanation
    Report(Source, Box<Prop>), Doubt(Box<Prop>), Discovered(Box<Prop>),
    Possible(Box<Prop>), Necessary(Box<Prop>),
    Believes(Term, Box<Prop>), Knows(Term, Box<Prop>),
    KnowsAnswer(Term, Box<Question>), WouldIf(Box<Prop>, Box<Prop>),
}
enum Question {
    Polar(Box<Prop>),
    Open { bind: Sort, body: Box<Prop>, presupposes: Vec<Prop> },
}
struct Fragment { seq: LocalCut, cue: u16, span: Option<(u16, u16)> }
enum Act {
    Tell(Prop), Ask(Question), Offer(Terms<LocalRef>), Answer(LocalRef, bool),
    Perform(Vec<Fragment>), Quote { source: Source, fragments: Vec<Fragment> },
    Clarify(Fragment),
}
enum Justification {
    Perceived(Fragment),                        // only the locally visible features
    Heard { token: Fragment, reading: u32 },    // addresses a packed forest at this cut
    Prior(u32),                                 // attested acquaintance, calendar, or public axiom
    Apply { rule: RuleId, inputs: Vec<ProofId> },
    Under { assumption: Prop, body: ProofId },   // scoped hypothesis; discharge required
    Contrast { earlier: ProofId, later: ProofId },
    Alternatives { model: u32, cases: Vec<ProofId> },
}
struct Judgment { conclusion: Prop, reason: Justification }
enum Edit { Negate, ReplaceActor(LocalRef), DropReport, ClaimResult }
enum Intent {
    Sincere { act: Act, support: Vec<ProofId> },
    Deceive { base: ProofId, edit: Edit, motive: u16 },
}
struct Checked { cut: LocalCut, act: Act, support: Vec<ProofId> } // opaque outside checker
```

A judgment is a **claim to check**. `Perceived` introduces what this cue discriminates at the selected resolution and time. `Heard` introduces “I heard what may be a report of P” with a source/force bound from that token’s forest. It supplies neither P nor an eyewitness. `Apply` instantiates a declared rule with sorted substitutions and verifies its conclusion structurally against all premises. The checker binds occurrences to local tracks and intervals. Equality of kind strings cannot unify two objects. New scope, units, participants, or instruments require a proof. Forgetting a supported detail is allowed only by a valid entailment in that context. Inside negation, dropping a modifier can *strengthen* the claim. Scope-preserving report composition yields “Кузьма says that Марфа says P.” Collapsing to an anonymous report can be a licensed weakening. Attributing it to a new named source requires independent support.

Two observations of the same mouth, closed then open, can license “it changed within this interval”. They need an identity/continuity warrant and establish no named opener. To infer absence, require coverage of a specified event and interval under which the person would have been detectable. Asserting a cause requires the causal relation itself as a warranted premise. A cough, a service bell, and an empty seat can each be reported while “she missed liturgy because she was ill” remains conjecture. `Contrast` can support a mirative when two temporally ordered warrants concern the same proposition with a genuine expectation revision. That rule works equally for a debt discovered to have been paid.

For Марфа, build `WouldIf(AtYardAtDusk(m), By(t, KnowsAnswer(m, WhoArrived)))`, where `WhoArrived` binds a person in “x arrived in the relevant interval”. The capitalized names here abbreviate typed applications. Under the supposition, change her location and recompute accessible sight/hearing according to the *speaker’s admitted model* of the yard. Hold the other stated background conditions fixed. In every admissible antecedent alternative, group histories by the view Марфа would have had by `t`. The answer (possibly a set of people) must be constant within each such group. Check the existence/uniqueness assumptions required by the chosen question reading separately. A lantern between dusk and `t` can change this result if she actually gets identifying evidence. For ordinary `Believes`, quantify over the agent’s accepted possibilities, which may exclude reality. Factive `Knows` additionally requires truth and adequate evidence in the modeled history.

Justify the coverage of a finite alternative model from public geometry, admissible entrants, observer acuity, prior acquaintance, and stipulated causal dependencies. An assumption about Марфа’s location supplies no access to her real log. A resident cannot pass the checker two favorable worlds and declare the list exhaustive. `Alternatives` checks a partition or exhaustive finite domain derived from visible premises and public rules. Empty antecedent, unbounded alternatives, or an incomplete proof yield “undetermined” for this fragment. The two coat-equivalent arrivals refute the *specific knowledge* conclusion while leaving “she could have seen someone” open. Assumptions disappear at discharge. Neither antecedent nor consequent enters actual memory as fact.

For a marriage rumour the lexical sense of «собирается замуж» could introduce `IntendsMarriage(m)`. A witness who heard Дуня assert that Марфа is planning to marry obtains `Report(Named(d), IntendsMarriage(m))` if voice and content resolve together. Hearing Дуня ask «Марфа собирается замуж?» instead yields a question token. Neither token proves a wedding, and the first supplies no groom or date. This distinction matters before any rule for marriage ceremonies exists.

A checked plan carries a full speech act, including presuppositions. “Did he come?” carries no premise that he came. “Why did he miss liturgy?” presupposes the missed service. Its open question binds a proposition-valued reason in `Because(missed, ContentOf(Bound(0)))`. If absence has no warrant, the resident can ask whether he attended. For deliberate lies, verify the base, apply exactly one authorized tree edit, require local provenance for every substituted term, and store base, transformed commitment, cut, motive, and dependencies privately at commit. For a sincere uncertain identification, express uncertainty *in the act* (e.g. «кажется, Никита»). A private confidence badge cannot qualify audible words for another resident. Speaker planning, lexical choice and repair use only the sealed-off resident API. Fixed public rules, equivalent local histories and identical local randomness must give the same distribution of plans even if the hidden culprit changes.

### Realization and parsing of Russian

The realizer receives `Checked`, discourse focus, and a dialect. Build a dependency tree with lexical senses, selected aspectual lexemes, argument government, agreement, adjunct attachment, clause boundaries and information structure. Inflect it and assign prosodic phrases **before** making phones. Reuse the current clitic grouping, assimilation, dialectal reductions, arc duration, and pitch machinery (`src/russian.rs:292–336,414–439,480–512,594–628,656–676,679–774`). A stress-marked spelling can be an editor view or an adapter for the current phonology. It has no place in an honest speaker’s input contract.

```rust
enum Case { Nom, Gen, Dat, Acc, Ins, Prep }
enum Gender { Masc, Fem, Neut }
enum Number { Sg, Pl }
enum Tense { Past, Present, Future }
enum Mood { Indicative, Imperative, Conditional }
enum Aspect { Perfective, Imperfective }
enum Cat { Noun, Verb, Adjective, Adverb, Particle, Preposition, Complementizer }
struct Features {
    case_: Option<Case>, gender: Option<Gender>, number: Option<Number>,
    person: Option<u8>, tense: Option<Tense>, mood: Option<Mood>, aspect: Option<Aspect>,
}
enum SlotForm { NP(Case), PP(u32, Case), FiniteClause, IndirectQuestion, Infinitive }
struct Argument { role: u16, form: SlotForm, sort: Sort, optional: bool }
struct Lexeme {
    lemma: u32, sense: Sense, cat: Cat, paradigm: u16, accent_class: u16,
    aspect: Option<Aspect>, aspect_partner: Option<u32>, args: Vec<Argument>,
}
enum Attachment { Argument(u16), Time, Cause, Negation, Report, Focus, Condition }
struct Phrase { head: u32, morph: Features, dependents: Vec<(Attachment, Box<Phrase>)> }
struct Accent { word: u16, nucleus: u16, pitch_target_st: i8, boundary_after: bool }
struct Score { words: Vec<(u32, Features)>, accent: Vec<Accent> }
```

1. **Roles and case.** For “Марфа owes Кузьма two puds of grain”, realize «Марфа должна Кузьме два пуда зерна». The debtor controls feminine singular `должна`, the creditor is dative, the quantity phrase governs the noun forms. «С прошлой осени» attaches to the duration of the debt. Moving «Кузьме» to topic position preserves the role. In parsing, a syncretic form supplies several feature bundles until government and agreement constrain them. A lexeme may have several valencies. A place following `в` with accusative can be a goal, with prepositional a location. Discarding `в` here would erase part of the meaning.
2. **Aspect and negation.** A bounded accomplishment plus evidence for its result can license «вернул зерно». «Возвращал зерно» also has a general-factual reading in suitable contexts. Imperfective is not a synonym for failure, and seeing effort does not establish an unbounded negative. Use «пытался открыть» for witnessed effort and «к тому времени ещё не открыл» for a supported negative result by a deadline. Store tense, lexical event type, viewpoint, scope, and interval separately. «Не Марфа вернула зерно» negates a focused constituent and can presuppose a return. «Марфа не вернула зерно» denies a return within the relevant interval. Give them different trees and presuppositions.
3. **Particles, complements, and questions.** «Говорят, Марфа не пришла» has negation inside a report. «Не говорят, что Марфа пришла» makes a claim about reporting. «Марфа, мол, заболела» needs a discourse antecedent for the attributed voice. Nominative position alone need not identify the source. `якобы`, `может быть`, and `оказывается` operate over attached clauses with different evidential commitments. «Кто пришёл?» binds a person and requests an answer. «Марфа знает, кто пришёл» embeds that same question under knowledge. «Она пришла?» can carry a polar reading by focus and pitch alone. `ли` supplies another construction. Model the alternatives when a pitch rise is masked. In «если бы …, она бы уже знала …», the two clauses, clitic hosts, relative time and embedded question each retain their own scope.
4. **One grammar in both directions.** Specify constructions as typed relations between a mother category/meaning and its daughters, with unification equations for role, case, agreement, binding and scope. For the predicative construction `Predicate → должна NP[dat] NP[quantity]`, the semantic action fills creditor and amount only after the valency unifies. Nominative agreement in the containing clause fills debtor. `CP → кто VP[gap:person]` returns a question term. An interrogative root requests it, while a verb selecting `IndirectQuestion` consumes it. A weighted morphological transducer maps lemma/features to inflected phones and stress, including irregular forms and mobile accent. Intersect its reverse with the timed lattice and build a packed chart keyed by span, category, features, scope and bindings. Equal acoustic paths with distinct semantic commitments remain distinct. A full interpretation must account for every clause and audible span. Unknown words/attachments survive as unresolved analyses. For generation, traverse the same licensed constructions from their semantics, choose focus and nuclear accents, then synthesize. This gives learner input and resident output shared semantics without requiring a learner to choose menu verbs.

### Multi-parse non-escalation at the mouth and ear

The current `ParseDistribution` is a useful API shape, but its numbers cannot carry a proof of non-escalation. It prunes word-sequence beams, takes maxima across some pronunciation matches, groups interpreted acts, truncates the acts to `max_hyps`, and **then** computes the normalizer over the survivors. `unresolved_mass` is the complement of a budget derived from intelligibility and fit. It is not an upper bound on all discarded competing meanings. On the acoustic side the CTC extractor uses the geometric mean of per-span retained fractions, and the channel’s retained fraction is a survival/SNR heuristic. `verify_utterance` also never asks how much posterior mass the winning honest reading has. (`src/russian.rs:1314–1327,1350–1405,1421–1436,1474–1487`, `src/phoneme.rs:1241–1279,1497–1519`, `src/epistemic.rs:203–220,266–294`.)

Use two checks. **At the mouth**, every commitment that the planned utterance licenses under the supported grammar needs a warrant or the exact logged lie edit. **At the ear**, the receiver can be mistaken. Subsequent claims about the reading or the speaker require support from that receiver’s percept. The current noisy-channel path mixes the observer ID into its seed and samples the emitted phone inside each recipient’s transmission. Two people can therefore be assigned different source phones before receiver noise even applies. Sample a single performed path and source prosody per speaking event, then sample each receiver independently conditional on that performance. Holding geometry and noise fixed, a silent observer joining the room should never change the realized source phones. (`src/world.rs:1602,1646–1656,2126–2131`, `src/phoneme.rs:1356–1361,1381–1423`.) A guarantee about planning cannot prevent a listener from hearing another word. Conversely, a noisy listener cannot extract the producer’s checked plan to resolve a doubt. Both checks apply to presuppositions, embedded clauses, an agreement’s terms, and the difference between quotation and endorsement.

```rust
struct Reading {
    act: Act,
    voice: Option<LocalRef>,                    // joint hypothesis in this listener's space
    presuppositions: Vec<Prop>,
    interpretation: u32,                       // scope, anchors, and source bindings
}
struct Branch {
    reading: Reading,
    mass_floor: u32,                           // unconditional millionths, rounded down
}
struct Forest {
    branches: Vec<Branch>,
    residual_ceiling: u32,                     // unknown, pruned, or unallocated mass
}
enum Uptake {
    HeardSound(Fragment),
    Ambiguous { token: Fragment, alternatives: Vec<u32> },
    Supported { token: Fragment, conclusion: Prop, lower_mass: u32 },
}
enum RenderDecision { Speak, Rephrase, RequestClarification }
```

* **Define the probability space.** A finite acoustic/grammar model generates disjoint joint hypotheses over realized paths, segmentation, lexical senses, force, reference and voice. Alternative analyses and an explicit unknown/noise branch share the same mass. Sum disjoint derivations of equivalent readings once, or pack correlated alternatives so the same path is never counted twice. For retained joint weights `wᵢ` and an upper bound `U` on all omitted weight in the same units, `wᵢ/(Σw + U)` is a lower posterior bound. An exhaustive finite chart gives an exact denominator. Round down and put the rest into residual. If pruning has no defensible bound, mark the affected span opaque, with up to unit residual. Neither top-k display nor a second encounter with a copy of the same rumour creates evidence. Under a new dialect model, preserve the original percept and the model version used for each interpretation.
* **Define the commitment test.** Interpret the planned, pre-channel score under the declared grammar and supported dialect profiles. Arbitrary corruption after emission is handled at uptake. Write `C(h)` for the typed acts, asserted contents, presuppositions and institutional effects of a reading. Compute the allowed conclusions from the speaker’s checked proof term under scope-preserving rules. A strict renderer accepts only when every reachable grammatical reading’s commitments are licensed and the intended act is expressible by the result. Multiple synonymous forms or multiple warranted meanings may pass. A finite generator can certify a bounded phrase by exhaustive inverse parsing, or by proving a packed forest’s common commitment envelope covers every branch. Any unexplained span that could contain an extra assertion blocks this certificate. Rerender with a disambiguating phrase from the same warrants, ask a genuine question, or withhold the assertion. Pure acoustic erasure with certified absence of further commitments is harmless. Treating an arbitrary open-Russian string as harmless because the grammar failed to parse it would reopen the leak.
* **Use mass for uptake, with the policy stated.** For a candidate `q` sum the *lower* masses of joint branches that entail “an assertion of at least this content with this source and stance was heard”. A question about `q`, an unbound voice, a denial, and unsupported added details contribute zero to the corresponding stronger claim. A cautious listener may report a qualified interpretation at a specified threshold. Keep the uncertainty in the utterance and in its warrant. To vouch that the heard content was unambiguous, require all live readings, including possible residual, to support it. The weaker “I couldn’t tell whether X or Y” remains available from an ambiguous token. Confidence in what was said is never confidence in its truth. A permissive emitter with an allowed error budget `ε` could cap the **sum** of unlicensed mass plus opaque residual at `ε`. It would provide a probabilistic guarantee only. Use strict emission for the stated non-escalation goal and strict agreement on all binding terms for institutional writes.

**A hand-worked hearing.** Suppose the listener’s alternatives for «Лука выходил» are 0.46 for *выходи́л* (was going out), 0.38 for *вы́ходил* (nursed to recovery, with a contextually supplied patient), 0.06 for a polar question, and 0.10 unresolved. These are illustrative weights, not results of running the prototype. Both lexical readings exist in the present code (`src/russian.rs:1025–1027,1772–1805`). If both assertoric readings are live on the emitted form, a speaker who witnessed only the departure must rephrase under the strict emission check. If the second reading arises only after masking at this listener’s window, the original authorization stands and the listener’s warrant weakens. «Я видел, как Лука уходил» supplies an alternative if the first-person witnessing, identification and activity are warranted. The listener to the *original* token can ask «Он уходил или кого-то выхаживал?» Neither the 0.46 branch nor its ratio to 0.38 warrants “Лука вылечил больного”. A joint voice-and-assertion mass of 0.04 for Марфа stays 0.04 even if anonymous branches support the same proposition at mass 0.80. The same accounting handles a dialect merger of consonants and ИК-1/ИК-3 confusion. Losing the focus rise may leave an assertion and a question competing even when all the words agree.

**Performance has two kinds of fidelity.** A performer selects local fragments by percept sequence, cue and span. A score is sampled or reconstructed from those *heard* phones, stresses and rhythm, with optional lexical substitutions based on the performer’s own repertoire. Store the new performance as a new event with the used fragment receipts as private parents. Two variants can share a local parent, and a later performance can draw on both. Measure metre, rhyme and distance as properties of the performances. A verse quoted as verse commits the speaker to performing or attributing it. Any separately asserted factual content still needs a warrant. If a socially consequential line might be heard as the speaker’s own assertion or promise, mark the quotation boundary audibly or clarify it. Mere written quotation marks do no acoustic work. An unknown lyric can survive as an opaque acoustic fragment in memory. A certified quoted-performance frame can replay it as a quotation if the frame encloses the whole fragment and licenses no unexamined assertoric escape. Learning new words in it later produces a new local interpretation. A charm’s response can be a content rule of an institution or site that receives the performance, reads local transmission history, and responds to its audible pattern. A wear rule based on circulation needs specified recipients and receipts. Global popularity is unavailable to a resident by default. This preserves the possibility in `sources/15-astra-games.md:5–15` of reconstructing a lost version from two damaged traditions.

## V. A replacement path through the running design

1. **Make the existing pledge mean what it says.** For the existing shop obligation, have Пётр ask Никита to take the bag to the shop by the first bell. Give the offer one typed set of terms. Both the physical binding and the spoken realization consume that set. The reply references the locally heard offer. Ambiguous destination, missed deadline phrase, or «ладно» with two live offers leaves the contract unaccepted until repaired. Preserve a *warranted report of the disagreement* if the participants came away with different interpretations.
2. **Move the station materials out of the kernel.** Build the bag, cord, two dies and two keys from the schema above. Keep the station as a production using those primitives. A decorative stamp and a load-bearing seal then yield different opening outcomes, and moving a lamp changes the appropriate observation receipt. Recover the familiar bare-eye/loupe difference without a seal-specific visual cue.
3. **Change the source of a spoken line.** Rebuild one observation → uncertain identification → reported assertion chain from checked local terms. Preserve time, object track, source, stance, and force through rendering, hearing, and retelling. Store only the leaves actually used in the proof as its evidential parents. Make a new performance from the hearer’s score. The original text can remain in the author’s inscription without becoming the hearer’s memory.
4. **Let ordinary town business exercise the same path.** A grain delivery reduces a balance. A person on the other bank can hear about it, misidentify the payer, ask who paid, and later discover that a different debt was settled. The physical transfer, institutional credit, public noise, local belief, and correction have different authors and different evidence. Their relationships are precisely what generate conversation. The architectural payoff is that the scene needs grain, names, language and circumstances as content. The same perception and testimony rules handle the rest.

<!-- Reviewer: Kimi (Wave 1 Russian phonetics, aspect, ИК, xenomarkers & metre review) -->

# Russian phoneme-lattice edge cases in `gorodok`

## Central consequence of the design

A Russian lattice is not a noisy spelling of a unique underlying sentence. Final devoicing, vowel reduction, optional juncture, dialect, ellipsis, free word order, and evidential scope all make the underlying linguistic form genuinely underdetermined. The safe architecture is therefore **joint, weighted inference** over:

1. acoustic paths;
2. word and clitic boundaries;
3. dialectal and allophonic derivations;
4. lexical identity and stress;
5. morphology, aspect, and syntactic roles;
6. phrasing, intonation, and information structure;
7. evidential scope and typed speech act; and
8. lineation and metre where relevant.

A 1-best G2P string, a 1-best CTC path, or even a phone lattice with deterministic attachment rules will eventually manufacture knowledge that the listener did not hear. Every distinction that changes `aspect`, polarity, event roles, `EvidentialMarker`, evidential scope, or `Assert` versus `Ask` must remain in the returned `LatticeParseHypothesis` distribution. The audit threshold must apply to that **whole typed hypothesis**, not merely to a proposition after uncertain features have been discarded.

## 0. Representation prerequisites

These are not cosmetic improvements; several linguistic rules cannot be represented correctly without them.

### 0.1 Zero-width boundaries must be real lattice alternatives

Russian prepositions and clitics often have no acoustic space around them. Conversely, an autonomous word can be pronounced in close juncture with the next one. The current strict requirement that successive nodes increase in frame number makes a zero-width `#` or `||` arc awkward or impossible and risks treating every boundary as if it consumed audio.

**Rule:** represent `#` and `||` as weighted labels on acoustic arcs/nodes, or permit topologically ordered epsilon arcs with nondecreasing times. Boundary presence, absence, and strength need posterior mass. Do not require a pause for a word boundary, and do not insert a word boundary at every space supplied by a synthesizer.

### 0.2 One median pitch and one slope per phone cannot encode ИК-1…ИК-7

The later constructions depend on multiple tonal centres, pre-nuclear and post-nuclear movement, high plateaus, phrase-finality, and sometimes more than one nucleus. A single `pitch_st` and `pitch_slope_st` can distinguish a rough local rise from a fall, but not the full construction.

**Rule:** retain a frame-aligned, voiced-region-aware `f0` track (or an equivalent contour basis), syllable/nucleus spans, pause and phrase-boundary features, local duration, and energy. Classify a contour over the whole intonational phrase, normalized to the speaker's baseline and pitch range. Gaps on voiceless consonants must not become artificial pitch jumps. The illustrative `-3.5 st` and `+5.5 st` values in `DESIGN.md` are prototype priors, not universal decision thresholds.

### 0.3 Do not average paths before syllabifying or parsing

Two paths can have different numbers of vowel nuclei, different word divisions, and different metres. A posterior-weighted “average syllable sequence” need not correspond to any utterance.

**Rule:** enumerate or dynamically program over complete path/segmentation/lexical hypotheses, score each one, and marginalize only at the requested output variable. Merge equivalent paths with log-sum-exp. Never sum raw posterior probabilities or independently pick the locally best phone, stress, and scope.

### 0.4 Phonology and stress require a feedback loop

Vowel reduction depends on stress and morphological identity, while stress and lexical identity are partly inferred from vowels and prosody. Boundaries affect voicing, while phonemes help locate boundaries.

**Rule:** compose weighted acoustic, phonological, lexical, and prosodic transducers rather than running an irreversible pipeline of independent guesses. It is valid for a candidate lexical parse to supply the stress environment under which its phone path is scored.

### 0.5 `Direct` is an evidential commitment, not proof of eyewitnessing

The absence of `мол`, `говорят`, or `якобы` does not linguistically prove `Witnessed`; it can mark a vouched assertion backed by either witnessing or valid deduction. The parser must not invent backing. `EpistemicAuditor` separately determines whether the speaker's log supports the asserted backing.

---

## 1. Sandhi and word/clitic boundaries

### 1.1 Prepositions and clitics form variable phonological words

The proclitics `в, к, с, со, под, над, от`, particles such as `бы, ли, же`, and xenomarkers can be tightly attached to their hosts. Stressless monosyllabic prepositions may share a syllable and accentual domain with the host. Close juncture can trigger the same assimilations as word-internal clusters.

A deterministic space-based tokenizer fails on both directions: it may insert a boundary where assimilation applies, or remove one between autonomous words where close-juncture assimilation is only optional.

**Rule:** build candidate accentual/phonological words independently of orthographic spaces. Allow strong close-juncture rules across proclitic–host and host–enclitic boundaries; make assimilation between autonomous words rate-, style-, and phrase-dependent. A pause or major prosodic boundary blocks ordinary regressive assimilation.

Some idioms attract stress onto a preposition (`на́ воду`, `на́ гору`, `за́ город`). This is not a general rule for every `на + noun` phrase.

**Rule:** store such stress retraction as lexicalized construction variants. Otherwise retain the host's lexical stress and the preposition's clitic status.

### 1.2 Final devoicing is domain-sensitive

At an utterance or pause boundary, final voiced obstruents normally devoice: `хлеб` ends in `[p]`, `сад` in `[t]`. A naive G2P that always voices written `б/д/г` fails; one that devoices every word-final obstruent even before a voiced obstruent also fails.

**Rule:** apply final devoicing at the end of the relevant phonological domain, with pause and phrasing as evidence. Before a following voiced obstruent, regressive voicing can instead preserve or create voicing. A following vowel or sonorant does not trigger regressive voicing, although word-final devoicing can still apply according to the word/domain boundary and close-juncture variant. Keep both underlying voiced and voiceless lexical candidates when only the neutralized phone is audible.

### 1.3 Regressive voicing assimilation has exceptions and can cross boundaries

Obstruent clusters generally assimilate regressively to the following obstruent. Thus a voiceless preposition-final consonant can voice before a voiced obstruent (`к другу`), and a voiced obstruent can devoice before a voiceless one. The process can propagate through a longer obstruent cluster.

Crucially, Russian `/v, vʲ/` usually does **not** trigger voicing of a preceding obstruent, although `/v/` can itself be a target of devoicing. Sonorants and vowels likewise do not trigger ordinary obstruent voicing. Treating every voiced segment as a trigger incorrectly voices consonants in phrases such as `к вам` or `к Ивану`.

**Rule:** use the following *obstruent* as the trigger, with explicit `/v, vʲ/` and sonorant exceptions. Resolve the cluster right-to-left. Make application across autonomous-word boundaries gradient and phrase-sensitive; do not apply it across a pause. Preserve neutralized alternatives: surface `[t]` can correspond to underlying `/t/` or `/d/`.

### 1.4 `/ɡ/` does not have one devoicing output

Standard final `/ɡ/` commonly devoices to `[k]`, but lexical items such as `лёгкий` and `мягкий` have `[x]` before a voiceless consonant; pronunciations of `Бог`, interjections such as `ага`, and dialectal forms introduce further `[ɣ]/[x]/[ɡ]` variants. Southern `[ɣ]` changes the expected devoicing pattern, commonly yielding `[x]` rather than `[k]`.

**Rule:** condition `/ɡ/` realization on dialect, lexical item, position, and following context. Include `[ɡ] ~ [ɣ]` and final/pre-voiceless `[k] ~ [x]` alternatives where licensed. Never “correct” every `[ɣ]` to `[ɡ]`, or every devoiced `/ɡ/` to `[k]`.

### 1.5 Palatalization is phonemic, assimilatory, and easily destroyed by muffling

`мат` and `мать`, `был` and `бил`, and `угол` and `уголь` show that palatalization can distinguish lexical items. A channel that simply spreads `[tʲ]` onto `[t]` can therefore change the object or event being reported. Learner loss of palatalization creates the same ambiguity without channel noise.

Palatalization assimilation within clusters is not an exceptionless rule that every consonant becomes soft before every soft consonant. Its strength depends on place of articulation, particular cluster, morphological boundary, dialect, and speech style. Spelling `ь` also does not guarantee softness after historically hard sibilants.

**Rule:** retain hard and soft candidates wherever the acoustics permit them. Encode palatalization assimilation as context- and lexicon-specific weighted rules, not global substitution. Lexical entries must distinguish inherently hard `ж, ш, ц` in the relevant standard norms from genuinely soft consonants. `ч` and the standard long soft realization of `щ` require their own entries rather than generic sibilant rules.

### 1.6 Place/manner assimilation, affrication, and length are not orthographic concatenation

Sequences of sibilants and dental consonants can assimilate or fuse. `сшить`, `счастье`, and related `с/з + ш/ж/щ/ч` environments produce long or assimilated sibilants; dental stop-plus-fricative sequences can affricate. Across a close boundary, two identical or similar consonants may yield one long consonant, while in another style they remain separable.

A naive parser can turn one long consonant into two phonemes, split an affricate incorrectly, or insert a spurious syllable. CTC repeat collapsing can also destroy duration if implemented naively.

**Rule:** provide lexical and close-juncture rules for sibilant assimilation and affrication, with variants where modern norms differ. Represent length explicitly (`ː` or a structural duration feature), and preserve total duration when collapsing repeated CTC frames. Permit gemination and degemination candidates across morpheme and close word boundaries, scored by duration and boundary strength. An affricate must have a coherent internal representation rather than being freely resegmented as arbitrary `[t] + [s]`.

### 1.7 `и` becomes `[ɨ]` after a hard consonant in close juncture

In forms such as `к Ивану`, `от Иры`, or `с Игорем`, initial `/i/` can be realized as `[ɨ]` after a preceding hard consonant. After a soft consonant or a pause, `[i]` remains available. This is a boundary-sensitive allophonic rule, not evidence for a different name.

**Rule:** when a candidate close-juncture host ends in a hard consonant, compose `/i/` with an `[ɨ]` alternative; retain `[i]` with an open-juncture/pause analysis. Do the same within relevant prefix/root environments. Do not globally equate `[i]` and `[ɨ]`, since elsewhere their contrast carries lexical and accent information.

### 1.8 Vowel reduction is not vowel deletion

Unstressed `[ə]`, `[ɐ]`, `[ɪ]`, and reduced variants of function words remain syllabic nuclei. Fast speech can genuinely delete or merge segments, but a naïve reducer that drops every reduced vowel destroys both lexical parsing and metre.

**Rule:** keep a nucleus for every realized syllabic vowel, however reduced. Add deletion/contraction paths only with acoustic and duration support and an explicit fast-speech penalty. Clitic lexemes need reduced allomorphs: searching only for citation-form `мол`, `бы`, `говорят`, or `оказывается` will miss fluent speech.

### 1.9 Some letter-to-sound exceptions are morphological or lexical, not general rules

A naïve G2P will also fail on:

- `что` and `чтобы`, normally with `[ʂ]` in the standard pronunciation rather than a mechanical `[tɕ]` for every `ч`;
- genitive `-ого/-его` with `[v]` in the appropriate adjectival/pronominal endings, but not in every orthographic `го` (`много` is not thereby pronounced with `[v]`);
- items such as `сегодня`, `здравствуйте`, `сердце`, `солнце`, `чувство`, with lexicalized consonant loss or cluster simplification;
- `ё`, which is often unmarked in orthography and cannot be restored reliably without lexical stress;
- foreign names, recent loans, abbreviations, and non-assimilated pronunciations.

**Rule:** use morphologically indexed lexical exceptions and pronunciation variants, not one-off global substitutions. Out-of-vocabulary material must receive an `<unk>` pronunciation/lexical budget; it must not be forced into the closest town noun.

---

## 2. Vowel reduction and dialect must remain hypotheses

### 2.1 Аканье neutralizes `/o/` and `/a/`; it does not identify the original vowel

In the Moscow-style pattern described by the design, unstressed `/o, a/` after hard consonants typically have a stronger `[ɐ]`-like realization in the first pretonic position (and in relevant absolute-initial contexts) and a weaker `[ə]`-like realization in many other positions. Exact quality varies with position, consonantal environment, style, and speaker.

Consequently, a heard `[ɐ]` or `[ə]` does not uniquely recover `о` or `а`, and a first-pretonic rule must not be applied uniformly to every unstressed vowel.

**Rule:** condition reduction on a stress candidate, distance from the stressed nucleus, absolute word position, preceding/following consonant, and phrase style. Map reduced arcs back to all lexically compatible `/o/` and `/a/` hypotheses. Do not store a single recovered orthographic vowel.

### 2.2 Иканье is not “every unstressed `е/я` after a soft consonant becomes `[ɪ]`”

The standard and dialectal facts vary by pretonic versus other positions, following vowel/consonant, word-final position, and the particular vowel phoneme. After hard sibilants or `ц`, unstressed `/e/` can instead have an `[ɨ]`-like realization. Some speakers retain a more open `[e]`-like quality (*еканье*). Word-final reduced vowels need not match first-pretonic `[ɪ]`.

**Rule:** use separate allophonic tables for at least first-pretonic, other pretonic, posttonic, and word-final positions, crossed with preceding hard/soft consonant and dialect. Include `[ɪ]`, `[ɨ]`, `[ə]`, and more open `[e]/[æ]` competitors only where the profile allows them. Do not use the simplified line in `DESIGN.md` as a universal rewriting rule.

### 2.3 Оканье makes unstressed full `[o]` linguistically normal

Under *оканье*, unstressed `/o/` remains distinct from `/a/`, often as `[o]` or `[ɔ]`. If prominence scoring treats full vowels as stress evidence, every such unstressed `[o]` becomes a fake metrical ictus. If a Moscow-normalizing parser rewrites it to `[ɐ]`, it destroys accent and potentially lexical distinctions.

**Rule:** under `NorthernOkanje`, retain unstressed `/o/` as a first-class derivation. Vowel fullness may correlate with prominence only after conditioning on dialect and lexical stress; it must never determine stress alone. An unreduced `[o]` can support Northern speech, a learner error, careful citation speech, or actual stress, and those interpretations should remain separate.

### 2.4 Яканье can mimic stress and cross the expected иканье categories

Strong Southern *яканье* can produce open `[æ]/[a]`-like vowels in pretonic syllables after soft consonants, especially immediately before the stressed syllable. Other positions vary by dialect. This can make an unstressed syllable louder or more full than a Moscow parser expects.

**Rule:** model strong and weak *яканье* as position-specific weighted variants, not as generic vowel fronting. Retain both the open-vowel dialect derivation and competing lexical/stress parses. Metre scoring must not equate an open pretonic vowel with an ictus.

### 2.5 Southern `[ɣ]` changes both lexical matching and channel neighbourhoods

A Southern speaker's `/ɡ/` may be fricative in positions where a standard speaker has a stop. Physical attenuation affects stops and fricatives differently, so a context-independent “articulatory neighbour” substitution can assign the wrong probabilities. Final devoicing may yield `[x]`, merging with original `/x/`.

**Rule:** generate `/ɡ/ → [ɣ]` under the dialect before transmission, then apply the actual channel model to the resulting manner of articulation. Keep `/ɡ/`, `/x/`, and where acoustically warranted `/k/` lexical derivations alive. Dialect should be a posterior over speakers/utterances, not a permanent resident ID fact: accommodation, quotation, and code-switching can change it mid-conversation.

### 2.6 Dialect and learner error must not be collapsed into one “bad pronunciation” score

Northern `[o]`, Southern `[ɣ]`, standard reduction, and learner unreduced `[o]` can carry social/indexical information without changing the intended proposition. Conversely, learner palatalization loss or misplaced stress can change the best lexical parse.

**Rule:** separate acoustic/lexical parse confidence from pronunciation deviation. Do not normalize accent away in the stored percept, do not infer truthfulness or identity from accent, and do not penalize a dialectally valid path merely because it differs from Moscow G2P.

---

## 3. Stress-minimal pairs and aspect

### 3.1 Lexical stress is not recoverable from letters or from pitch height alone

Pairs such as `за́мок` “castle” versus `замо́к` “lock”, `му́ка` “flour” versus `мука́` “torment”, and `а́тлас` “atlas” versus `атла́с` “satin” can share segments after reduction while differing in stress. Mobile paradigms add forms such as `вода́` versus `во́ды`. Compounds can have secondary stress, and phrasal nuclear accent is a separate phenomenon.

**Rule:** lexical entries need full stress-marked inflectional paradigms, including mobile stress and secondary-stress variants. Score stress jointly from the lexicon, vowel quality, duration, energy, and `f0`, with phrase-accent location as another variable. Never assign stress to whichever vowel has the highest raw energy or pitch.

### 3.2 Some aspectual forms are distinguished primarily by stress

Standard examples include `отре́зать` (imperfective) versus `отреза́ть` (perfective), and `вы́сыпать` (perfective “pour out”) versus `высыпа́ть` (imperfective). Related finite forms can inherit the distinction. In noise, reduction and weak prosody may make only the stress pattern distinguish an attempt/process from a bounded completed event.

**Rule:** store aspect in the stress-marked lexical entry, not merely in a prefix table. Preserve competing aspect hypotheses whenever acoustic/prosodic evidence does not separate them. Do not silently select a parse by picking the more common lexeme: the legal consequence is exactly the feature that must remain uncertain.

### 3.3 Prefixes do not mechanically imply perfective, and suffixes do not mechanically imply imperfective

The same prefix can create a resultative perfective, a delimitative perfective, or a lexical item with a new meaning. Biaspectual verbs such as `велеть`, `ранить`, `казнить`, and often `обещать` require syntactic and temporal context. Present-tense morphology on a perfective verb commonly has future reference, while an imperfective future can use `быть` plus infinitive.

**Rule:** lexicalize aspect as a property with allowed values `{IPFV, PFV, biaspectual}` and derive its interpretation together with tense, mood, negation, and adverbials. Biaspectual entries need context-conditioned alternatives, not an arbitrary default.

### 3.4 Perfective does not always mean a durable resultant state

The design's result-boundary test is appropriate for `открыл`, `взял`, or `сломал`, but delimitative perfectives such as `поработал`, `постоял`, or `почитал` bound an activity without necessarily creating a persistent new object state. “Reached an internal result boundary” is therefore too narrow as a universal semantic definition.

**Rule:** distinguish at least resultative accomplishment/achievement from delimitative and other bounded perfectives. A direct perfective assertion requires evidence for the relevant bounded event/result, not an invented `S_post` for every verb. For an aspectual audit, store the verb's lexical event template and what perception would count as completion.

### 3.5 Imperfective does not entail “unfinished”

`Он открывал дверь` can describe an ongoing process, repetition, an attempt, a general-factual completed opening, or an annulled result. Negation sharpens the distinction: `Он не открывал дверь` commonly denies relevant opening events/engagement, while `Он не открыл дверь` denies successful completion and may still be compatible with attempts.

**Rule:** type imperfective uses separately (`process`, `habitual/repeated`, `attempt/conative`, `general_factual`, `annulled_result`) with a posterior, rather than mapping all НСВ to `ongoing`. Never infer non-opening from `дёргал засов`, and never infer “nothing happened” solely from negated perfective morphology.

### 3.6 Aspect ambiguity survives inside hearsay and questions

`Говорят, он открывал дверь` and `Говорят, он открыл дверь` transmit different evidence. `Он открыл дверь?` asks about completion; it does not assert it.

**Rule:** `τ_hear` must be evaluated for the proposition **with its aspect, polarity, temporal/mood features, and evidential scope**. An acoustic match to the bare lexical content is insufficient testimony for a stronger perfective claim.

---

## 4. ИК-1…ИК-7, particles, and word order

### 4.1 No intonation construction maps one-to-one to a speech act

A practical classifier can use the following functional priors, but must score the entire contour and syntax:

| Construction | Useful prototype | Required parsing rule |
|---|---|---|
| **ИК-1** | Falling nucleus; ordinary completed declarative | Supports terminal `Assert`, but does not by itself prove direct evidence or exclude an echo/rhetorical reading. |
| **ИК-2** | Stronger/emphatic fall, common in wh-questions, imperatives, and emphasis | Require a genuine interrogative/focus structure before returning wh-`Ask`; an imperative or emphatic assertion with the same fall is not a wh-question. |
| **ИК-3** | Sharply rising nucleus, common in polar questions and non-final syntagms | Return polar `Ask` only when the rise is compatible with utterance-final question phrasing. A non-final clause, list item, or continuation rise must not become a question. |
| **ИК-4** | Fall–rise/continuation contour, often contrastive, enumerative, or used with `а`-questions | Model contrast and incomplete phrasing explicitly; an `А он?` fragment can be an elliptical question, while a non-final contrastive clause is not. |
| **ИК-5** | Expressive two-centre rise–fall, often evaluation/high degree | Treat as expressive stance over a typed act, not as a new interrogative or evidential category. Locate both nuclei. |
| **ИК-6** | Rise to/sustained high region in expressive statements | Preserve expressive force; do not confuse a high plateau with an ИК-3 question rise. |
| **ИК-7** | Emotional/exclamatory rise–fall-type contour | Preserve exclamatory/evaluative force and require the full contour; do not infer a question from pitch excursion alone. |

**General rule:** estimate the number and location of intonational nuclei, pre-/post-nuclear tails, phrase-finality, and speaker-normalized range. Return a posterior over constructions and speech acts. A fixed cut such as “`+5.5 st` means question” fails across pitch ranges, expressive speech, walls, and non-final rises.

### 4.2 Identical segmental sequences can be assertions, questions, or continuations

`Он пришёл` with a terminal fall is normally an assertion; with a final polar rise it can be `Он пришёл?`; with a non-final rise it can merely be the first clause of a longer utterance. The zero copula creates similar pairs (`Он дома` / `Он дома?`).

**Rule:** use utterance-finality, pause/continuation evidence, and discourse context jointly with ИК. Never commit to `Assert` or `Ask` before seeing whether the phrase continues. Keep both hypotheses if the recording/percept ends ambiguously.

### 4.3 `ли` marks interrogative structure but not necessarily a direct question to the hearer

`Пришёл ли он?` is a direct polar question; `Он спросил, пришёл ли она` contains an embedded question, not a request that the current hearer answer. Placement after a constituent can also mark question focus: `Иван ли открыл дверь?` differs from `Дверь ли Иван открыл?`.

**Rule:** parse `ли` as an enclitic attached to a focused constituent, build a question-scope node, and distinguish matrix from embedded interrogatives. Only a matrix question addressed to the hearer becomes the corresponding direct `Ask`; an embedded one remains part of the reported proposition.

### 4.4 ИК-2 words are not always interrogative operators

`кто`, `где`, `когда`, `что`, and related forms can be relative pronouns, complementizers, indefinites in larger constructions, or parts of idioms. `что` is especially ambiguous between question pronoun, complementizer, and relative uses. Conversely, a polar question needs no wh-word.

**Rule:** require syntactic function and clause scope in addition to lexical identity and ИК-2. `Он сказал, что она ушла` is not a wh-question; `Что он сказал?` is. Preserve reduced pronunciation variants of these function words.

### 4.5 Russian word order encodes information structure, not a fixed SVO grammar

`Дверь открыл Иван` and `Иван открыл дверь` can describe the same event with different topic/focus. Case morphology often identifies roles, but syncretism can leave genuine ambiguity: in `Мать любит дочь`, both nouns have case forms compatible with either role; default word order and prosody provide evidence, not an absolute rule.

**Rule:** parse roles from morphology, lexical semantics, word order, and focus prosody jointly. If nominative/accusative syncretism leaves agent and patient reversible, retain both weighted role structures. Do not let a fixed SVO grammar invent a different perpetrator with confidence.

### 4.6 Focus and negation can change the legally relevant content

`Иван не открыл дверь`, `Не Иван открыл дверь`, and `Иван открыл не дверь, а окно` deny different things. Russian negative concord (`Никто не открыл`) does not cancel into an affirmative. `бы` can mark conditional/subjunctive meaning, so `Он открыл бы дверь` is not an assertion that an opening occurred.

**Rule:** give negation, focus, correction, quantifiers, and `бы` explicit scoped representations. Prosodic nuclei and phrase breaks inform attachment but do not replace syntax. `будто бы` must first be recognized as a possible fixed xenomarker, while also retaining analyses where `бы` has independent conditional function.

### 4.7 Tags and biasing particles modify question force

`да?`, `правда?`, `не так ли?`, `разве`, and `неужели` can turn or bias an utterance as a confirmation request, incredulous question, or rhetorical question. They need not commit the speaker to the embedded proposition.

**Rule:** represent `Ask` with question type and bias/stance. A negative or rhetorical bias is not equivalent to `Assert(¬p)`, and an echo question repeating another speaker's words is not fresh testimony for those words.

---

## 5. Scope of `мол`, `якобы`, `говорят`, and related markers

### 5.1 Marker identity itself can be ambiguous

- `говорят` can be an impersonal reportative (“people say”) or the ordinary third-person-plural predicate in `люди говорят` / `они говорят`.
- `оказывается` can be a mirative parenthetical or a more literal/main-predicate use (“turns out/ends up”), depending on construction.
- `будто` can mark comparison or resemblance (`стоит будто столб`) rather than hearsay; `будто бы` has reportative/dubitative uses but is not automatically one indivisible marker in every context.
- `мол`, `дескать`, and enclitic `-де` differ in register and preferred placement; their reduced realizations still need lexical coverage.

**Rule:** recognize these as constructional parses, not keyword tags. Use subject/agreement, surrounding clause structure, placement, and prosody to distinguish main predicates, comparatives, parentheticals, and xenomarkers. Retain alternatives when those cues are weak.

### 5.2 Attachment is constituent-based, not “the marker scopes over the whole utterance”

Compare:

- `Мол, он сказал, что она ушла.` — initial `мол` can attribute the whole report, including the saying event.
- `Он сказал, что она, мол, ушла.` — `мол` naturally marks the embedded proposition `она ушла`.
- `Он, мол, сказал, что она ушла.` — parenthetical placement tends to mark the matrix report, but available scope still depends on phrasing and discourse.
- `Он прислал якобы письмо.` — `якобы` can target the nominal constituent/status “alleged letter”, not necessarily the whole sending event.
- `Он якобы ушёл.` — here the sentential dubitative reading is prominent.

**Rule:** construct every syntactically licensed constituent scope—NP/PP/AdvP, embedded clause, matrix clause, or coordinated span—and score it using marker position, immediate constituency, prosodic boundaries, and continuation. Do not use a nearest-verb rule or an always-leftmost/always-widest rule.

### 5.3 Coordination leaves genuine scope ambiguity

In `Мол, он ушёл, и она ушла`, the report may cover both conjuncts or only the first, depending on phrasing and context. In `Он, мол, ушёл, а она осталась`, narrow and coordinated readings can differ in exactly who was reported to have stayed.

**Rule:** create both narrow-conjunct and wide-coordination hypotheses. Shared parenthetical phrasing, parallel intonation, and subsequent discourse can raise wide-scope probability, but neither punctuation imagined by a transcriber nor a single pause may decide it. The auditor must check evidence separately for every conjunct under every scope hypothesis.

### 5.4 Evidentials can be nested, and their order matters

`Он сказал, что говорят, будто она ушла` is not equivalent to flat `Yakoby(ушла)`. It contains a specific report about an anonymous/dubitative report. `Оказывается, говорят, он ушёл` and `Говорят, оказывается, он ушёл` also place mirativity and reportativity at different levels.

**Rule:** represent scope as a typed tree, for example `SpecificReport(AnonymousReport(Dubitative(p)))`, preserving source and stance at each level. Do not flatten all markers into one enum on `p`. A hearsay marker used by a speaker is evidence about that speaker's linguistic act, not automatic proof that the required `Testified` percept exists; the auditor must verify that separately.

### 5.5 Evidentials can scope over non-assertions

`Говорят, он ушёл?` can ask whether the rumour says he left, or echo it incredulously. An attributed command or question remains an attributed command/question; it does not become a factual assertion merely because `мол` is present.

**Rule:** compose evidential and speech-act types rather than letting marker detection force `Assert`. Distinguish `Ask(AboutReport(p))`, `EchoAsk(Report(p))`, and `Assert(Report(p))`. A question containing `p` is not testimony that the current speaker believes `p`.

### 5.6 Negation inside and outside report scope must stay distinct

`Говорят, он не ушёл` reports `¬p`. A denial that one heard a report is different. `Якобы он не ушёл` carries dubitative stance over the negated proposition, not a simple assertion that he left.

**Rule:** compute polarity after constructing evidential scope. Evidence thresholds apply to the exact signed proposition at each node; never strip negation to improve lexical recall.

### 5.7 Prosodic boundaries constrain but do not solve attachment

Parentheticals are often set off by phrasing, but fluent `мол` or `якобы` can be integrated without clear pauses. Conversely, a hesitation pause beside a marker does not prove parenthetical status.

**Rule:** use boundary posterior, `f0` reset, phrase-final lengthening, and tonal continuity as weighted attachment features. Always leave an unmarked/unclear-scope hypothesis if the posterior is diffuse. A muffled `мол` can change a `Testified` claim into an apparent `Direct` claim; that difference must remain explicit rather than being repaired by the parser.

---

## 6. Metre scansion over lattices

### 6.1 Scan each realization, not a normalized phone average

**Rule:** for every retained acoustic path and word/clitic segmentation:

1. identify syllabic vowel nuclei, including reduced vowels;
2. derive candidate syllabification and phonological words;
3. attach lexical stress hypotheses and possible secondary stresses;
4. locate intonational nuclei and line/hemistich boundaries;
5. compute prominence relative to the speaker, local phrase, and vowel/consonant intrinsic properties;
6. align syllables to each metre with explicit penalties; and
7. aggregate metre scores over paths only after alignment.

The output should be a `MetreProfile` distribution with per-line ictus locations and supporting path mass, not a single label. Channel attenuation and listener uncertainty are part of the perceived metre and must not be normalized into false certainty.

### 6.2 Syllable count and prominence require special care

- `[ə]`, `[ɐ]`, `[ɪ]`, and `[ɨ]` are nuclei when realized; reduced does not mean non-syllabic.
- `/j/` is normally non-syllabic; vowel-letter counting is not syllable counting.
- Resyllabification and close clitic juncture can cross orthographic word boundaries.
- Fast-speech vowel loss can change syllable count, but it needs an explicit weighted deletion path.
- Stressed syllables need not have the highest raw `f0`; an ИК contour can put a fall on the nucleus.
- Long low vowels intrinsically differ in energy/duration from high or reduced vowels, and muffling changes both.

**Rule:** normalize prominence against phone- and dialect-conditioned expectations. Combine lexical-stress prior, relative duration, energy, and tonal accent. Full `[o]` under *оканье* or open pretonic vowels under *яканье* must not automatically count as stressed.

### 6.3 Metrical ictus is not identical to lexical stress

An expected strong position can be unfilled (*пропуск иктуса*, a pyrrhic-like omission), especially in syllabo-tonic verse, and a normally weak position can carry extra emphasis. Monosyllabic pronouns and other function words can receive phrasal stress; prepositions usually remain clitic except in lexicalized constructions. Secondary stresses in long compounds can support ictus.

**Rule:** distinguish lexical stress, phrase accent, and metrical ictus. Permit omitted ictus with a metre-specific penalty and extra stress on a weak position as an additional prominence, not as permission to rewrite the word's lexical stress. Never promote or demote syllables freely just to maximize fit.

### 6.4 The five syllabo-tonic metres need explicit alignment rules

With `S` = expected ictus and `x` = expected weak position:

- trochee: `S x`;
- iamb: `x S`;
- dactyl: `S x x`;
- amphibrach: `x S x`;
- anapest: `x x S`.

Repeated across the line, these patterns are only the base templates.

**Rule:** allow conventional catalexis and line-final extrametrical weak syllables: masculine, feminine, and dactylic clausulae must be classified relative to the last ictus. Do not count an extra post-ictus ending as a wholly different metre. Permit attested omitted ictuses and limited stress inversion with penalties, but penalize arbitrary shifts, inserted syllables, or a freely moving foot boundary. Longer lines can have caesurae aligned with phrase boundaries; a caesura is not simply every detected pause.

### 6.5 Дольник is accentual, not a loose iamb/anapest

In core *дольник*, the sequence and number of strong positions are comparatively stable while the intervals between ictuses vary, characteristically by one or two unstressed syllables. Exact isochrony is not a safe hard condition, and line edges/caesurae require separate treatment.

**Rule:** align detected ictuses first and score inter-ictic intervals of one or two weak syllables as the core pattern. Treat zero or three-syllable intervals as marked variants or evidence for another accentual form, with higher penalties and explicit line-edge/pause analysis rather than silently accepting them everywhere. Compare stability of ictus count, cadence, and caesura across lines. Do not force a *дольник* into whichever syllabo-tonic template has the smallest edit distance.

### 6.6 Раёшник needs line/couplet structure, not only local stress alternation

*Раёшник* is an accentual popular/fairground form, commonly organized around a stable count of roughly four stresses per line, variable unstressed material, strong rhythmical delivery, and paired rhyme in the conventional couplet form. Individual performances vary.

**Rule:** use a prior for a consistent—often four—ictus count per line, syntactic/intonational line parallelism, and acoustic rhyme between paired line endings. These are scoring features, not inviolable rules. Do not require a fixed total syllable count or mistake an emphatic ИК-5/6/7 performance contour for lexical stress.

### 6.7 Былинный стих is not rhymed accentual doggerel

The epic *былинный стих* is commonly organized around three principal stresses per line, variable unstressed intervals, recurrent formulaic phrasing, and a characteristic dactylic clausula (typically two unstressed syllables after the final ictus). Rhyme is not its defining requirement.

**Rule:** score line-final cadence and clausula explicitly, usually preferring the dactylic ending while retaining historical/performance variants. Use roughly stable three-ictus organization and formulaic parallelism as priors. Do not reject it for absent rhyme, and do not classify every three-stress line as a bylina without cadence and multi-line evidence.

### 6.8 Rhyme and drift must be acoustic and posterior-weighted

Russian rhyme depends on the stressed vowel and following material, reduction, consonant correspondence, and the accepted strength/type of rhyme, not identical orthographic endings. Dialect can improve or destroy a rhyme without changing spelling.

**Rule:** compare weighted line-ending paths from the stressed nucleus onward, with separate scores for exact, assonant, consonant, and approximate rhyme. Preserve performance deviations as drift/wear; do not “repair” a recitation to the nearest canonical metre or rhyme. `Recite` should retain the recited lattice and its metre alternatives even when the words also support another speech act.

---

## 7. Cross-cutting channel and parser rules

### 7.1 Channel confusion must be conditioned on phonetic context

High-frequency fricatives and palatalization are vulnerable to muffling, but so are duration cues, weak vowels, and phrase-final falls. A context-independent distance matrix cannot know that `/o/` reduction depends on stress or that voicing depends on the following obstruent.

**Rule:** transmit the realized dialectal phones first, then disperse acoustic evidence using manner/place, context, stress candidate, and boundary strength. Apply any listener sound-change transducer to that listener's received representation without overwriting the emitted or another listener's lattice. Keep the original `snr_db` and uncertainty.

### 7.2 Neutralizations must fan back out during lexical inference

Surface `[t]` can reflect `/t/` or devoiced `/d/`; `[ɐ]` can reflect `/a/` or `/o/`; Southern `[x]` can reflect `/x/` or devoiced `/ɡ/`; `[t]` can also be a muffled `[tʲ]`.

**Rule:** lexical composition must include every licensed derivation with its acoustic, dialect, and grammatical cost. Never choose an underlying phoneme first and then ask which words contain it.

### 7.3 Low confidence must degrade to structured ambiguity, not generic fluency

Two parses can share nearly all words while differing in `СВ/НСВ`, negation, `мол` presence, scope, or agent/patient. These are not cosmetic alternatives.

**Rule:** return all hypotheses above the relevant beam/evidential thresholds, with a probability mass reserved for `<unk>` and `Unclear`. If aspect or evidential scope is uncertain, `Evade/Unclear` or a clarification question is safer than a high-confidence semantic parse. Do not renormalize two surviving lexical matches to 100% merely because the unknown path was pruned.

### 7.4 Testimony audits need semantic equality at the required strength

For a downstream resident to repeat `p` as hearsay, its received lattice must give sufficient mass to `p` with the same aspect, polarity, mood, temporal reference, participant roles, and relevant evidential scope. Hearing `Говорят, он открывал дверь` does not license `Он открыл дверь`, `Говорят, он открыл дверь`, or `Мол, он не открыл дверь`.

**Rule:** compute `τ_hear` over the typed proposition actually required by the proposed utterance. Keep honest mishearing as multiple possible received hypotheses; do not let the world seal or the speaker's original intended text supply the listener with a disambiguation it did not hear.

## Bottom line

The naive failures all have the same shape: they collapse a distinction too early and then treat the collapse as observed fact. `gorodok` needs weighted alternatives for zero-width boundaries, sandhi, stress, dialect, aspect, intonational phrasing, syntactic roles, evidential scope, and metre. It may aggregate those alternatives for a decision, but it must never erase accent, metrical realization, or legally consequential ambiguity from the percept itself. The epistemic gate should audit a selected typed act against the speaker's own log, while the listener's knowledge remains based solely on the listener's received, still-weighted lattice.

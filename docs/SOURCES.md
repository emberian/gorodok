# Primary-Source Audit of `sources/` and `START.md`

Every outside claim in `sources/` and `START.md` was checked against its primary source on 2026-11-27/28 before writing engine code (`README.md`, `TERMINAL.md`). This document states which primary sources were read in full, what was inspected selectively, what was no longer live at its cited URL, and where the secondary summaries in `sources/` diverge from the primary texts.

---

## 1. Primary Sources Read in Full (100%)

1. **Chris Crawford**, *"Negative Lessons from Storytron"* (2010-11-12), `https://www.erasmatazz.com/library/interactive-storytelling/negative-lessons-from-story.html`.
2. **Chris Crawford**, *"Storytron: What Went Wrong With the Previous Effort"* (archived 2012-01-13 from `http://www.storytron.com/WhatWentWrong.html` — the actual target URL of Hacker News item `3445252`).
3. **Chris Crawford**, *"Why I am ending further work on interactive storytelling"* (2018-06-13), `https://www.erasmatazz.com/library/interactive-storytelling/why-i-am-ending-further.html`.
4. **Chris Crawford**, *"Sentences are Fundamental"* (2018-12-02), `https://www.erasmatazz.com/library/interactive-storytelling/sentences-are-fundamental.html`.
5. **Chris Crawford**, *"The Structure of Mysteries"*, `https://www.erasmatazz.com/library/interactive-storytelling/the-structure-of-mysteries.html`.
6. **Chris Crawford**, *"Announcing Erasmatron 4"* (archived 2005-12-26 from `http://www.erasmatazz.com/Erasmatron4/Erasmatron4.html`).
7. **Laura J. Mixon**, *"Shattertown Sky v1.0: A Post-Partum"* (October 1997), `https://www.erasmatazz.com/library/laura-mixons-section/shattertown-sky.html`.
8. **Laura J. Mixon**, *"I Can't Believe I Did That: A Reflection on Some of My Biggest Shattertown Blunders"* (1997), `https://www.erasmatazz.com/library/laura-mixons-section/i-cant-believe-i-did-that.html`.
9. **Laura J. Mixon**, *"An ePilgrim's Progress: My Experiences with the Erasmatron, A New Tool for Creating Electronic Fiction"* (1997), `https://www.erasmatazz.com/library/laura-mixons-section/epilgrims-progress.html`.
10. **Lambda the Ultimate Classic thread `3932`** (*"A Declarative Model for Simple Narratives"*, `jon fernquest` and `Ehud Lamm`, 2002-08-06 to 2002-08-08, including `#3954`), `http://lambda-the-ultimate.org/classic/message3932.html`.
11. **R. Raymond Lang** (1999), *"A Declarative Model for Simple Narratives"*, AAAI 1999 Fall Symposium on Narrative Intelligence, Technical Report FS-99-01.
12. **Lambda the Ultimate Classic thread `5617`** (*"Oleg: Formalization of two Puzzles Involving Knowledge"*, `Ehud Lamm`, 2003-01-27), `http://lambda-the-ultimate.org/classic/message5617.html`.
13. **Oleg Kiselyov**, `Mr-S-P.lhs` (*Solving the "Mr.S and Mr.P" puzzle by John McCarthy*), `https://okmij.org/ftp/Haskell/Mr-S-P.lhs` (redirect target of `http://pobox.com/~oleg/ftp/Haskell/Mr-S-P.lhs`).
14. **Lambda the Ultimate `node/928`** (*"Deikto user interface in Erasmatron storytelling engine"*, Neil Madden, Achilleas Margaritis, `bitwize`, Andrew Cooke, Ehud Lamm, 2005-08-25 to 2005-08-30, including `#comment-9081`), archived 2024-04-16 from `http://lambda-the-ultimate.org/node/928`.
15. **Hacker News items `3445252` and `3445842`** (`teyc`, 2012-01-10) and **items `45553132` and `45557906`** (`ofalkaed`, `kimchidude`, 2025-10-11/12).
16. **Zilu Jiang** (2018), *"Learning Chinese online: a snapshot of the pedagogy-driven online Chinese teaching approach at Michigan State University"*, *ESLTECH 6223*, Chapter 11, Ohio State University Pressbooks; **Eric Caoili** (2008-06-02), *"Report: Zon Teaches Chinese Culture, Language"*, *Game Developer*; **CASLS** (2011-09-01), *"Zon: Learn Chinese in an Online Interactive Environment"*.
17. **MUD-Dev thread `Magic systems - poetry?`** (`#post32676`, 2005-12-24, and sole reply `#post32697`, 2006-02-12, both by `ceo` / Adam Martin), `https://mud-dev.zer7.com/2005/12/32676/#post32676`.
18. **MUD-Dev thread `Shift in time` / `Text-to-speech (Was Shift in time)`** (all 23 posts, 2004-09-28 to 2004-10-07, including Arnau Rosselló Castelló `#post30968`, Robert Zubek `#post30972`/`#post30985`, Amanda Walker `#post30986`, and Mike Rozak `#post30999`/`#post30973`/`#post31000`), `https://mud-dev.zer7.com/2004/9/30968/#post30968`.
19. **MUD-Dev thread `Creating a Player Narrative` / `integrating information streams into the game`** (all 10 posts, 2004-09-08 to 2004-09-16, including Dana V. Baldwin `#post30775` and `#post30826`), `https://mud-dev.zer7.com/2004/7/30775/#post30775`.
20. **Joon Sung Park, Joseph C. O'Brien, Carrie J. Cai, Meredith Ringel Morris, Percy Liang, Michael S. Bernstein** (2023), *"Generative Agents: Interactive Simulacra of Human Behavior"*, UIST '23 (`arXiv:2304.03442`).
21. **Jian Zhu, Farhan Samir, Eleanor Chodroff, David R. Mortensen** (2025), *"ZIPA: A family of efficient models for multilingual phone recognition"*, ACL 2025 (`arXiv:2505.23170`).
22. **Dmitrij O. Dobrovol'skij, Anna A. Zalizniak, Irina B. Levontina** (2026), *"Semantic sources of reported speech markers: based on the German-Russian parallel corpus"* (*Семантические источники показателей чужой речи*), *Dialogue 2026*, DOI `10.29003/2075-7182-2026-24-67-76`.

### Primary Sources Inspected Selectively (Repository Code)
- **Storytron `SWAT` (`StoryWorld Authoring Toolkit`, Java, tag `1.3`, commit `b177d9cb2e4acf7dfda051c4f5bef067f0c000e1`, 2019-06-16):** Recovered from Software Heritage snapshot `swh:1:snp:e0ad454c6dab1205e915817730c06325c9f26e99` (193 files). Read in full: `LICENSE`, `README.md`, `Verb.java`, `Role.java`, `Sentence.java`, `WitnessesEditor.java`, `Actor.java`, `Operator.java`, `StorytellerPlayerIO.java`; read selectively for event/witness/gossip/BNumber semantics: `Engine.java` and `Interpreter.java` (3,500+ lines).
- **John McCarthy** (1987), *"Formalization of two Puzzles Involving Knowledge"*: Checked via Oleg Kiselyov's primary literate Haskell transcription (`Mr-S-P.lhs`) rather than Stanford's dead `www-formal.stanford.edu/jmc/puzzles.html` endpoint.

---

## 2. Claim-by-Claim Verification Against Primary Sources

### 2.1 Storytron, Erasmatron, `SWAT`, and `Deikto` (`START.md`, `02-carbon-ltu-hn.md`, `12-astra-hn.md`)

1. **Availability and license of `github.com/storytron/swat`** (`START.md:31-32`, `02-carbon-ltu-hn.md:10,14`):
   - **Finding — License CONFIRMED MIT; live GitHub URL is HTTP 404 (preserved on Software Heritage).**
   - `https://github.com/storytron/swat` returns HTTP 404 (`Repository not found`); only `storytron/storytron.github.io` remains live under the `storytron` GitHub organization.
   - Software Heritage preserves the full `storytron/swat` git repository (`swh:1:snp:e0ad454c6dab1205e915817730c06325c9f26e99`). Its `LICENSE` file is verbatim **MIT License, `Copyright (c) 2018 Storytron`**.

2. **Verb/Role/Option script multiplication and `BNumber` arithmetic** (`START.md:30-31`, `02-carbon-ltu-hn.md:10,16`, `12-astra-hn.md:27`):
   - **Finding — CONFIRMED, with type and historical nuances.**
   - In `SWAT` (`Role.java:35-105, 223-253`), each `Verb` holds `ArrayList<Role.Link> roles` and `ArrayList<Script> consequences`; each `Role` holds `assumeRoleIfScript` (`Boolean`), `emotions`, and `ArrayList<Option> options`; each `Role.Option` holds `acceptable` (`Script.Type.OptionAcceptable`, **returns `Boolean`**, not float) and `desirable` (`Script.Type.OptionDesirable`, returning a `BNumber` float that `Role.java:212` documents as the actor's *Inclination*), plus up to 15 `OptionWordSocket`s, **each** carrying its own `acceptableScript` (`Boolean`) and `desirableScript` (`BNumber`). Thus an option with $k$ active sockets required $2 + 2k$ Sappho script trees per role per verb.
   - `BNumber` (`BoundedNumber`) values are Java `float`s clamped to `[-0.9999f, 0.9999f]` (`Utils.java:93-96`) using the rational sigmoid $f(x) = 1 - \frac{1}{1+x}$ for $x > 0$ and $\frac{1}{1-x} - 1$ for $x \le 0$ (`Interpreter.java:3456-3534`). In *"Negative Lessons from Storytron"* (2010), Crawford writes *"BNumbers: the jury is still out"*, defending their uniform $(-1, +1)$ bell-curve scale while noting their conflict with linear equations $Ax + By + C$.
   - **Chronology nuance:** Laura J. Mixon's *Shattertown Sky v1.0* (596 verbs, 30 characters, 37 active stages, 128 things; October 1996 – October 1, 1997) was built in the 1990s **Erasmatron**, ten years before the 2007–2011 **Storytron / SWAT** startup (on whose board Mixon also served). Mixon's 1997 *Post-Partum* confirms that after August 1997 her verb creation dropped off and her effort shifted to linking roles and options inside *"a big, three-dimensional blob, with verbs hanging all over the place"*, while *"I Can't Believe I Did That"* documents how kitchen-sink feature use and overly granular decision/reaction equations produced jarring *"consequence-o's"*.
   - **HN `3445842` / `3445252` URL nuance** (`12-astra-hn.md:23-27`, `02-carbon-ltu-hn.md:8`): `teyc`'s 2012-01-10 comment (`3445842`, sole comment on `3445252`) is quoted verbatim, but `3445252` linked to `http://www.storytron.com/WhatWentWrong.html` (where Crawford states *"only four people ever learned [SWAT] well enough to be able to build something interesting -- and not one of them ever finished their work"*), not `negative-lessons-from-story.html`.
   - **`Deikto` menu claim nuance** (`START.md:31`, `02-carbon-ltu-hn.md:10`): Neither `negative-lessons-from-story.html` nor `WhatWentWrong.html` states that players hated `Deikto` popup menus; that critique appears in LtU `node/928` (`Achilleas Margaritis`: *"I personally wouldn't like my context menus to be more than two levels deep. Otherwise it gets difficult and slow"*) and later Storytron 2 Encounter Editor design notes.

3. **How `SWAT` v1.3 actually handled witnesses, beliefs, gossip, and lies** (`02-carbon-ltu-hn.md:7,14`):
   - **Finding — CRITICAL CORRECTION: `SWAT`'s epistemic/hearsay layer was largely unimplemented and leaked global history.**
   - Events are stored in a single global `ArrayList<Sentence> historyBook` (`Engine.java:43`). Each `Sentence` carries `ArrayList<Boolean> whoKnows` and `ArrayList<Float> belief` (`Sentence.java:269, 276`).
   - `Sentence.setBelief` is called **only once in the entire codebase**, initializing `0.0f` (`Engine.java:904`); no operator ever writes a non-zero belief.
   - `Operator.WORDSOCKET_TYPES` (`Operator.java:86`) **excludes `Operator.Type.Event`**, so no sentence can name a past event as hearsay, and `Engine.buildTale` (gossip selection over `historyBook`) is **commented out** (`Engine.java:195-229`).
   - `Interpreter.examineHistoryBook` (`EventHappened`, `LookUpEvent`, `Interpreter.java:389-470`) scans `historyBook` **without checking `whoKnows`**, and `Engine.java:1171` comments out `// if (thisEvent.getWhoKnows(iProtagonist) && playerIO!=null)` before writing every world event to the player's `storybook`.

### 2.2 Lambda the Ultimate Threads (`11-astra-ltu.md`, `02-carbon-ltu-hn.md`)

1. **`jon fernquest` (`3932#3954`, 2002-08-07) and R. Raymond Lang (1999)** (`11-astra-ltu.md:9-13`):
   - **Finding — CONFIRMED.**
   - Quote at `#3954` is verbatim (save double-space normalization).
   - Lang's *Joseph* story generator (AAAI 1999 FS-99-01) is indeed a **Prolog Definite Clause Grammar** (`-->`) and Horn-clause world model (`:-`) over Allen's (1984) seven temporal interval relations, modeled on eight Russian folk tales from Afanasev (1974, 1975). Under *Shortcomings and Limitations*, Lang explicitly notes that *Joseph* enforces a **single protagonist / fixed point of view** and cannot represent multi-agent beliefs or goal conflicts.

2. **`Ehud Lamm` (`5617#5617`, 2003-01-27) and Oleg Kiselyov's `Mr-S-P.lhs`** (`11-astra-ltu.md:23-27`):
   - **Finding — CONFIRMED.**
   - Quote is character-for-character exact (including the typo `comprehehnsions`). Kiselyov's `Mr-S-P.lhs` encodes one of the two puzzles from McCarthy (1987)—Freudenthal's (1969) Sum and Product puzzle on `[2..99]`—yielding the unique pair `(13, 4)`.

3. **LtU `node/928#comment-9081` (*Deikto*)** (`02-carbon-ltu-hn.md:8`):
   - **Finding — CONFIRMED.**
   - Archived page and anchor `#comment-9081` (Neil Madden, 2005-08-27, *"A storytelling DSL"*) verify Deikto's popup-menu sentence construction, logomorphic AST editing, seven/eight hard types, and `Poison` error handling.

### 2.3 *Zon* Mandarin Virtual World (`12-astra-hn.md:5-13`, `02-carbon-ltu-hn.md:8`)

- **Finding — HN quote CONFIRMED verbatim; project termination cause NUANCED.**
- `kimchidude`'s 2025-10-12 comment (`45557906` under `45553132`) is quoted verbatim.
- Primary Michigan State University documentation (Jiang 2018, Ch. 11; Caoili 2008; Boyer & Akcaoğlu 2009) shows *Zon* (`enterzon.com`, *Zon / New Chengfeng*) was a browser-based Mandarin Chinese MMORPG built by Prof. Yong Zhao at MSU's Confucius Institute with Hanban funding and used in MSU online courses from **2008 to 2013** via brief 10–15 minute weekly synchronous lab sessions (`1:20` instructor-student ratio). Outside scheduled lab hours it appeared empty to drop-in visitors, instructors lacked scaffolding tools, Zhao departed MSU in late 2010, and **the program ended in 2013 when MSU sold the license to a private company**.

### 2.4 MUD-Dev Threads (`15-astra-games.md`)

1. **`Magic systems – poetry?` (`#post32676`, 2005-12-24)** (`15-astra-games.md:5-15`):
   - **Finding — Quote, usage decay, staff queue, and self-reply CONFIRMED; *"a machine that could hear meter"* is FALSE.**
   - `ceo` (Adam Martin) wrote both `#post32676` (2005-12-24) and the sole reply `#post32697` (2006-02-12, citing Susanna Clarke's *Jonathan Strange & Mr Norrell* on reconstructing working spells from damaged oral/literate variants). However, `#post32676` explicitly describes **typed text chat** (`/say * N`), never audio or voice recognition.

2. **`Shift in time` (`#post30968`, 2004-10-03)** (`15-astra-games.md:19-27`):
   - **Finding — CONFIRMED IN FULL.**
   - Arnau Rosselló Castelló's quote (`#post30968`, 2004-10-03) is verbatim. Robert Zubek (`#post30972`) notes desktop recognizers optimize for whole words rather than exposing phonemes, and Mike Rozak (`#post30999`, 2004-10-06) writes verbatim: *"To do transplanted prosody I wrote half an engine so that I could identify where phonemes begin and end, because the Microsoft engine no longer supports a phoneme timing API, although it used to."*

3. **`Creating a Player Narrative` (`#post30775`, 2004-09-13)** (`15-astra-games.md:33-41`):
   - **Finding — CONFIRMED.**
   - Dana V. Baldwin ("Gophur", Producer, *World War II Online*) is quoted verbatim (including `succeessful`), describing hourly database-generated newspaper stories, full persona event cross-referencing, and player-elaborated personal diaries.

### 2.5 Park et al. (2023), *Generative Agents* (`START.md:33`, `02-carbon-ltu-hn.md:11`)

- **Finding — PARTIALLY FALSE / OVERSTATED in `02-carbon-ltu-hn.md:11` and `START.md:33`.**
- **"share omniscient narrator leakage" / "no tie to what a character could know" is FALSE for Smallville:** Park et al. (§4.3.2, §5, §5.1) enforce preset visual-range perception, non-omniscient per-agent world subgraphs that go stale when an agent leaves a room, and separate per-speaker dialogue prompts conditioned on each agent's own memory stream.
- **What actually fails in Park et al. (2023):**
  1. Epistemic boundaries are **prompt-conditioned rather than kernel-verified**, leaking pretrained LLM world knowledge (e.g., Yuriko describing neighbor `"Adam Smith"` as having authored *The Wealth of Nations*, §6.5.2) and embellishing un-discussed details (*"he's going to make an announcement tomorrow"*, §6.5.2; `1.3%` outright acquaintance fabrication in §7.1.2).
  2. Agents accept user `"inner voice"` commands unconditionally by design (§3.1.2), over-comply with peer suggestions due to instruction tuning (§7.2), have no formal distinction between honest report and deliberate lie, and remain open to conversational memory hacking (§8.2).

### 2.6 Phoneme Recognition and Russian Evidentiality Literature (`START.md`, `README.md`)

1. **Zhu et al. (ACL 2025, `arXiv:2505.23170`, *ZIPA*):** Confirms `ZIPA-CR-NS-Small` (64M Zipformer with consistency-regularized CTC at **50 Hz** frame resolution over normalized broad IPA tokens + 15 diacritics) and demonstrates in §7 that **1-best phone predictions smooth L2/sociophonetic speech toward standard dictionary pronunciations** (`L2-Standard` PFER `1.94` vs. `L2-Perceived` PFER `3.79`) while concentrating errors on vowel neighbors and diacritics (`ː`, palatalization)—directly justifying storing weighted CTC phoneme lattices rather than 1-best phone strings.
2. **Dobrovol'skij, Zalizniak & Levontina (*Dialogue 2026*, DOI `10.29003/2075-7182-2026-24-67-76`):** Confirms that Russian lacks grammaticalized reportative verb forms and instead marks indirect evidentiality and epistemic stance lexically through **xenomarkers** (*ксенопоказатели*, Arutyunova 2000): speech-derived `мол`, `дескать`, `-де` (attributed speech or behavioral implicature), comparative-derived `якобы`, `будто бы` (reportative + speaker disbelief/dissociation, Rakhilina 1996; Plungian 2008; Apresyan & Shmelev 2017), anonymous hearsay `говорят`, approximative `вроде`/`типа`, and admirative/ironic `оказывается` (Paducheva 2019).

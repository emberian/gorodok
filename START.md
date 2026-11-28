# Start

## The first hard problem

The per-resident record of what was perceived and what was said, with speech stored as a phoneme lattice and not text. Nothing in the existing repositories keeps a record of what a party perceived. Read Crawford's post-mortem and Mixon's notes on why Storytron drowned its authors before designing the verbs.

## Starting notes

A persistent place where what you say aloud does things, what you perceive depends on what you hold, and
language drifts between communities.

**From the catalogues:** `crawl/15` finds 1 (spells as oral poetry that wears out), 5 (languages that drift in
players' mouths), 6, 7, 13; `crawl/11` find 1 (a Russian town with something to talk about); `crawl/04` find 15
(gevulot); `crawl/12` find 27; `crawl/35` section II (magic as a civilisation's programming language).

**On this machine:** `~/dev/delvetalk2` (Lean, last commit 2026-11-11, "the towns are closed"), `~/dev/spween`
(picture-card workshop and Discord game), `~/dev/allgame` (resident agents), `~/dev/path-of-angels`; Drussky's
on-device phoneme recognizer (`apple/Drussky/Pronunciation/`, `Speaking/`: filterbank, CTC decoder, prosody);
obend's membranes (`Vault/Form.lean`, `Polis/HouyhnhnmMonitor.lean`, `Vault/FrustumMembrane.lean`).

**What the round-two census says:** about 350 of 838 finds want a world with someone living in it, and what
that needs is a record of events that each name what they read and produced, over a ledger of things with
identity, where each inhabitant sees only its own log of what it sensed and was told. No repository here
keeps a record of what a party perceived (`substrate/07-claude.md`).

**First hard problem:** the per-inhabitant percept log and what a spoken utterance is in it: phoneme lattice,
not text, so accent and metre survive.

**Added from the Carbon reader (`promising/02-carbon-ltu-hn.md`, item 8; unverified):** two generations of
interactive drama failed in complementary ways. Crawford's Storytron drowned authors (every verb multiplied
scripts across roles) and players disliked building sentences from menus; his toolkit is open
(github.com/storytron/swat) and his post-mortem and Laura Mixon's production notes are on erasmatazz.com.
Language-model villages produce fluent talk with no tie to what a character could know. The proposal: an
event-sourced record under the speech, so a character can colour, evade or commit a logged lie, and can never
state what is outside what it witnessed, was told or deduced; learner speech in Russian (aspect, hearsay
markers мол, якобы, говорят) parses back into typed questions and commitments.

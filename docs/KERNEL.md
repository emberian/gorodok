# The kernel

A town is a file. `Town::parse` reads it and refuses it if two things share a name, if two things of one kind stand in one place (a thing is spoken of by its kind and place), or if any word is not a single prosodic word in every way of speaking.

## What is in a town file

- **Parts of the day** with their light, and the light needed to see that something is there and to know a face.
- **Places** with ambient noise and a lamp if any; **links** with a sound loss in dB and a clarity of sight between 0 and 1.
- **Kinds** of things and **quantities** with their noun forms; **things** with a kind, a place, an owner, what they hold, and what turns up in them by itself (fish in a net).
- **Deeds**: verb forms in both aspects, what kind of thing the deed is done to and how the clause names it, what must be there (`needs`), what passes from whom to whom (`moves`), who feels like doing it (`urges`), how much it is worth telling, and whose thing makes it shameful. A quantity that deeds only ever move is conserved, and only such a quantity can be missed.
- **Weather** with its chance of starting and stopping and the noise it adds outdoors.
- **Residents**: name forms, sex, way of speaking, other ways of speaking they can follow, traits, and where each part of the day tends to find them.
- **Words** for the rest: я, говори́т, говоря́т, я́кобы, кто, где, не зна́ю, повтори́, today, yesterday, был, врал.

## What a resident is given

Its own percept log and the town file. A percept is a look around (who is where among the places in view, which of those places were lit well enough that absence is seen, what the things here hold, what I carry), a deed seen (by whom if the light allowed, done or only tried), weather, a lattice heard (with the speaker if the voice was near or the face known), or what I myself just said. The state of the world is never handed to a mind.

## Speech

A clause has a subject, predicate, aspect, object, oblique thing, place, date and polarity. Leaving a slot out weakens an affirmation and strengthens a denial; the seven slots shared with the Berezovka engine go through `weakening::entails`, the relation checked against the Lean table.

The speaker's words become phones by `transcribe_russian` in the speaker's way of speaking. Each listener in earshot gets its own draw of the channel between the two places, with the listener's ambient noise and any rain. The listener assumes the town's language: each stretch between word breaks is a word from the dictionary of the ways of speaking the listener knows (the speaker's own, if the listener knows the voice and that way of speaking), against the alternative of an unknown word; a sentence is a product of stretches; meanings the town's laws do not afford get the prior weight `implausible`. On a clean channel the only rivals are true homophones, tested over every clause either town can say.

## The gate

Every utterance is checked against the speaker's own log before it is spoken (`logic::Ctx::license`):

- an unmarked claim needs a percept that shows it or a proof that derives it;
- «Марфа говори́т …» needs a hearing in Марфа's known voice of her vouching for it herself, more likely than not;
- «говоря́т …» needs a hearing, more likely than not, at any grade;
- a hearing that was not more likely than not, or whose speaker doubted, can be passed on only with «я́кобы»;
- «не зна́ю» is refused if the log answers the question.

An utterance that fails is spoken only if the mind enters it in its private record as a lie and it answers a question actually put to it. One half is the only number in the gate.

## Deduction

`logic::Proof` terms are checked against one log with the town's public laws: a percept shows what it shows; a vouched word holds on trust in its speaker; less of a conserved quantity than I left means somebody took it (dated, if I looked in consecutive parts of the day); an actor is where the deed is; a body is in one place; from where she stood she could see it and there was light, so she could have known; it happened and the light would show a face, so she knew; an alibi is false if my own eyes or two people independently put him elsewhere or deny the place; «не зна́ю» from someone I can prove knew is a lie.

A mind asks whom it can prove could have known. A judgement records whose word it rests on and whether the prover's own eyes are among the grounds.

## What is measured

`run::Reading` has ground truth and counts, per run: claims made in one's own name and how many were false, the same for hearsay and for doubted hearsay, lies logged, lies proved and on what grounds, wrongful accusations, confident mishearings and whether the listener's certainty came from the difference between two ways of speaking, and rumours whose last telling does not follow from the first. `tests/kernel_ustye.rs` asserts the laws over forty runs and plants mutations in the gate and the alibi rule.

# Open

The hard things that remain. A milestone counts if it closes or narrows one of these.

1. **One engine.** Berezovka still runs on its own engine with its inventory in Rust types (`world.rs`, `ledger.rs`, `percept.rs`, `epistemic.rs`, `calculus.rs`, `mind.rs`, `repair.rs`, `town.rs`). The kernel cannot yet express it: things there have marks and states that are not counts (a seal with a die impression, a key's bitting), instruments, rights and obligations with deadlines. The kernel has no relations between people either (a debt, kinship). Port it as a town file, then delete the old engine.

2. **The kernel's law, proved.** In the kernel a listener's confidence is a posterior over what was meant, and nothing stops a rumour from changing. What should hold is calibration: among hearings given confidence c, a fraction c are right, when the listener's model of the speaker is the true one, and a stated bound when it is not (a stranger's dialect). This is neither proved in Lean nor measured as a curve. The numbers that exist are coarse: hearsay passed on plainly was false 2.6% of the time and with «я́кобы» 45%. The Lean theorem covers only the Berezovka gate, and its frame has no date slot.

3. **Real sound in the kernel.** The kernel's channel is the phone-confusion sampler in `phoneme.rs`, whose constants were chosen, not measured. The synthesiser and recogniser are wired only to Berezovka. A listener in the kernel matches phones exactly, so on a clean channel a stranger's accent is either a homophone of something or not understood at all; real listeners map an unfamiliar sound to the nearest one they know.

4. **Minds.** The policy in `kernel/mind.rs` is a handful of general rules written by hand. A resident asks only about what it is missing or what is said about its own things; it has urges and habits, no plans; it never tries to convince, conceal by acting, or coordinate. Knowledge of other minds stops at "she could have known" and "she knew": nothing is derived about what one person knows another knows. A lie is caught on testimony alone in 4 of 231 cases; the rest involve the catcher's own eyes.

5. **Language.** One clause, past tense, «я» as the only pronoun, dates of today and yesterday, no questions but who and where. No debt from last spring, no song.

6. **Berezovka residue.** Grades in Rust are all-or-nothing while the Lean book is graded. Parser masses there are heuristic. Completeness of `Entails` against the record semantics is unproved. `TAU_CLEAR_ID`, `TAU_THIN_ID`, `TAU_MOL_VOICE_ID` and the light and clarity minima are chosen. The weakening table guard re-runs only when its Lean file rebuilds. From the Grok audit, untouched: the CTC `compose` truncation without sorting, the recogniser worker dropping a short tail, and everything in its section on the dialect transducers.

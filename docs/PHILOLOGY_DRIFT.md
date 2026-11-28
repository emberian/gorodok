# A charm on either side of the ridge

At the twelfth telling of **«Оратай»**, the northern and southern listeners each remember a performance that fails the charm. Give a third speaker the two recordings, the number of handovers and the two dialect grammars. The highest-likelihood common reading recovers both lines, including the silent southern syllables. A fresh recitation of that reading works.

The game comes from the proposal to piece a working spell together from damaged verse and the suggestion to exchange phones across a voice channel. The former was proposed for typed chat. Here a spell acts on the sounds that reach a listener. [Adam Martin, spell reconstruction](https://mud-dev.zer7.com/2005/12/32676/#post32697) · [Arnau Rosselló Castelló, phoneme exchange](https://mud-dev.zer7.com/2004/9/30968/#post30968)

## 1. What the valleys do to a word

The founding score uses the crate’s `Phone` inventory, word and verse boundaries, stress, and two lexical marks. `ˈ` precedes a stressed vowel, `ѣ` identifies historical yat, and `t³` identifies a third-person ending. A middle dot disambiguates adjacent phones, as in `d·z`. Speaker rules consume the lexical marks. A fieldworker gets phones, timing and uncertainty.

Each rule compiles to a `rustfst::VectorFst<LogWeight>`. Its states remember the left context and hypothesize the right context. The next arcs must verify the hypothesis through to the word edge. This lets /e/ in the first pretonic syllable depend on a stressed vowel several consonants away. It also keeps a vowel in the following word from triggering the rule. Arc costs are negative natural logarithms of probabilities. Competing paths for the same sound add probability mass.

**Northern valley.** Unstressed /o/ retains its contrast with /a/ throughout the word and surfaces as [o] or [ɔ]. The two affricates /tɕ, ts/ merge as [ts]. Stressed lexical yat has [e] and [i] reflexes. Ordinary /e/ stays distinct from that historical class. Post-tonic vowels keep their nuclei. Intervocalic /v/ becomes [w], with an additional epsilon output before /u/. Thus /ˈavu/ can yield [ˈau] while /ˈav u/ keeps its consonant. The valley combines northern isoglosses. The [w] before vowels and its loss before /u/ are an explicit extension for the game. Atlas map Ф56 documents a different environment for labial variation. [ДАРЯ Ф1, оканье](https://da.ruslang.ru/map/f1) · [Ф40, stressed yat](https://da.ruslang.ru/map/f40) · [Ф47, the two affricates](https://da.ruslang.ru/map/f47) · [Ф56, preconsonantal в](https://da.ruslang.ru/map/f56)

**Southern valley.** /ɡ/ surfaces as [ɣ] and as [x] at the word edge. Verbal third-person /t/ has a hard and a soft realization. A noun like *кот* licenses only the ordinary consonant. The following table gives the model’s **first pretonic** outputs for /e, o, a/ after a soft consonant. For /o, a/ after a hard consonant, the dissimilating cells have [ə] in place of [i]. Earlier pretonics are reduced independently. Zhizdra supplies the southern oral chains. Strong and Don are selectable alternatives. The height classes fold historical mid-vowel distinctions together where the selected rows agree. [Avanesov, *Очерки русской диалектологии* (1949), pp. 77–102, tables on pp. 98–100](https://www.academia.edu/51151883/Р_И_Аванесов_Очерки_русской_диалектологии) · [ДАРЯ Ф2, dissimilative аканье](https://da.ruslang.ru/map/f2) · [Ф8, яканье types](https://da.ruslang.ru/map/f8) · [Ф44, velars](https://da.ruslang.ru/map/f44) · [М79, verbal endings](https://da.ruslang.ru/map/m79)

| Following stressed nucleus | Strong | Zhizdra | Don |
|---|---|---|---|
| high /i, ɨ, u/ | a | a | a |
| mid /e, ɛ, o/ | a | a | i |
| low /a/ | a | i | i |

A second southern transducer can delete a post-tonic [ə] between consonants. For /zˈoloto/ the two paths yield [zˈolətə] and [zˈoltə]. The second path has two vowel nuclei and a shorter clock. Once a listener remembers it, the next singer begins with those two nuclei. Inversion can propose the missing vowel between the consonants. Requiring consonants on both sides bounds the number of possible insertions. [ДАРЯ Ф32, reduction to zero](https://da.ruslang.ru/map/f32)

The probabilities are game settings. Unstressed northern /o/ opens with probability .55, stressed yat raises with .45, and intervocalic /v/ disappears before /u/ with .35. The southern verbal ending softens with .85. Each eligible post-tonic schwa drops with .28 per performance. The historical sources establish the contrasts and their conditioning. The rates, the fast-speech environment and the combinations of isoglosses describe these two fictional valleys.

## 2. A telling and its measure

Each speaker samples a **complete pronunciation** with downstream path mass included in every draw. The voice renders 140 ms for a stressed vowel, 60 ms for a weak vowel or consonant, a zero-width word boundary and a 160 ms verse break. `transmit_sampled` sends that performance through the existing band-dependent channel. The receiver converts *every* posterior arc and its 50 Hz span to an acceptor, reads prominence from vowel duration, and composes the result with the valley ear. For example, the northern ear groups [o, ɔ] as /o/. Memory keeps the most likely heard string after paths with the same reading have been summed. The next generation receives only that memory. Source SNR resets to 28 dB for each new voice.

Efficacy is equality of three audible measurements. Each line must reproduce the stressed vowel qualities and the ordered sequence of strong and weak syllables. This fixes pickups, inter-stress intervals and the number of weak syllables in the clausula. Across the couplet, take each consonant immediately preceding a vowel, retain consonants occurring at least twice, and read them in order. That repeated-onset sequence must also match. A consonant outside the skeleton can change harmlessly. The founder establishes the law once. Reconstruction has no access to it.

The seven source excerpts have editorial lineation, modernized spelling and broad founding scores. Stress and timing specify a playable interpretation. «Жилочки» closes each line with two weak syllables. «Дождик» has three trochees per line. «Оратай» alternates the accents and pickups of epic diction.

| Performance | Source of the words |
|---|---|
| Жилочки | Майков, *Великорусские заклинания* (1869), no. 56, two parallel clauses. [Collection](https://djvu.online/file/IFGcsteGKrZCd) |
| Четыре зари | Майков, no. 57, the invocation of the dawns. [Collection](https://djvu.online/file/IFGcsteGKrZCd) |
| Кочеток | Майков, no. 60, the first two invocations of the cock. [Collection](https://djvu.online/file/IFGcsteGKrZCd) |
| Оратай | Рыбников, *Песни*, I, no. 4, lines 18–19. [Text](https://ru.wikisource.org/w/index.php?oldid=4801243) |
| Соловей | Рыбников, I, no. 10, the whistle and cry, lines 156–157. [Text](https://ru.wikisource.org/w/index.php?oldid=4801231) |
| Садко | Кирша Данилов, «Садко богатой гость», lines 7–8. [Text](https://ru.wikisource.org/w/index.php?oldid=1314509) |
| Дождик | Rain invocation from a 2011 Saratov-region collection, printed in Е. И. Спицына, pp. 148–149. [Field text](https://www.volgmed.ru/uploads/dsovet/thesis/7-852-spicyna_elena_ivanovna.pdf#page=149) |

«Чаша» is an additional composed couplet. It places /tɕ/ beside genuine /ts/, unstressed /o/ beside /a/, and a dactylic close under the same sound laws as the collected texts.

## 3. What two damaged witnesses recover

For generation G the fieldworker receives the two terminal acoustic lattices. For each branch, compose the recording with the inverted speaker stages in reverse order and project onto the possible inputs. For each earlier handover, pass through the inverse ear and repeat. This uses G speaker inversions and G−1 ear inversions. The canonical inventory admits full vowels, consonants and the two lexical marks. The search has no text, dictionary, supplied line length, stress template, earlier recordings, or list of founding verses.

The two results are acceptors over the same ancestral symbols. Composing them intersects their languages and multiplies their likelihoods. Only then are inaudible lexical marks removed and analyses of the same phone string summed. Log-semiring determinization gives one path per reading. Exact ties use phone-label order. Reported support is conditional on the admitted analyses, their flat prior and the correspondence model. The inverse uses the uncertainty of the terminal recordings. Unmodeled acoustic substitutions inherited at an earlier telling can eliminate the true common reading.

With the two speakers a metre apart and 37 dBA ambient noise, the channel reports 23.45 dB received SNR. At this setting its confusion threshold leaves the realized phone cues intact. Twelve generations of merger and deletion still separate the traditions. The table counts unit insertions, deletions and substitutions against the founding phones and stress. It compares each valley’s **best inverse reading**, giving the single witness the same knowledge of its own sound laws as the comparative reader.

| G12 at the close hearth | Northern edits | Southern edits | Joint edits | Founder support, north / south / joint |
|---|---:|---:|---:|---|
| Оратай | 3 | 11 | **0** | .0369 / 2.78 × 10⁻⁷ / 1.0000 |
| Чаша | 2 | 5 | **0** | .0431 / .000276 / 1.0000 |

In «Оратай» both inherited copies fail the law. Each valley’s best independent reconstruction also fails. The common reading works when recited through the sampled channel again. In «Чаша», the northern witness gives equal support to an ancestor with both /tɕ/ changed to /ts/. The southern witness gives equal support to /pad/ and /pod/ before stressed /o/. Each alternative has zero support in the joint lattice. The southern reader can independently find a different *working* charm here. Only the joint reader recovers the exact phones.

A second fieldworker records the same G12 «Оратай» performances at 21.87 and 21.17 dB. Both recordings have multiple phone hypotheses. The joint reconstruction again recovers **all 44 phones and their stresses**. The northern-only and southern-only readings need 3 and 12 edits respectively. Normalized phone edit rates are 6.8%, 27.3% and 0% for north, south and joint. Only the terminal capture changed in this comparison.

Move the northern teller to 1.20 m at 37 dBA and the southern teller to 1.12 m at 39 dBA. The received SNRs are 21.87 and 21.17 dB. Both field recordings now contain competing phone hypotheses. With the same seeds the joint reading of «Чаша» is exact at G3 (north 2 edits, south 6), one edit away at G4 (3 and 7), and three away at G12 (4 and 10). Further out, at 1.75 m / 39 dBA and 1.80 m / 44 dBA, each G4 recording still admits ancestors but their intersection is empty. An empty reading is a possible outcome of crossing the ridge.

## 4. Twelve handovers

The curves use the 21.87 / 21.17 dB conditions above. Each column starts at G1. A plus means the remembered performance works, a dot means it fails. All founding performances work at G0. “First loss” is the first failed performance in that particular history.

| Performance | North G1–12 | South G1–12 | First loss N / S |
|---|---|---|---|
| Жилочки | `+...........` | `............` | 2 / 1 |
| Четыре зари | `++++........` | `+++.........` | 5 / 4 |
| Кочеток | `............` | `++++++......` | 1 / 7 |
| Оратай | `............` | `............` | 1 / 1 |
| Соловей | `............` | `............` | 1 / 1 |
| Садко | `............` | `............` | 1 / 1 |
| Чаша | `............` | `+++.........` | 1 / 4 |
| Дождик | `+...........` | `++..........` | 2 / 3 |

Southern «Жилочки» passes from 12 founding syllables to 10 at G1, 9 at G5 and 8 at G6. The northern version retains all 12 through G12 despite losing efficacy at G2. Southern «Чаша» holds 11 syllables through G5, then has 10 at G6–7 and 9 at G8–12. The two losses persist into the next voice. These are individual histories with fixed seeds. The word-boundary and verse arcs remain available to the listener.

Run `cargo test --test philology_drift -- --nocapture` on the designated build host. The measurements here use rustfst 1.3.1. The test prints each syllable and efficacy curve, both single-witness readings’ distances, and the joint reading’s distance and support. The seeds are 1100–1107 in the north and 2200–2207 in the south, in the table’s row order.

A fieldworker can collate another pair of recordings through the same public API.

```rust
use gorodok::philology::{Tradition, Valley, Vocalism};
use gorodok::phoneme::PhonemeLattice;
use std::num::NonZeroUsize;

fn collate(north: &PhonemeLattice, south: &PhonemeLattice, g: NonZeroUsize)
    -> Option<Vec<gorodok::philology::Segment>>
{
    let n = Tradition::new(Valley::North).ancestors(north, g);
    let s = Tradition::new(Valley::South(Vocalism::Zhizdra)).ancestors(south, g);
    n.common(&s).phones().most_likely()
}
```

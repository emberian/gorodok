//! Conditional lexical decoding of complete, timed ZIPA phone paths. All
//! lexical variation is scored against the received path once; each path has
//! its own unknown competitor and spends at most its CTC probability.
use super::*;

impl RussianLexicon {
    pub(super) fn acoustic_distribution(
        &self,
        lattice: &PhonemeLattice,
        limit: usize,
    ) -> ParseDistribution {
        let mut outgoing = vec![Vec::new(); lattice.nodes.len()];
        for a in &lattice.arcs {
            outgoing[a.src.0 as usize].push(a);
        }
        let mut grouped: BTreeMap<ParsedSpeechAct, (f32, Vec<&'static str>, f32)> = BTreeMap::new();
        for &start in &outgoing[0] {
            let mut path = vec![start.clone()];
            let mut node = start.dst;
            while node != lattice.end_node() {
                let [arc] = outgoing[node.0 as usize].as_slice() else {
                    break;
                };
                path.push((*arc).clone());
                node = arc.dst;
            }
            if node != lattice.end_node() {
                continue;
            }
            let mass = lattice.retained_mass * start.log_prob.exp();
            let metre = lattice.path_lattice(&path).scan_metre();
            let sounds: Vec<_> = path.iter().filter(|a| !a.phone.is_boundary()).collect();
            if sounds.is_empty() {
                continue;
            }
            let mut prom = metre.syllables.iter();
            let prominence: Vec<_> = sounds
                .iter()
                .map(|a| {
                    if a.phone.is_vowel() {
                        prom.next().map(|s| s.prominence)
                    } else {
                        None
                    }
                })
                .collect();
            let (finals, lexical_partition) = self.segment(&sounds, &prominence);
            // The background model pays a constant cost per observed phone.
            // This is a finite acoustic grammar with heuristic lexical weights.
            let unknown = -(sounds.len() as f32) * 1.45;
            let z = log_sum_exp(unknown, lexical_partition);
            for (score, words) in finals {
                let Some(act) = interpret_tokens(&self.entries, &words, metre.intonation) else {
                    continue;
                };
                let p = mass * (score - z).exp();
                let entry = grouped.entry(act).or_insert((0., Vec::new(), 0.));
                entry.0 += p;
                if p > entry.2 {
                    entry.1 = words.iter().map(|&i| self.entries[i].orth).collect();
                    entry.2 = p;
                }
            }
        }
        let mut hypotheses: Vec<_> = grouped
            .into_iter()
            .map(|(act, (p, words, _))| LatticeParseHypothesis {
                surface_words: words,
                act,
                log_score: p.ln(),
                posterior: p,
            })
            .collect();
        hypotheses.sort_by(|a, b| b.posterior.total_cmp(&a.posterior));
        hypotheses.truncate(limit);
        let sum: f32 = hypotheses.iter().map(|h| h.posterior).sum();
        ParseDistribution {
            hypotheses,
            unresolved_mass: (1. - sum).clamp(0., 1.),
        }
    }

    fn segment(
        &self,
        sounds: &[&LatticeArc],
        prominence: &[Option<f32>],
    ) -> (Vec<(f32, Vec<usize>)>, f32) {
        let mut chart = vec![Vec::new(); sounds.len() + 1];
        chart[0].push((0., Vec::new()));
        let mut forward = vec![f32::NEG_INFINITY; sounds.len() + 1];
        forward[0] = 0.;
        for start in 0..sounds.len() {
            let prefixes = std::mem::take(&mut chart[start]);
            if prefixes.is_empty() {
                continue;
            }
            for (idx, entry) in self.entries.iter().enumerate() {
                let mut best = BTreeMap::new();
                for var in &entry.variants {
                    let m = var.phones.len();
                    if m == 0 {
                        continue;
                    }
                    let n = (m + 2).min(sounds.len() - start);
                    if n + 2 < m {
                        continue;
                    }
                    // Weighted Levenshtein over one lexical form. Two edits
                    // in length suffice for local coarticulation and missed spikes.
                    let mut prev: Vec<f32> = (0..=n).map(|i| i as f32 * 1.1).collect();
                    let mut next = vec![0.; n + 1];
                    for (i, &p) in var.phones.iter().enumerate() {
                        next[0] = (i + 1) as f32 * 1.1;
                        for j in 1..=n {
                            let at = start + j - 1;
                            let heard = sounds[at].phone;
                            let d = p.articulatory_distance(heard);
                            let stress = if var.stressed_vowel_pos == Some(i) {
                                prominence[at].map_or(0., |s| (1. - s) * 0.32)
                            } else {
                                0.
                            };
                            next[j] = (prev[j - 1] + d + stress)
                                .min(prev[j] + 1.1)
                                .min(next[j - 1] + 1.1);
                        }
                        std::mem::swap(&mut prev, &mut next);
                    }
                    for j in m.saturating_sub(2).max(1)..=n {
                        if prev[j] > (m as f32 * 0.36).max(0.55) {
                            continue;
                        }
                        let score = -4.5 * prev[j] - 1.2;
                        best.entry(start + j)
                            .and_modify(|v: &mut f32| *v = v.max(score))
                            .or_insert(score);
                    }
                }
                for (end, score) in best {
                    forward[end] = log_sum_exp(forward[end], forward[start] + score);
                    for (base, seq) in &prefixes {
                        let mut words = seq.clone();
                        words.push(idx);
                        chart[end].push((base + score, words));
                    }
                    prune_beam(&mut chart[end], 12);
                }
            }
        }
        (chart.pop().unwrap(), forward[sounds.len()])
    }
}

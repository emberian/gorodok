//! Prefix search proposes strings. Forward summation over the original matrix
//! recovers every alignment of each retained string; Viterbi supplies timing only.
use super::*;
use crate::phoneme::{LatticeArc, LatticeNode, NodeId, Phone};
use std::collections::BTreeMap;

const KEEP: usize = 32;
const NEG: f64 = f64::NEG_INFINITY;
fn add(a: f64, b: f64) -> f64 {
    if a == NEG || b == NEG {
        return a.max(b);
    }
    a.max(b) + (-(a - b).abs()).exp().ln_1p()
}

fn candidates(rows: &[Vec<f64>], beam_nats: f64) -> Vec<Vec<usize>> {
    let mut beam = vec![(Vec::new(), (0., NEG))];
    for row in rows {
        let peak = row.iter().copied().fold(NEG, f64::max);
        let labels: Vec<_> = (1..row.len())
            .filter(|&k| row[k] >= peak - beam_nats)
            .collect();
        let mut next = BTreeMap::new();
        for (prefix, (blank, nonblank)) in beam {
            let total = add(blank, nonblank);
            let entry = next.entry(prefix.clone()).or_insert((NEG, NEG));
            entry.0 = add(entry.0, total + row[0]);
            if let Some(&k) = prefix.last() {
                entry.1 = add(entry.1, nonblank + row[k]);
            }
            for &k in &labels {
                let previous = if prefix.last() == Some(&k) {
                    blank
                } else {
                    total
                };
                if previous == NEG {
                    continue;
                }
                let mut new = prefix.clone();
                new.push(k);
                let score = &mut next.entry(new).or_insert((NEG, NEG)).1;
                *score = add(*score, previous + row[k]);
            }
        }
        beam = next
            .into_iter()
            .filter(|(_, (blank, label))| *blank != NEG || *label != NEG)
            .collect();
        beam.sort_by(|a, b| add(b.1 .0, b.1 .1).total_cmp(&add(a.1 .0, a.1 .1)));
        beam.truncate(KEEP);
    }
    beam.into_iter().map(|(seq, _)| seq).collect()
}

type Run = (usize, usize, usize); // token, inclusive start, exclusive end
fn align(rows: &[Vec<f64>], seq: &[usize]) -> (f64, Vec<Run>) {
    let states = 2 * seq.len() + 1;
    let mut alpha = vec![NEG; states];
    alpha[0] = 0.;
    let mut best = alpha.clone();
    let mut trace = Vec::with_capacity(rows.len() * states);
    for row in rows {
        for s in (0..states).rev() {
            let label = if s % 2 == 1 { seq[s / 2] } else { 0 };
            let skip = s >= 3 && label != 0 && label != seq[s / 2 - 1];
            let mut mass = alpha[s];
            let (mut score, mut offset) = (best[s], 0);
            for d in 1..=if skip { 2 } else { s.min(1) } {
                mass = add(mass, alpha[s - d]);
                if best[s - d] > score {
                    score = best[s - d];
                    offset = d;
                }
            }
            alpha[s] = mass + row[label];
            best[s] = score + row[label];
            trace.push(offset as u8);
        }
    }
    let last = states - 1;
    let prev = last.saturating_sub(1);
    let mass = if last == 0 {
        alpha[0]
    } else {
        add(alpha[last], alpha[prev])
    };
    let mut s = if best[last] >= best[prev] { last } else { prev };
    let mut runs: Vec<_> = seq.iter().map(|&k| (k, rows.len(), 0)).collect();
    for t in (0..rows.len()).rev() {
        if s % 2 == 1 {
            runs[s / 2].1 = t;
            runs[s / 2].2 = runs[s / 2].2.max(t + 1);
        }
        s -= trace[t * states + last - s] as usize;
    }
    (mass, runs)
}

fn scalar(s: &str) -> Phone {
    use Phone::*;
    match s {
        "g" => G,
        "ʃ" => Sh,
        "ʒ" => Zh,
        "ɕ" => Sj,
        "ʑ" => Zj,
        "ɲ" => Nj,
        "ʎ" => Lj,
        "ɭ" => L,
        "ɾ" => R,
        "ɟ" => Gj,
        "c" => Kj,
        "ç" => Xj,
        "χ" => X,
        "ɑ" | "æ" => A,
        "ʊ" => U,
        "ʌ" => TurnA,
        "ɘ" => Y,
        "▁" => WordBreak,
        _ => Phone::CONSONANTS_AND_VOWELS
            .iter()
            .copied()
            .find(|p| p.ipa() == s)
            .unwrap_or(Noise),
    }
}

type TimedPhone = (Phone, usize, usize);
type Spelling = (Vec<TimedPhone>, f64);

/// Equal conditional weights for overlapping multi-scalar spellings in the
/// absence of lexical context. The acoustic model supplies the scalar mass.
fn compose(tokens: &[String], runs: &[Run]) -> Vec<Spelling> {
    use Phone::*;
    let mut paths = vec![(Vec::new(), 0.)];
    let mut i = 0;
    while i < runs.len() {
        let (k, start, mut end) = runs[i];
        let p = scalar(&tokens[k]);
        let mut options = vec![vec![(p, start, end)]];
        i += 1;
        if let Some(&(next, a, b)) = runs.get(i) {
            let s = tokens[next].as_str();
            let affricate = match (p, s) {
                (T, "s") => Some((Ts, Tj)),
                (D, "z") => Some((Dz, Dj)),
                // A long fricative has its own spelling (e.g. /t ɕː/);
                // do not consume its onset and leave a free length mark.
                (T, "ɕ" | "ʃ" | "ʂ") if !runs.get(i + 1).is_some_and(|r| tokens[r.0] == "ː") => Some((Ch, Tj)),
                (D, "ʑ" | "ʒ") => Some((Dzh, Dj)),
                _ => None,
            };
            if let Some((joined, soft)) = affricate {
                let mut second = scalar(s);
                let mut finish = b;
                i += 1;
                let softened = runs.get(i).is_some_and(|r| tokens[r.0] == "ʲ");
                if softened {
                    finish = runs[i].2;
                    second = second.soft_counterpart();
                    i += 1;
                }
                options = vec![
                    vec![(p, start, end), (second, a, finish)],
                    vec![(soft, start, finish)],
                ];
                if !softened {
                    options.push(vec![(joined, start, finish)]);
                }
            } else {
                let joined = match (p, s) {
                    (Sj, "ː") | (Sh, "ː" | "ʲ") => Some(Shch),
                    (L, "̴") => Some(L),
                    (p, "ʲ") if p.soft_counterpart() != p => Some(p.soft_counterpart()),
                    (p, "ː") if p.is_segmental() => Some(p),
                    _ => None,
                };
                if let Some(joined) = joined {
                    end = b;
                    options = vec![vec![(joined, start, end)]];
                    i += 1;
                }
            }
        }
        let log_choices = (options.len() as f64).ln();
        let mut expanded = Vec::new();
        for (prefix, lp) in paths {
            for suffix in &options {
                let mut seq = prefix.clone();
                seq.extend(suffix);
                expanded.push((seq, lp - log_choices));
            }
        }
        // Each omitted spelling is disjoint. Its mass stays in the residual.
        expanded.truncate(KEEP);
        paths = expanded;
    }
    paths
}

pub(super) fn decode(
    logp: &[f32],
    tokens: &[String],
    ac: &[(f32, Option<f32>)],
) -> AudioResult<PhonemeLattice> {
    decode_labels(logp, tokens.len(), ac, 9., |runs| compose(tokens, runs))
}

pub(super) fn decode_labels(
    logp: &[f32],
    stride: usize,
    ac: &[(f32, Option<f32>)],
    beam: f64,
    phones: impl Fn(&[Run]) -> Vec<Spelling>,
) -> AudioResult<PhonemeLattice> {
    let mut rows = Vec::new();
    for row in logp.chunks_exact(stride) {
        let z = row.iter().fold(NEG, |z, &p| add(z, p as f64));
        if !z.is_finite() {
            return Err("invalid posterior row".into());
        }
        rows.push(row.iter().map(|&p| p as f64 - z).collect::<Vec<_>>());
    }
    let frames = rows.len();
    let mut paths = BTreeMap::new();
    for seq in candidates(&rows, beam) {
        let (mass, runs) = align(&rows, &seq);
        for (path, conditional) in phones(&runs) {
            let v = paths.entry(path).or_insert(NEG);
            *v = add(*v, mass + conditional);
        }
    }
    let z = paths.values().copied().fold(NEG, add);
    // A path carries its entire mixture weight on entry. Internal nodes are
    // private to that timed path, so two analyses cannot splice their suffixes.
    let mut nodes = vec![LatticeNode { frame_20ms: 0 }];
    let mut arcs = Vec::new();
    let last = NodeId(u16::MAX);
    for (path, weight) in paths {
        let mut src = NodeId(0);
        if path.is_empty() {
            arcs.push(LatticeArc {
                src,
                dst: last,
                phone: Phone::PhraseBreak,
                log_prob: (weight - z) as f32,
                prosody: ArcProsody::zero_word_break(),
            });
        }
        for (i, &(phone, on, off)) in path.iter().enumerate() {
            // Halfway between adjacent CTC spikes approximates the phone
            // boundary. Limit extension into leading/trailing silence.
            let a = if i == 0 {
                on.saturating_sub(2)
            } else {
                (path[i - 1].2 + on) / 2
            };
            let b = if i + 1 == path.len() {
                (off + 2).min(frames)
            } else {
                (off + path[i + 1].1) / 2
            };
            let dst = if i + 1 == path.len() {
                last
            } else {
                if nodes.len() >= u16::MAX as usize - 1 {
                    return Err("utterance exceeds lattice node capacity".into());
                }
                nodes.push(LatticeNode {
                    frame_20ms: b as u16,
                });
                NodeId((nodes.len() - 1) as u16)
            };
            arcs.push(LatticeArc {
                src,
                dst,
                phone,
                log_prob: if i == 0 { (weight - z) as f32 } else { 0. },
                prosody: prosody(ac, a, b),
            });
            src = dst;
        }
    }
    let mut order: Vec<_> = (0..nodes.len()).collect();
    order.sort_by_key(|&i| nodes[i].frame_20ms);
    let mut ids = vec![NodeId(0); nodes.len()];
    for (i, &old) in order.iter().enumerate() {
        ids[old] = NodeId(i as u16);
    }
    nodes = order.iter().map(|&i| nodes[i]).collect();
    for arc in &mut arcs {
        arc.src = ids[arc.src.0 as usize];
        arc.dst = if arc.dst == last {
            NodeId(nodes.len() as u16)
        } else {
            ids[arc.dst.0 as usize]
        };
    }
    nodes.push(LatticeNode {
        frame_20ms: frames as u16,
    });
    // An observation-only estimate from the lower and upper band-energy deciles.
    let mut levels: Vec<_> = ac.iter().map(|v| v.0).collect();
    levels.sort_by(f32::total_cmp);
    let snr = if levels.is_empty() {
        0.
    } else {
        levels[9 * levels.len() / 10] - levels[levels.len() / 10]
    };
    let mut lattice = PhonemeLattice {
        aligned_paths: true,
        nodes,
        arcs,
        total_frames: frames as u16,
        snr_db: snr,
        retained_mass: z.exp().min(1.) as f32,
    };
    lattice.sort_arcs();
    Ok(lattice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapse_before_modifiers_and_normalize_by_complete_strings() {
        let symbols = ["<blk>", "t", "ʲ", "ɕ", "ː", "g", "ɐ", "ɔ"];
        let tokens = symbols.map(str::to_owned);
        let row = |values: &[(usize, f32)]| {
            let mut r = vec![f32::NEG_INFINITY; tokens.len()];
            for &(i, p) in values {
                r[i] = p.ln();
            }
            r
        };
        let probs = [
            row(&[(1, 1.)]),
            row(&[(1, 1.)]),
            row(&[(0, 1.)]),
            row(&[(0, 0.4), (2, 0.6)]),
            row(&[(3, 1.)]),
            row(&[(0, 1.)]),
            row(&[(4, 1.)]),
            row(&[(5, 1.)]),
            row(&[(6, 0.3), (7, 0.7)]),
        ]
        .concat();
        let l = decode(&probs, &tokens, &[]).unwrap();
        l.validate().unwrap();
        for (cons, p) in [(Phone::T, 0.4), (Phone::Tj, 0.6)] {
            for (v, q) in [(Phone::TurnA, 0.3), (Phone::OpenO, 0.7)] {
                let mass = l.sequence_log_prob(&[cons, Phone::Shch, Phone::G, v]).exp();
                assert!((mass - p * q).abs() < 1e-5, "{mass}");
            }
        }
        let repeat = [row(&[(1, 1.)]), row(&[(0, 1.)]), row(&[(1, 1.)])].concat();
        assert_eq!(
            decode(&repeat, &tokens, &[]).unwrap().debug_best_ipa(),
            "tt"
        );
    }

    #[test]
    fn overlapping_ts_spellings_share_one_scalar_probability() {
        let tokens = ["<blk>", "t", "s"].map(str::to_owned);
        let lp = [
            f32::NEG_INFINITY,
            0.,
            f32::NEG_INFINITY,
            0.,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
            0.,
        ];
        let lattice = decode(&lp, &tokens, &[]).unwrap();
        for phones in [vec![Phone::Ts], vec![Phone::T, Phone::S], vec![Phone::Tj]] {
            assert!((lattice.sequence_log_prob(&phones).exp() - 1. / 3.).abs() < 1e-6);
        }
    }

    #[test]
    fn retained_mass_counts_every_alignment_of_each_kept_prefix() {
        let tokens = ["<blk>".to_string(), "a".to_string(), "i".to_string()];
        let n = 7;
        let row = [0.22f32, 0.43, 0.35];
        let lp = row.map(f32::ln).repeat(n);
        let l = decode(&lp, &tokens, &[]).unwrap();
        let mut brute = BTreeMap::new();
        for mut word in 0..3usize.pow(n as u32) {
            let mut probability = 1.;
            let mut prev = 0;
            let mut seq = Vec::new();
            for _ in 0..n {
                let k = word % 3;
                word /= 3;
                probability *= row[k];
                if k != 0 && prev != k {
                    seq.push(if k == 1 { Phone::A } else { Phone::I });
                }
                prev = k;
            }
            *brute.entry(seq).or_insert(0.) += probability;
        }
        let mut represented = 0.;
        for (seq, p) in brute {
            let actual = l.sequence_log_prob(&seq).exp();
            if actual > 0. {
                assert!((actual - p).abs() < 1e-5);
                represented += p;
            }
        }
        assert!(l.retained_mass < 1.);
        assert!((l.retained_mass - represented).abs() < 1e-5);
    }
}

//! Russian phonological G2P across regional & learner dialects, multi-arc phoneme
//! lattice synthesis with Bryzgunova intonation contours (ИК-1/2/3), and lattice-to-speech-act
//! parsing preserving verbal aspect (НСВ/СВ), case-sensitive SVO/OVS argument roles,
//! bilateral commitment acts, unresolved acoustic mass, and Russian evidential xenomarkers
//! (`мол`, `дескать`, `говорят`, `якобы`, `будто`, `оказывается`).

mod acoustic;

use crate::phoneme::{
    log_sum_exp, ArcProsody, IntonationContour, LatticeArc, LatticeNode, NodeId, Phone,
    PhonemeLattice,
};
use std::collections::BTreeMap;

/// Speaker phonological profile shaping vowel reduction, consonant realizations, and L2 confusions.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialectProfile {
    /// Standard central Russian (*аканье* + *иканье*, `[ɡ]`).
    MoscowStandard,
    /// Northern Russian (*оканье*: unstressed `о` retained as `[ɔ]`, distinguishing `о` from `а`).
    NorthernOkanje,
    /// Southern Russian (fricative `[ɣ]` for `г`, strong *яканье* `[a]` in first pretonic after soft).
    SouthernGfricative,
    /// Russian learner accent: configurable rates in `[0.0, 1.0]` for hard/soft consonant merger,
    /// unreduced spelling-pronunciation of unstressed `о`, and `ы`/`и` confusion.
    Learner {
        hard_soft_merge: f32,
        unreduced_o: f32,
        yi_merge: f32,
    },
}

impl DialectProfile {
    pub const STANDARD_VARIANTS: &'static [DialectProfile] = &[
        DialectProfile::MoscowStandard,
        DialectProfile::NorthernOkanje,
        DialectProfile::SouthernGfricative,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VowelSlot {
    Stressed,
    Pretonic1,
    OtherUnstressed,
}

#[derive(Clone, Debug)]
struct RawToken {
    plain: String,
    letters: Vec<(char, bool)>,
    is_proclitic: bool,
    phrase_pause_after: bool,
}

const PROCLITICS: &[&str] = &[
    "в", "во", "с", "со", "к", "ко", "у", "о", "об", "из", "от", "по", "за", "на", "не", "ни", "до",
];
const ENCLITICS_OR_PARTICLES: &[&str] = &["бы", "б", "же", "ж", "ли", "ль", "де", "то"];

fn is_russian_vowel_char(c: char) -> bool {
    matches!(c, 'а' | 'о' | 'у' | 'ы' | 'э' | 'я' | 'ё' | 'ю' | 'и' | 'е')
}

fn is_iotated_vowel_char(c: char) -> bool {
    matches!(c, 'я' | 'ё' | 'ю' | 'е')
}

fn is_softening_char(c: char) -> bool {
    matches!(c, 'е' | 'ё' | 'и' | 'ю' | 'я' | 'ь')
}

fn always_hard_char(c: char) -> bool {
    matches!(c, 'ж' | 'ш' | 'ц')
}

fn always_soft_char(c: char) -> bool {
    matches!(c, 'ч' | 'щ' | 'й')
}

fn base_consonant_phone(c: char, dialect: DialectProfile) -> Option<Phone> {
    match c {
        'б' => Some(Phone::B),
        'в' => Some(Phone::V),
        'г' => Some(match dialect {
            DialectProfile::SouthernGfricative => Phone::Gamma,
            _ => Phone::G,
        }),
        'д' => Some(Phone::D),
        'ж' => Some(Phone::Zh),
        'з' => Some(Phone::Z),
        'й' => Some(Phone::J),
        'к' => Some(Phone::K),
        'л' => Some(Phone::L),
        'м' => Some(Phone::M),
        'н' => Some(Phone::N),
        'п' => Some(Phone::P),
        'р' => Some(Phone::R),
        'с' => Some(Phone::S),
        'т' => Some(Phone::T),
        'ф' => Some(Phone::F),
        'х' => Some(Phone::X),
        'ц' => Some(Phone::Ts),
        'ч' => Some(Phone::Ch),
        'ш' => Some(Phone::Sh),
        'щ' => Some(Phone::Shch),
        _ => None,
    }
}

fn tokenize_russian(text: &str) -> Vec<RawToken> {
    let mut out: Vec<RawToken> = Vec::new();
    let mut cur: Vec<(char, bool)> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\u{0301}' {
            if let Some(last) = cur.last_mut() {
                last.1 = true;
            }
            i += 1;
            continue;
        }
        let lc = c.to_lowercase().next().unwrap_or(c);
        let is_cyr = lc == 'ё' || ('а'..='я').contains(&lc);
        if is_cyr {
            let mut marked = lc == 'ё';
            if i + 1 < chars.len() && chars[i + 1] == '\u{0301}' {
                marked = true;
                i += 1;
            }
            cur.push((lc, marked));
        } else if c == '-' && !cur.is_empty() {
            let tail: String = chars[i + 1..]
                .iter()
                .take_while(|&&x| x == 'ё' || ('а'..='я').contains(&x.to_lowercase().next().unwrap_or(x)))
                .map(|x| x.to_lowercase().next().unwrap_or(*x))
                .collect();
            if tail == "де" {
                let plain: String = cur.iter().map(|x| x.0).collect();
                let is_proclitic = PROCLITICS.contains(&plain.as_str()) && !cur.iter().any(|x| x.1);
                out.push(RawToken {
                    plain,
                    letters: std::mem::take(&mut cur),
                    is_proclitic,
                    phrase_pause_after: false,
                });
            }
        } else {
            if !cur.is_empty() {
                let plain: String = cur.iter().map(|x| x.0).collect();
                let is_proclitic = PROCLITICS.contains(&plain.as_str()) && !cur.iter().any(|x| x.1);
                out.push(RawToken {
                    plain,
                    letters: std::mem::take(&mut cur),
                    is_proclitic,
                    phrase_pause_after: false,
                });
            }
            if matches!(c, ';' | ':' | '—' | '\n') {
                if let Some(prev_tok) = out.last_mut() {
                    prev_tok.phrase_pause_after = true;
                }
            }
        }
        i += 1;
    }
    if !cur.is_empty() {
        let plain: String = cur.iter().map(|x| x.0).collect();
        let is_proclitic = PROCLITICS.contains(&plain.as_str()) && !cur.iter().any(|x| x.1);
        out.push(RawToken {
            plain,
            letters: cur,
            is_proclitic,
            phrase_pause_after: false,
        });
    }
    out
}

fn apply_orthographic_exceptions(word: &RawToken) -> Vec<(char, bool)> {
    let p = word.plain.as_str();
    let mapped: Option<&str> = match p {
        "что" => Some("што"),
        "чтобы" => Some("штобы"),
        "ничто" => Some("ништо"),
        "конечно" => Some("конешно"),
        "скучно" => Some("скушно"),
        "нарочно" => Some("нарошно"),
        "его" => Some("ево"),
        "сегодня" => Some("севодня"),
        "солнце" => Some("сонце"),
        "сейчас" => Some("сечас"),
        "пожалуйста" => Some("пожалуста"),
        "здравствуй" => Some("здраствуй"),
        "здравствуйте" => Some("здраствуйте"),
        "чувство" => Some("чуство"),
        "лестница" => Some("лесница"),
        "счастье" => Some("щастье"),
        "мягкий" => Some("мяхкий"),
        "легко" => Some("лехко"),
        "лёгкий" => Some("лёхкий"),
        "бог" => Some("бох"),
        _ => None,
    };

    let mut w: Vec<(char, bool)> = if let Some(rep) = mapped {
        let orig_marked_vowel = word
            .letters
            .iter()
            .filter(|(c, _)| is_russian_vowel_char(*c))
            .position(|(_, m)| *m);
        let mut v_idx = 0usize;
        rep.chars()
            .map(|ch| {
                if is_russian_vowel_char(ch) {
                    let m = orig_marked_vowel == Some(v_idx) || ch == 'ё';
                    v_idx += 1;
                    (ch, m)
                } else {
                    (ch, false)
                }
            })
            .collect()
    } else {
        word.letters.clone()
    };

    let plain_now: String = w.iter().map(|x| x.0).collect();
    let ogo_keep = ["много", "немного", "строго", "дорого", "убого", "ого"];
    if plain_now.chars().count() > 3
        && (plain_now.ends_with("ого") || plain_now.ends_with("его"))
        && !ogo_keep.contains(&plain_now.as_str())
    {
        let n = w.len();
        w[n - 2].0 = 'в';
    }

    let plain_ref: String = w.iter().map(|x| x.0).collect();
    for suf in ["ться", "тся"] {
        if plain_ref.ends_with(suf) {
            let cut = w.len() - suf.chars().count();
            let last_marked = w.last().map(|x| x.1).unwrap_or(false);
            w.truncate(cut);
            w.push(('ц', false));
            w.push(('а', last_marked));
            break;
        }
    }

    let mut out = Vec::with_capacity(w.len());
    let mut i = 0;
    while i < w.len() {
        let c0 = w[i].0;
        let c1 = w.get(i + 1).map(|x| x.0);
        let c2 = w.get(i + 2).map(|x| x.0);
        if matches!(c0, 'с' | 'з' | 'ж') && c1 == Some('ч') {
            out.push(('щ', false));
            i += 2;
            continue;
        }
        if (c0 == 'з' && c1 == Some('д') && c2 == Some('н'))
            || (c0 == 'с' && c1 == Some('т') && matches!(c2, Some('н') | Some('л')))
        {
            out.push((c0, false));
            i += 2;
            continue;
        }
        if c0 == 'р' && c1 == Some('д') && c2 == Some('ц') {
            out.push(w[i]);
            out.push(('ц', false));
            i += 3;
            continue;
        }
        if matches!(c0, 'д' | 'т') && c1 == Some('ц') {
            out.push(('ц', false));
            i += 2;
            continue;
        }
        if c0 == 'г' && matches!(c1, Some('к') | Some('ч')) {
            out.push(('х', false));
            i += 1;
            continue;
        }
        out.push(w[i]);
        i += 1;
    }
    out
}

/// One segmental slot before lattice expansion, retaining underlying letter cues for dialect/L2 branching.
#[derive(Clone, Debug)]
pub struct TranscribedPhone {
    pub primary: Phone,
    pub underlying_o: bool,
    pub word_index: usize,
    pub stressed: bool,
    pub prosodic_word_end: bool,
    pub phrase_pause_after: bool,
}

/// Transcribes stress-marked Russian text into canonical segmental slots for a given `DialectProfile`,
/// joining proclitics (`не`, `в`, `с`, `из`, `к`, `от`, ...) into the following prosodic word so
/// regressive voicing assimilation, post-hard-consonant `и -> [ɨ]`, and pretonic vowel reduction
/// operate across clitic boundaries.
pub fn transcribe_russian(text: &str, dialect: DialectProfile) -> Vec<TranscribedPhone> {
    let tokens = tokenize_russian(text);
    if tokens.is_empty() {
        return Vec::new();
    }

    let mut prosodic_groups: Vec<Vec<(usize, &RawToken)>> = Vec::new();
    let mut pending: Vec<(usize, &RawToken)> = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.is_proclitic && !tok.phrase_pause_after && idx + 1 < tokens.len() {
            pending.push((idx, tok));
        } else if ENCLITICS_OR_PARTICLES.contains(&tok.plain.as_str())
            && !prosodic_groups.is_empty()
            && pending.is_empty()
            && !prosodic_groups
                .last()
                .and_then(|g| g.last())
                .map_or(false, |(_, t)| t.phrase_pause_after)
        {
            prosodic_groups.last_mut().unwrap().push((idx, tok));
        } else {
            pending.push((idx, tok));
            prosodic_groups.push(std::mem::take(&mut pending));
        }
    }
    if !pending.is_empty() {
        prosodic_groups.push(pending);
    }

    let mut all_phones: Vec<TranscribedPhone> = Vec::new();

    for group in &prosodic_groups {
        struct GroupLetter {
            ch: char,
            marked: bool,
            word_idx: usize,
            token_initial: bool,
            token_final: bool,
        }
        let mut gletters: Vec<GroupLetter> = Vec::new();
        for &(w_idx, tok) in group {
            let norm = apply_orthographic_exceptions(tok);
            let n = norm.len();
            for (k, &(ch, marked)) in norm.iter().enumerate() {
                gletters.push(GroupLetter {
                    ch,
                    marked,
                    word_idx: w_idx,
                    token_initial: k == 0,
                    token_final: k + 1 == n,
                });
            }
        }

        let vowel_positions: Vec<usize> = gletters
            .iter()
            .enumerate()
            .filter(|(_, l)| is_russian_vowel_char(l.ch))
            .map(|(i, _)| i)
            .collect();

        let mut stress_syllable: Option<usize> =
            vowel_positions.iter().position(|&li| gletters[li].marked);
        if stress_syllable.is_none() && !vowel_positions.is_empty() {
            if vowel_positions.len() == 1 {
                stress_syllable = Some(0);
            } else {
                let host_first = vowel_positions
                    .iter()
                    .position(|&li| !tokens[gletters[li].word_idx].is_proclitic)
                    .unwrap_or(0);
                stress_syllable = Some(host_first);
            }
        }

        let mut group_phones: Vec<TranscribedPhone> = Vec::new();
        let mut prev_vowel_or_start = true;
        let mut vowel_ord = 0usize;
        let mut i = 0usize;
        while i < gletters.len() {
            let gl = &gletters[i];
            if is_russian_vowel_char(gl.ch) {
                let after_sign = i > 0 && matches!(gletters[i - 1].ch, 'ь' | 'ъ');
                let iot = (is_iotated_vowel_char(gl.ch)
                    && (prev_vowel_or_start || gl.token_initial || after_sign))
                    || (gl.ch == 'и' && after_sign);
                if iot {
                    group_phones.push(TranscribedPhone {
                        primary: Phone::J,
                        underlying_o: false,
                        word_index: gl.word_idx,
                        stressed: false,
                        prosodic_word_end: false,
                        phrase_pause_after: false,
                    });
                }
                let prev_cons = group_phones.last().and_then(|tp| {
                    if !tp.primary.is_vowel() {
                        Some(tp.primary)
                    } else {
                        None
                    }
                });
                let after_soft = iot || prev_cons.map_or(false, |p| p.is_palatalized());
                let after_hard_sib = prev_cons
                    .map_or(false, |p| matches!(p, Phone::Zh | Phone::Sh | Phone::Ts));
                // Close-juncture `к Ива́ну` / `с Игна́тием`: token-initial `и` after hard proclitic consonant -> `[ɨ]`!
                let after_hard_juncture =
                    gl.token_initial && i > 0 && prev_cons.map_or(false, |p| !p.is_palatalized());

                let slot = match stress_syllable {
                    Some(ss) if vowel_ord == ss => VowelSlot::Stressed,
                    Some(ss) if ss > 0 && vowel_ord + 1 == ss => VowelSlot::Pretonic1,
                    _ => VowelSlot::OtherUnstressed,
                };
                let underlying_o = matches!(gl.ch, 'о' | 'ё');
                let v_phone = realize_russian_vowel(
                    gl.ch,
                    slot,
                    after_soft,
                    after_hard_sib || after_hard_juncture,
                    i == 0,
                    gl.token_final,
                    dialect,
                );
                group_phones.push(TranscribedPhone {
                    primary: v_phone,
                    underlying_o,
                    word_index: gl.word_idx,
                    stressed: slot == VowelSlot::Stressed,
                    prosodic_word_end: false,
                    phrase_pause_after: false,
                });
                vowel_ord += 1;
                prev_vowel_or_start = true;
                i += 1;
            } else if let Some(base_p) = base_consonant_phone(gl.ch, dialect) {
                let mut j = i;
                while j + 1 < gletters.len()
                    && gletters[j + 1].ch == gl.ch
                    && gletters[j + 1].word_idx == gl.word_idx
                    && gl.ch != 'й'
                {
                    j += 1;
                }
                let next_ch = gletters.get(j + 1).and_then(|nx| {
                    if nx.word_idx == gl.word_idx {
                        Some(nx.ch)
                    } else {
                        None
                    }
                });
                let mut p = base_p;
                if !always_hard_char(gl.ch)
                    && !always_soft_char(gl.ch)
                    && next_ch.map_or(false, is_softening_char)
                {
                    p = base_p.soft_counterpart();
                }
                group_phones.push(TranscribedPhone {
                    primary: p,
                    underlying_o: false,
                    word_index: gl.word_idx,
                    stressed: false,
                    prosodic_word_end: false,
                    phrase_pause_after: false,
                });
                prev_vowel_or_start = false;
                i = j + 1;
            } else {
                prev_vowel_or_start = false;
                i += 1;
            }
        }

        // Regressive voicing assimilation + final devoicing across the prosodic word
        // (`/v, vʲ/` devoice before voiceless obstruents and word-finally, without triggering voicing!).
        let m = group_phones.len();
        for k in (0..m).rev() {
            let p = group_phones[k].primary;
            if p.is_vowel() || !p.is_obstruent() {
                continue;
            }
            if k + 1 == m {
                group_phones[k].primary = p.devoiced();
            } else {
                let next_p = group_phones[k + 1].primary;
                if !next_p.is_vowel() && next_p.is_obstruent() {
                    let next_is_v = matches!(next_p, Phone::V | Phone::Vj);
                    if next_p.is_voiced() && !next_is_v {
                        group_phones[k].primary = p.voiced_obstruent();
                    } else if !next_p.is_voiced() {
                        group_phones[k].primary = p.devoiced();
                    }
                }
            }
        }

        let pause_after = group
            .last()
            .map_or(false, |(_, tok)| tok.phrase_pause_after);
        if let Some(last) = group_phones.last_mut() {
            last.prosodic_word_end = true;
            last.phrase_pause_after = pause_after;
        }
        all_phones.extend(group_phones);
    }

    all_phones
}

fn realize_russian_vowel(
    ch: char,
    slot: VowelSlot,
    after_soft: bool,
    after_hard_retract: bool,
    prosodic_initial: bool,
    token_final: bool,
    dialect: DialectProfile,
) -> Phone {
    let underlying = match ch {
        'а' | 'я' => Phone::A,
        'о' | 'ё' => Phone::O,
        'у' | 'ю' => Phone::U,
        'ы' => Phone::Y,
        'и' => {
            if after_hard_retract {
                Phone::Y
            } else {
                Phone::I
            }
        }
        'э' => Phone::Eps,
        _ => {
            if after_soft {
                Phone::E
            } else {
                Phone::Eps
            }
        }
    };

    if slot == VowelSlot::Stressed {
        return underlying;
    }

    let near_stress = slot == VowelSlot::Pretonic1 || prosodic_initial;
    match underlying {
        Phone::O => match dialect {
            DialectProfile::NorthernOkanje => Phone::OpenO,
            _ => {
                if after_soft {
                    Phone::NearI
                } else if near_stress {
                    Phone::TurnA
                } else {
                    Phone::Schwa
                }
            }
        },
        Phone::A => {
            if after_soft {
                if matches!(dialect, DialectProfile::SouthernGfricative) && slot == VowelSlot::Pretonic1 {
                    Phone::A
                } else if token_final && slot == VowelSlot::OtherUnstressed {
                    Phone::Schwa
                } else {
                    Phone::NearI
                }
            } else if near_stress {
                Phone::TurnA
            } else {
                Phone::Schwa
            }
        }
        Phone::E | Phone::Eps => {
            if after_hard_retract {
                Phone::Y
            } else {
                Phone::NearI
            }
        }
        other => other,
    }
}

/// Synthesizes a multi-hypothesis 50 Hz `PhonemeLattice` for a spoken Russian utterance,
/// using zero-frame `WordBreak` transitions between close-juncture prosodic words and
/// 120 ms `PhraseBreak` pauses at explicit phrase boundaries (`;` / `:` / `—` / `\n`).
pub fn synthesize_russian_lattice(
    stress_marked_text: &str,
    dialect: DialectProfile,
    contour: IntonationContour,
    snr_db: f32,
) -> PhonemeLattice {
    let segs = transcribe_russian(stress_marked_text, dialect);
    if segs.is_empty() {
        return PhonemeLattice {
            nodes: vec![LatticeNode { frame_20ms: 0 }, LatticeNode { frame_20ms: 2 }],
            arcs: vec![LatticeArc {
                src: NodeId(0),
                dst: NodeId(1),
                phone: Phone::Noise,
                log_prob: 0.0,
                prosody: ArcProsody::neutral_consonant(40, false),
            }],
            total_frames: 2,
            snr_db,
            retained_mass: 0.05,
            aligned_paths: false,
        };
    }

    let stressed_indices: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.stressed)
        .map(|(i, _)| i)
        .collect();
    let ik_center_idx = match contour {
        IntonationContour::Ik2WhOrEmphasis => stressed_indices.first().copied(),
        IntonationContour::Ik1Declarative | IntonationContour::Ik3PolarQuestion => {
            stressed_indices.last().copied()
        }
    };

    let mut nodes = vec![LatticeNode { frame_20ms: 0 }];
    let mut arcs = Vec::new();
    let mut cur_frame: u16 = 0;

    for (idx, seg) in segs.iter().enumerate() {
        let p = seg.primary;
        let is_center = ik_center_idx == Some(idx);
        let dur_frames: u16 = if p.is_vowel() {
            if seg.stressed {
                if is_center { 8 } else { 7 }
            } else if matches!(p, Phone::TurnA | Phone::OpenO) {
                5
            } else {
                3
            }
        } else if p == Phone::Shch {
            6
        } else {
            4
        };

        let src = NodeId((nodes.len() - 1) as u16);
        cur_frame += dur_frames;
        nodes.push(LatticeNode { frame_20ms: cur_frame });
        let dst = NodeId((nodes.len() - 1) as u16);
        let dur_ms = dur_frames * 20;

        let prosody = if p.is_vowel() {
            let (energy_db, pitch_st, slope) = if is_center {
                match contour {
                    IntonationContour::Ik1Declarative => (-12.5, Some(-1.0), -3.6),
                    IntonationContour::Ik2WhOrEmphasis => (-10.0, Some(2.5), -4.5),
                    IntonationContour::Ik3PolarQuestion => (-11.5, Some(4.8), 5.6),
                }
            } else if seg.stressed {
                (-14.0, Some(1.2), 0.3)
            } else {
                (-20.5, Some(-0.6), -0.2)
            };
            ArcProsody {
                duration_ms: dur_ms,
                energy_db,
                pitch_st,
                pitch_slope_st: slope,
            }
        } else {
            ArcProsody::neutral_consonant(dur_ms, p.is_voiced())
        };

        let mut candidates: Vec<(Phone, f32)> = Vec::new();
        match dialect {
            DialectProfile::Learner {
                hard_soft_merge,
                unreduced_o,
                yi_merge,
            } => {
                let mut main_w = 1.0f32;
                if !p.is_vowel() && p.is_palatalized() && p.hard_counterpart() != p && hard_soft_merge > 0.01 {
                    let m = hard_soft_merge.clamp(0.0, 0.95);
                    candidates.push((p.hard_counterpart(), m));
                    main_w -= m;
                } else if p == Phone::Y && yi_merge > 0.01 {
                    let m = yi_merge.clamp(0.0, 0.95);
                    candidates.push((Phone::I, m));
                    main_w -= m;
                } else if seg.underlying_o && !seg.stressed && unreduced_o > 0.01 {
                    let m = unreduced_o.clamp(0.0, 0.95);
                    candidates.push((Phone::O, m));
                    main_w -= m;
                }
                if main_w > 0.02 {
                    candidates.push((p, main_w));
                }
            }
            _ => {
                candidates.push((p, 0.90));
                let minor = match p {
                    Phone::TurnA => Some(Phone::A),
                    Phone::Schwa => Some(Phone::TurnA),
                    Phone::NearI => Some(Phone::I),
                    Phone::OpenO => Some(Phone::O),
                    Phone::Tj => Some(Phone::Ts),
                    Phone::Shch => Some(Phone::Sh),
                    _ if !p.is_vowel() && p.is_palatalized() && p.hard_counterpart() != p => {
                        Some(p.hard_counterpart())
                    }
                    _ => None,
                };
                if let Some(alt) = minor {
                    candidates.push((alt, 0.10));
                }
            }
        }

        for (cand_p, w) in candidates {
            arcs.push(LatticeArc {
                src,
                dst,
                phone: cand_p,
                log_prob: w.max(1e-4).ln(),
                prosody,
            });
        }

        // Zero-width `WordBreak` (0 frames) between close-juncture prosodic words, or 6-frame `PhraseBreak` on audible pause!
        if seg.prosodic_word_end && idx + 1 < segs.len() {
            let b_src = dst;
            if seg.phrase_pause_after {
                cur_frame += 6;
                nodes.push(LatticeNode { frame_20ms: cur_frame });
                let b_dst = NodeId((nodes.len() - 1) as u16);
                arcs.push(LatticeArc {
                    src: b_src,
                    dst: b_dst,
                    phone: Phone::PhraseBreak,
                    log_prob: 0.0,
                    prosody: ArcProsody {
                        duration_ms: 120,
                        energy_db: -55.0,
                        pitch_st: None,
                        pitch_slope_st: 0.0,
                    },
                });
            } else {
                nodes.push(LatticeNode { frame_20ms: cur_frame });
                let b_dst = NodeId((nodes.len() - 1) as u16);
                arcs.push(LatticeArc {
                    src: b_src,
                    dst: b_dst,
                    phone: Phone::WordBreak,
                    log_prob: 0.0,
                    prosody: ArcProsody::zero_word_break(),
                });
            }
        }
    }

    let mut lat = PhonemeLattice {
        nodes,
        arcs,
        total_frames: cur_frame,
        snr_db,
        retained_mass: 1.0,
            aligned_paths: false,
    };
    lat.normalize_locally();
    lat
}

// ============================================================================
// Russian Aspect, Evidential Xenomarkers, Case Roles, & Lattice Parser
// ============================================================================

/// Russian verbal aspect (*вид глагола*).
#[derive(borsh::BorshSerialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum VerbalAspect {
    /// Несовершенный вид (НСВ): ongoing process, attempt, repeated habit, or annulled result.
    Imperfective,
    /// Совершенный вид (СВ): bounded event reaching its internal result boundary.
    Perfective,
}

/// Surface Russian evidential / epistemic stance marker.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EvidentialMarker {
    Direct,
    Mol,
    Govoryat,
    Yakoby,
    Okazyvaetsya,
}

/// Decomposed evidential source (`Direct` vs `NamedReport` vs `AnonymousReport`) so nested
/// utterances like «Говорят, якобы Фёдор открыл сундук» preserve both source and dubitative stance!
#[derive(borsh::BorshSerialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EvidentialSource {
    Direct,
    NamedReport(&'static str),
    AnonymousReport,
}

/// Speaker epistemic stance laid over `EvidentialSource`.
#[derive(borsh::BorshSerialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EpistemicStance {
    /// Speaker vouches (when `Direct`) or neutrally relays report (`мол` / `говорят`).
    Vouch,
    /// Dubitative distance / skepticism (`якобы` / `будто` — over testimony OR a dubious surface facet!).
    Dubitative,
    /// Mirative discovery (`оказывается` — newly acquired evidence contradicting prior expectation).
    Mirative,
}

#[derive(borsh::BorshSerialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ActionPredicate {
    Open,       // откры́л / открыва́л / откры́ли
    Take,       // взял / брал / взя́ли
    BreakSeal,  // слома́л / лома́л / слома́ли / снял
    SealIntact, // запеча́тана / цела́ (stative / resultative inspection predicate!)
    Carry,      // отнёс / относи́л / отнеси́
    Leave,      // ушёл / уходи́л / выходи́л
    Nurse,      // вы́ходил (СВ, nursed to health — stress-minimal homograph with выходи́л!)
    Pour,       // насы́пал (СВ) vs насыпа́л (НСВ)
    Cut,        // отре́зал (СВ) vs отреза́л (НСВ)
    Return,     // верну́л / возвраща́л
    See,        // уви́дел / ви́дел
    PledgeAct,  // пообеща́л / обеща́л / отнесу́
}

#[derive(borsh::BorshSerialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum QuestionKind {
    Repeat,
    PolarYesNo,
    Who,
    Where,
    When,
    WithWhat,
    HowKnow,
}

#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum LexicalEntity {
    PersonName(&'static str),
    ObjectKind(&'static str),
    PlaceKind(&'static str),
}

#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ClaimProposition {
    pub subject: Option<LexicalEntity>,
    pub predicate: ActionPredicate,
    pub aspect: VerbalAspect,
    pub object: Option<LexicalEntity>,
    pub instrument: Option<LexicalEntity>,
    pub place: Option<LexicalEntity>,
    pub polarity: bool,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ParsedSpeechAct {
    Assert {
        proposition: ClaimProposition,
        evidential: EvidentialMarker,
        attributed_source: Option<&'static str>,
        source_kind: EvidentialSource,
        stance: EpistemicStance,
    },
    Ask {
        kind: QuestionKind,
        focus: Option<ClaimProposition>,
    },
    Pledge {
        promisor: Option<&'static str>,
        action: ActionPredicate,
        object: Option<LexicalEntity>,
        place: Option<LexicalEntity>,
    },
    Accept,
    Refuse,
    Evade,
}

#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, Debug)]
pub enum SpeechActIntent {
    Assert {
        proposition: ClaimProposition,
        source: EvidentialSource,
        stance: EpistemicStance,
    },
    Ask {
        kind: QuestionKind,
        focus: Option<ClaimProposition>,
    },
    Pledge {
        promisor: &'static str,
        object: Option<LexicalEntity>,
        place: Option<LexicalEntity>,
    },
    Accept,
    Refuse,
    Evade,
    Recite {
        source_seq: crate::percept::PerceptSeq,
    },
}

impl ClaimProposition {
    pub fn slots(&self) -> crate::weakening::Slots<'_, ActionPredicate, LexicalEntity> {
        crate::weakening::Slots {
            subject: self.subject.as_ref(),
            predicate: &self.predicate,
            perfective: self.aspect == VerbalAspect::Perfective,
            object: self.object.as_ref(),
            instrument: self.instrument.as_ref(),
            place: self.place.as_ref(),
            positive: self.polarity,
        }
    }

    /// `weaker` is true whenever `self` is.
    pub fn entails(&self, weaker: &Self) -> bool {
        crate::weakening::entails(&self.slots(), &weaker.slots())
    }

    pub fn episode(
        subject: Option<&'static str>,
        predicate: ActionPredicate,
        aspect: VerbalAspect,
        object: Option<&'static str>,
        polarity: bool,
    ) -> Self {
        Self {
            subject: subject.map(LexicalEntity::PersonName),
            predicate,
            aspect,
            object: object.map(LexicalEntity::ObjectKind),
            instrument: None,
            place: None,
            polarity,
        }
    }
}

impl SpeechActIntent {
    pub fn meaning(&self) -> Option<ParsedSpeechAct> {
        Some(match self {
            Self::Assert {
                proposition,
                source,
                stance,
            } => ParsedSpeechAct::Assert {
                proposition: proposition.clone(),
                source_kind: *source,
                stance: *stance,
                attributed_source: if let EvidentialSource::NamedReport(n) = source {
                    Some(*n)
                } else {
                    None
                },
                evidential: match (source, stance) {
                    (EvidentialSource::NamedReport(_), _) => EvidentialMarker::Mol,
                    (EvidentialSource::AnonymousReport, _) => EvidentialMarker::Govoryat,
                    (_, EpistemicStance::Mirative) => EvidentialMarker::Okazyvaetsya,
                    (_, EpistemicStance::Dubitative) => EvidentialMarker::Yakoby,
                    _ => EvidentialMarker::Direct,
                },
            },
            Self::Ask { kind, focus } => ParsedSpeechAct::Ask {
                kind: *kind,
                focus: focus.clone(),
            },
            Self::Pledge { promisor, object, place } => ParsedSpeechAct::Pledge {
                promisor: Some(promisor),
                action: ActionPredicate::PledgeAct,
                object: object.clone(),
                place: place.clone(),
            },
            Self::Accept => ParsedSpeechAct::Accept,
            Self::Refuse => ParsedSpeechAct::Refuse,
            Self::Evade => ParsedSpeechAct::Evade,
            Self::Recite { .. } => return None,
        })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct LatticeParseHypothesis {
    pub surface_words: Vec<&'static str>,
    pub act: ParsedSpeechAct,
    /// Log-sum-exp acoustic + prosodic score across all derivations of `act`.
    pub log_score: f32,
    /// Unconditional posterior probability in `[0.0, 1.0]` (`sum(posterior) + unresolved_mass == 1.0`).
    pub posterior: f32,
}

/// Complete recognition distribution preserving `unresolved_mass` (`Phone::Noise`, pruned paths,
/// or out-of-grammar material) so muffled utterances never renormalize weak parses to `1.0`.
#[derive(Clone, PartialEq, Debug)]
pub struct ParseDistribution {
    pub hypotheses: Vec<LatticeParseHypothesis>,
    pub unresolved_mass: f32,
}

const CASE_NOM: u8 = 1 << 0;
const CASE_ACC: u8 = 1 << 1;
const CASE_INS: u8 = 1 << 2;
const CASE_LOC: u8 = 1 << 3;

#[derive(Clone, Copy, Debug)]
enum LexTokenKind {
    Evidential(EvidentialMarker),
    Negation,
    PolarParticle,   // ли / ль
    Wh(QuestionKind),
    IgnorancePhrase, // незна́ю / погляди́м / отку́дамнезна́ть
    Know,
    AcceptWord,      // ла́дно / сде́лаю
    RefuseWord,      // отка́зываюсь / непонесу́
    Verb {
        pred: ActionPredicate,
        aspect: VerbalAspect,
        impersonal_pl: bool,
    },
    Person {
        canon: &'static str,
        cases: u8,
    },
    Object {
        canon: &'static str,
        cases: u8,
    },
    Place(&'static str),
    Preposition,
}

#[derive(Clone, Debug)]
struct PronVariant {
    phones: Vec<Phone>,
    stressed_vowel_pos: Option<usize>,
}

#[derive(Clone, Debug)]
struct LexEntry {
    orth: &'static str,
    kind: LexTokenKind,
    variants: Vec<PronVariant>,
}

/// Pronunciation-aware Russian lexicon for lattice intersection.
#[derive(Clone)]
pub struct RussianLexicon {
    entries: Vec<LexEntry>,
}

impl Default for RussianLexicon {
    fn default() -> Self {
        Self::town_default()
    }
}

impl RussianLexicon {
    /// Realize the slots using the same case and aspect entries that recognize speech.
    pub(crate) fn claim_words(&self, prop: &ClaimProposition) -> Option<String> {
        self.clause_words(prop, false, false)
    }

    pub(crate) fn question_words(
        &self,
        kind: QuestionKind,
        prop: &ClaimProposition,
    ) -> Option<String> {
        match kind {
            QuestionKind::Who => self.clause_words(prop, true, false),
            QuestionKind::HowKnow => Some(["отку́да", "зна́ешь"].join(" ")),
            QuestionKind::Where => {
                Some(["где", self.entity_word(prop.object.as_ref()?, CASE_NOM)?].join(" "))
            }
            QuestionKind::PolarYesNo => self.claim_words(prop),
            _ => None,
        }
    }

    fn clause_words(&self, prop: &ClaimProposition, who: bool, elide_subject: bool) -> Option<String> {
        let entity = |e: &LexicalEntity, case| self.entity_word(e, case);
        let mut words = Vec::new();
        if who {
            words.push("кто");
        } else if !elide_subject {
            if let Some(actor) = &prop.subject { words.push(entity(actor, CASE_NOM)?); }
        }
        let stative = prop.predicate == ActionPredicate::SealIntact;
        let impersonal = prop.subject.is_none() && !who;
        if impersonal {
            if let Some(obj) = &prop.object {
                words.push(entity(obj, if stative { CASE_NOM } else { CASE_ACC })?);
            }
        }
        if !prop.polarity {
            words.push("не");
        }
        let feminine = matches!(
            prop.subject,
            Some(LexicalEntity::PersonName("Марфа" | "Дуня" | "Софья"))
        );
        let verb = self.entries.iter().find(|e| {
            matches!(e.kind, LexTokenKind::Verb { pred, aspect, impersonal_pl }
                if pred == prop.predicate && aspect == prop.aspect && impersonal_pl == impersonal)
                && (stative
                    || impersonal
                    || (!who && feminine) == e.orth.trim_end_matches('́').ends_with('а'))
        })?;
        words.push(verb.orth);
        if !impersonal {
            if let Some(obj) = &prop.object {
                words.push(entity(obj, CASE_ACC)?);
            }
        }
        if let Some(tool) = &prop.instrument {
            words.push(entity(tool, CASE_INS)?);
        }
        if let Some(place) = &prop.place {
            words.push(if *place == LexicalEntity::PlaceKind("переправа") {
                "на"
            } else {
                "в"
            });
            words.push(entity(place, CASE_LOC)?);
        }
        Some(words.join(" "))
    }

    fn entity_word(&self, entity: &LexicalEntity, case: u8) -> Option<&'static str> {
        self.entries.iter().find_map(|e| {
            let ok = match (e.kind, entity) {
                (LexTokenKind::Person { canon, cases }, LexicalEntity::PersonName(n))
                | (LexTokenKind::Object { canon, cases }, LexicalEntity::ObjectKind(n)) => {
                    canon == *n && cases & case != 0
                }
                (LexTokenKind::Place(name), LexicalEntity::PlaceKind(n)) => name == *n,
                _ => false,
            };
            ok.then_some(e.orth)
        })
    }

    pub(crate) fn delivery_request(
        &self,
        recipient: &'static str,
        item: &'static str,
        destination: &str,
    ) -> Option<String> {
        let name = self.name_word(recipient)?;
        let object = self.entity_word(&LexicalEntity::ObjectKind(item), CASE_ACC)?;
        let place = match destination {
            "переправа" => "перепра́ву",
            "часовня" => "часо́вню",
            "контора" => "конто́ру",
            "лавка" => "ла́вку",
            _ => return None,
        };
        let prep = if destination == "переправа" {
            "на"
        } else {
            "в"
        };
        Some(format!("{name}, отнеси́ {object} {prep} {place}"))
    }

    pub(crate) fn name_word(&self, name: &'static str) -> Option<&'static str> {
        self.entity_word(&LexicalEntity::PersonName(name), CASE_NOM)
    }

    pub fn town_default() -> Self {
        let mut lex = Self { entries: Vec::new() };

        // Evidential xenomarkers (Arutyunova 2000; Plungian 2008; Dobrovol'skij et al. 2026)
        lex.add("мол", LexTokenKind::Evidential(EvidentialMarker::Mol));
        lex.add("де́скать", LexTokenKind::Evidential(EvidentialMarker::Mol));
        lex.add("де", LexTokenKind::Evidential(EvidentialMarker::Mol));
        lex.add("говоря́т", LexTokenKind::Evidential(EvidentialMarker::Govoryat));
        lex.add("я́кобы", LexTokenKind::Evidential(EvidentialMarker::Yakoby));
        lex.add("бу́дто", LexTokenKind::Evidential(EvidentialMarker::Yakoby));
        lex.add("ока́зывается", LexTokenKind::Evidential(EvidentialMarker::Okazyvaetsya));

        // Negation, polar particle, evasion, commitment responses, & interrogatives
        lex.add("не", LexTokenKind::Negation);
        lex.add("ли", LexTokenKind::PolarParticle);
        lex.add("незна́ю", LexTokenKind::IgnorancePhrase);
        lex.add("зна́ю", LexTokenKind::Know);
        lex.add("зна́ешь", LexTokenKind::Know);
        lex.add("погляди́м", LexTokenKind::IgnorancePhrase);
        lex.add("ла́дно", LexTokenKind::AcceptWord);
        lex.add("сде́лаю", LexTokenKind::AcceptWord);
        lex.add("отка́зываюсь", LexTokenKind::RefuseWord);
        lex.add("непонесу́", LexTokenKind::RefuseWord);
        lex.add("повтори́те", LexTokenKind::Wh(QuestionKind::Repeat));
        lex.add("кто", LexTokenKind::Wh(QuestionKind::Who));
        lex.add("где", LexTokenKind::Wh(QuestionKind::Where));
        lex.add("когда́", LexTokenKind::Wh(QuestionKind::When));
        lex.add("чем", LexTokenKind::Wh(QuestionKind::WithWhat));
        lex.add("отку́да", LexTokenKind::Wh(QuestionKind::HowKnow));

        for prep in ["в", "на", "у", "из", "от", "с", "к", "до"] {
            lex.add(prep, LexTokenKind::Preposition);
        }

        // Aspectual verb pairs + impersonal 3pl forms (`откры́ли`, `слома́ли`) + stative seal predicates
        let verbs = [
            ("откры́л", ActionPredicate::Open, VerbalAspect::Perfective, false),
            ("откры́ла", ActionPredicate::Open, VerbalAspect::Perfective, false),
            ("откры́ли", ActionPredicate::Open, VerbalAspect::Perfective, true),
            ("открыва́л", ActionPredicate::Open, VerbalAspect::Imperfective, false),
            ("открыва́ла", ActionPredicate::Open, VerbalAspect::Imperfective, false),
            ("открыва́ли", ActionPredicate::Open, VerbalAspect::Imperfective, true),
            ("дёргал", ActionPredicate::Open, VerbalAspect::Imperfective, false),
            ("взял", ActionPredicate::Take, VerbalAspect::Perfective, false),
            ("взяла́", ActionPredicate::Take, VerbalAspect::Perfective, false),
            ("взя́ли", ActionPredicate::Take, VerbalAspect::Perfective, true),
            ("брал", ActionPredicate::Take, VerbalAspect::Imperfective, false),
            ("брала́", ActionPredicate::Take, VerbalAspect::Imperfective, false),
            ("снял", ActionPredicate::BreakSeal, VerbalAspect::Perfective, false),
            ("сняла́", ActionPredicate::BreakSeal, VerbalAspect::Perfective, false),
            ("слома́л", ActionPredicate::BreakSeal, VerbalAspect::Perfective, false),
            ("слома́ла", ActionPredicate::BreakSeal, VerbalAspect::Perfective, false),
            ("слома́ли", ActionPredicate::BreakSeal, VerbalAspect::Perfective, true),
            ("лома́л", ActionPredicate::BreakSeal, VerbalAspect::Imperfective, false),
            ("лома́ла", ActionPredicate::BreakSeal, VerbalAspect::Imperfective, false),
            ("запеча́тана", ActionPredicate::SealIntact, VerbalAspect::Perfective, true),
            ("цела́", ActionPredicate::SealIntact, VerbalAspect::Imperfective, true),
            ("отнёс", ActionPredicate::Carry, VerbalAspect::Perfective, false),
            ("относи́л", ActionPredicate::Carry, VerbalAspect::Imperfective, false),
            ("понесу́", ActionPredicate::Carry, VerbalAspect::Perfective, false),
            ("ушёл", ActionPredicate::Leave, VerbalAspect::Perfective, false),
            ("ушла́", ActionPredicate::Leave, VerbalAspect::Perfective, false),
            ("уходи́л", ActionPredicate::Leave, VerbalAspect::Imperfective, false),
            ("уходи́ла", ActionPredicate::Leave, VerbalAspect::Imperfective, false),
            // Stress-minimal homograph pair #1: вы́ходил (СВ, nursed) vs выходи́л (НСВ, walked out)!
            ("вы́ходил", ActionPredicate::Nurse, VerbalAspect::Perfective, false),
            ("выходи́л", ActionPredicate::Leave, VerbalAspect::Imperfective, false),
            // Stress-minimal homograph pair #2: насы́пал (СВ) vs насыпа́л (НСВ)!
            ("насы́пал", ActionPredicate::Pour, VerbalAspect::Perfective, false),
            ("насыпа́л", ActionPredicate::Pour, VerbalAspect::Imperfective, false),
            // Stress-minimal homograph pair #3: отре́зал (СВ) vs отреза́л (НСВ)!
            ("отре́зал", ActionPredicate::Cut, VerbalAspect::Perfective, false),
            ("отреза́л", ActionPredicate::Cut, VerbalAspect::Imperfective, false),
            ("верну́л", ActionPredicate::Return, VerbalAspect::Perfective, false),
            ("возвраща́л", ActionPredicate::Return, VerbalAspect::Imperfective, false),
            ("уви́дел", ActionPredicate::See, VerbalAspect::Perfective, false),
            ("ви́дели", ActionPredicate::See, VerbalAspect::Imperfective, true),
            ("ви́дел", ActionPredicate::See, VerbalAspect::Imperfective, false),
            ("пообеща́л", ActionPredicate::PledgeAct, VerbalAspect::Perfective, false),
            ("обеща́л", ActionPredicate::PledgeAct, VerbalAspect::Imperfective, false),
            ("отнеси́", ActionPredicate::PledgeAct, VerbalAspect::Perfective, false),
            ("отнесу́", ActionPredicate::PledgeAct, VerbalAspect::Perfective, false),
        ];
        for (w, pred, aspect, impersonal_pl) in verbs {
            lex.add(
                w,
                LexTokenKind::Verb {
                    pred,
                    aspect,
                    impersonal_pl,
                },
            );
        }

        // 12 Residents of Почтовая станция «Берёзовка» (Nominative + Accusative forms for OVS!)
        let residents = [
            ("Пётр", "Пётр", CASE_NOM),
            ("Петра́", "Пётр", CASE_ACC),
            ("Фёдор", "Фёдор", CASE_NOM),
            ("Фёдора", "Фёдор", CASE_ACC),
            ("Ма́рфа", "Марфа", CASE_NOM),
            ("Ма́рфу", "Марфа", CASE_ACC),
            ("Ники́та", "Никита", CASE_NOM),
            ("Ники́ту", "Никита", CASE_ACC),
            ("Самсо́н", "Самсон", CASE_NOM),
            ("Самсо́на", "Самсон", CASE_ACC),
            ("Кузьма́", "Кузьма", CASE_NOM),
            ("Кузьму́", "Кузьма", CASE_ACC),
            ("Архи́п", "Архип", CASE_NOM),
            ("Архи́па", "Архип", CASE_ACC),
            ("Со́фья", "Софья", CASE_NOM),
            ("Со́фью", "Софья", CASE_ACC),
            ("Ереме́й", "Еремей", CASE_NOM),
            ("Ереме́я", "Еремей", CASE_ACC),
            ("Ду́ня", "Дуня", CASE_NOM),
            ("Ду́ню", "Дуня", CASE_ACC),
            ("Ти́хон", "Тихон", CASE_NOM),
            ("Ти́хона", "Тихон", CASE_ACC),
            ("Лука́", "Лука", CASE_NOM),
            ("Луку́", "Лука", CASE_ACC),
        ];
        for (surface, canon, cases) in residents {
            lex.add(surface, LexTokenKind::Person { canon, cases });
        }

        // Objects with Nominative/Accusative and Instrumental (`ключо́м`, `лу́пой`, `во́ском`) cases!
        let objects = [
            ("сунду́к", "сундук", CASE_NOM | CASE_ACC),
            ("замо́к", "замок_засов", CASE_NOM | CASE_ACC),
            ("за́мок", "замок_усадьба", CASE_NOM | CASE_ACC),
            ("печа́ть", "печать", CASE_NOM | CASE_ACC),
            ("суму́", "сума", CASE_ACC),
            ("сума́", "сума", CASE_NOM),
            ("мешо́к", "сума", CASE_NOM | CASE_ACC),
            ("письмо́", "письмо", CASE_NOM | CASE_ACC),
            ("ключ", "ключ", CASE_NOM | CASE_ACC),
            ("ключо́м", "ключ", CASE_INS),
            ("клич", "клич", CASE_NOM | CASE_ACC),
            ("серебро́", "серебро", CASE_NOM | CASE_ACC),
            ("фона́рь", "фонарь", CASE_NOM | CASE_ACC),
            ("лу́пу", "лупа", CASE_ACC),
            ("лу́па", "лупа", CASE_NOM),
            ("лу́пой", "лупа", CASE_INS),
            ("во́ском", "воск", CASE_INS),
            ("зерно́", "зерно", CASE_NOM | CASE_ACC),
            ("порошо́к", "порошок", CASE_NOM | CASE_ACC),
        ];
        for (surface, canon, cases) in objects {
            lex.add(surface, LexTokenKind::Object { canon, cases });
        }

        let places = [
            ("конто́ре", "контора"),
            ("вконто́ре", "контора"),
            ("го́рнице", "горница"),
            ("вго́рнице", "горница"),
            ("ла́вке", "лавка"),
            ("вла́вке", "лавка"),
            ("дворе́", "двор"),
            ("ку́знице", "кузница"),
            ("вку́знице", "кузница"),
            ("апте́ке", "аптека"),
            ("вапте́ке", "аптека"),
            ("по́чту", "контора"),
            ("напо́чту", "контора"),
            ("перепра́ве", "переправа"),
            ("перепра́ву", "переправа"),
            ("конто́ру", "контора"),
            ("ла́вку", "лавка"),
            ("часо́вне", "часовня"),
            ("часо́вню", "часовня"),
            ("до́ма", "дома_жилище"),
            ("дома́", "дома_здания"),
        ];
        for (surface, canon) in places {
            let _ = CASE_LOC;
            lex.add(surface, LexTokenKind::Place(canon));
        }

        lex
    }

    /// Inflect a semantic intent with the same town vocabulary used by the ear.
    /// An unavailable inflection fails closed instead of dropping a referent.
    pub fn wording(&self, act: &SpeechActIntent) -> Option<String> {
        match act {
            SpeechActIntent::Assert {
                proposition,
                source,
                stance,
            } => {
                let mut words = Vec::new();
                match source {
                    EvidentialSource::NamedReport(name) => {
                        words.push(self.name_word(name)?);
                        words.push("мол");
                    }
                    EvidentialSource::AnonymousReport => words.push("говоря́т"),
                    EvidentialSource::Direct => {}
                }
                match stance {
                    EpistemicStance::Mirative => words.push("ока́зывается"),
                    EpistemicStance::Dubitative => words.push("я́кобы"),
                    EpistemicStance::Vouch => {}
                }
                let shared = matches!(source, EvidentialSource::NamedReport(n)
                    if proposition.subject == Some(LexicalEntity::PersonName(n)));
                let body = self.clause_words(proposition, false, shared)?;
                words.push(&body);
                Some(words.join(" "))
            }
            SpeechActIntent::Ask {
                kind: QuestionKind::HowKnow,
                focus: None,
            } => Some("отку́да зна́ешь".into()),
            SpeechActIntent::Ask { kind, focus } => match focus {
                Some(p) => self.question_words(*kind, p),
                None => self
                    .entries
                    .iter()
                    .find(|e| matches!(e.kind, LexTokenKind::Wh(k) if k == *kind))
                    .map(|e| e.orth.to_owned()),
            },
            SpeechActIntent::Pledge {
                promisor,
                object: Some(LexicalEntity::ObjectKind(item)),
                place: Some(LexicalEntity::PlaceKind(dest)),
            } => self.delivery_request(promisor, item, dest),
            SpeechActIntent::Accept => Some("ла́дно".into()),
            SpeechActIntent::Refuse => Some("отка́зываюсь".into()),
            SpeechActIntent::Evade => Some("не зна́ю".into()),
            SpeechActIntent::Pledge { .. } | SpeechActIntent::Recite { .. } => None,
        }
    }

    fn add(&mut self, stress_marked: &'static str, kind: LexTokenKind) {
        let mut variants: Vec<PronVariant> = Vec::new();
        let profiles = [
            DialectProfile::MoscowStandard,
            DialectProfile::NorthernOkanje,
            DialectProfile::SouthernGfricative,
            DialectProfile::Learner {
                hard_soft_merge: 1.0,
                unreduced_o: 1.0,
                yi_merge: 1.0,
            },
        ];
        for prof in profiles {
            let tps = transcribe_russian(stress_marked, prof);
            if tps.is_empty() {
                continue;
            }
            let phones: Vec<Phone> = tps.iter().map(|t| t.primary).collect();
            let stressed_vowel_pos = tps.iter().position(|t| t.stressed);
            if !variants
                .iter()
                .any(|v| v.phones == phones && v.stressed_vowel_pos == stressed_vowel_pos)
            {
                variants.push(PronVariant {
                    phones,
                    stressed_vowel_pos,
                });
            }
            // Generate true unstressed & sandhi-assimilated proclitic allomorphs (`не откры́л`, `в ла́вке`, `на перепра́ве`)!
            if PROCLITICS.contains(&stress_marked) {
                for host in ["та́", "да́", "тату́"] {
                    let phrase = format!("{stress_marked} {host}");
                    let ptps = transcribe_russian(&phrase, prof);
                    let clitic_phones: Vec<Phone> = ptps
                        .into_iter()
                        .filter(|t| t.word_index == 0)
                        .map(|t| t.primary)
                        .collect();
                    if !clitic_phones.is_empty()
                        && !variants
                            .iter()
                            .any(|v| v.phones == clitic_phones && v.stressed_vowel_pos.is_none())
                    {
                        variants.push(PronVariant {
                            phones: clitic_phones,
                            stressed_vowel_pos: None,
                        });
                    }
                }
            }
        }
        if let Some(base) = variants.first().cloned() {
            if let Some(&last_p) = base.phones.last() {
                let voiced_last = last_p.voiced_obstruent();
                if voiced_last != last_p {
                    let mut v_sandhi = base.phones.clone();
                    *v_sandhi.last_mut().unwrap() = voiced_last;
                    if !variants.iter().any(|v| v.phones == v_sandhi) {
                        variants.push(PronVariant {
                            phones: v_sandhi,
                            stressed_vowel_pos: base.stressed_vowel_pos,
                        });
                    }
                }
            }
        }
        self.entries.push(LexEntry {
            orth: stress_marked,
            kind,
            variants,
        });
    }

    /// Recognizes a lattice into a normalized `ParseDistribution` whose `hypotheses` marginalize
    /// disjoint phonetic derivations of the exact same `ParsedSpeechAct` via log-sum-exp, while
    /// retaining `unresolved_mass` (`1.0 - sum(posterior)`) for `Phone::Noise`, pruned paths, and
    /// low-SNR uncertainty.
    pub fn parse_distribution(
        &self,
        lattice: &PhonemeLattice,
        max_hyps: usize,
    ) -> ParseDistribution {
        if lattice.aligned_paths {
            return self.acoustic_distribution(lattice, max_hyps);
        }
        let n = lattice.nodes.len();
        if n < 2 {
            return ParseDistribution {
                hypotheses: Vec::new(),
                unresolved_mass: 1.0,
            };
        }
        let intel = lattice.intelligible_mass();
        if intel < 0.04 {
            return ParseDistribution {
                hypotheses: Vec::new(),
                unresolved_mass: 1.0,
            };
        }

        let metre = lattice.scan_metre();
        let mut syl_by_span: BTreeMap<(u16, u16), f32> = BTreeMap::new();
        for s in &metre.syllables {
            syl_by_span.insert((s.start_frame, s.end_frame), s.prominence);
        }

        let mut by_src: Vec<Vec<&LatticeArc>> = vec![Vec::new(); n];
        for a in &lattice.arcs {
            by_src[a.src.0 as usize].push(a);
        }

        let mut valid_word_starts = vec![false; n];
        valid_word_starts[0] = true;
        for a in &lattice.arcs {
            if a.phone.is_boundary() {
                valid_word_starts[a.dst.0 as usize] = true;
            }
        }

        #[derive(Clone, Debug)]
        struct WordSpanMatch {
            end_node: usize,
            entry_idx: usize,
            score: f32,
        }
        let mut word_matches: Vec<Vec<WordSpanMatch>> = vec![Vec::new(); n];

        for u0 in 0..n {
            if !valid_word_starts[u0] {
                continue;
            }
            for (e_idx, entry) in self.entries.iter().enumerate() {
                let mut best_for_end: BTreeMap<usize, f32> = BTreeMap::new();
                for var in &entry.variants {
                    let m = var.phones.len();
                    let mut frontier: BTreeMap<usize, f32> = BTreeMap::new();
                    frontier.insert(u0, 0.0);
                    for (step, &want_p) in var.phones.iter().enumerate() {
                        let mut next_f: BTreeMap<usize, f32> = BTreeMap::new();
                        for (&u, &sc) in &frontier {
                            for &arc in &by_src[u] {
                                if arc.phone == Phone::WordBreak && step > 0 {
                                    for &arc2 in &by_src[arc.dst.0 as usize] {
                                        if arc2.phone == want_p {
                                            let bonus = prosodic_stress_bonus(
                                                lattice,
                                                &syl_by_span,
                                                arc2,
                                                var.stressed_vowel_pos == Some(step),
                                                m > 2,
                                            );
                                            let cand = sc + arc.log_prob + arc2.log_prob + bonus;
                                            next_f
                                                .entry(arc2.dst.0 as usize)
                                                .and_modify(|v| *v = log_sum_exp(*v, cand))
                                                .or_insert(cand);
                                        }
                                    }
                                }
                                if arc.phone == want_p {
                                    let bonus = prosodic_stress_bonus(
                                        lattice,
                                        &syl_by_span,
                                        arc,
                                        var.stressed_vowel_pos == Some(step),
                                        m > 2,
                                    );
                                    let cand = sc + arc.log_prob + bonus;
                                    next_f
                                        .entry(arc.dst.0 as usize)
                                        .and_modify(|v| *v = log_sum_exp(*v, cand))
                                        .or_insert(cand);
                                }
                            }
                        }
                        frontier = next_f;
                        if frontier.is_empty() {
                            break;
                        }
                    }
                    for (end_u, sc) in frontier {
                        best_for_end
                            .entry(end_u)
                            .and_modify(|v| *v = v.max(sc))
                            .or_insert(sc);
                        for &b_arc in &by_src[end_u] {
                            if b_arc.phone.is_boundary() {
                                let cand = sc + b_arc.log_prob;
                                best_for_end
                                    .entry(b_arc.dst.0 as usize)
                                    .and_modify(|v| *v = v.max(cand))
                                    .or_insert(cand);
                            }
                        }
                        if matches!(entry.kind, LexTokenKind::Negation | LexTokenKind::Preposition) {
                            valid_word_starts[end_u] = true;
                        }
                        // Enclitics (`ли`, `де`) may attach without preceding WordBreak!
                        for &e_arc in &by_src[end_u] {
                            if !e_arc.phone.is_boundary() {
                                valid_word_starts[end_u] = true;
                                break;
                            }
                        }
                    }
                }
                for (end_node, score) in best_for_end {
                    word_matches[u0].push(WordSpanMatch {
                        end_node,
                        entry_idx: e_idx,
                        score,
                    });
                }
            }
        }

        let beam_k = 30;
        let mut chart: Vec<Vec<(f32, Vec<usize>)>> = vec![Vec::new(); n];
        chart[0].push((0.0, Vec::new()));

        for u in 0..n {
            if chart[u].is_empty() {
                continue;
            }
            let prefixes = chart[u].clone();
            for &b_arc in &by_src[u] {
                if b_arc.phone.is_boundary() {
                    let v = b_arc.dst.0 as usize;
                    for (sc, seq) in &prefixes {
                        chart[v].push((*sc + b_arc.log_prob, seq.clone()));
                    }
                    prune_beam(&mut chart[v], beam_k);
                }
            }
            for wm in &word_matches[u] {
                for (sc, seq) in &prefixes {
                    let mut next_seq = seq.clone();
                    next_seq.push(wm.entry_idx);
                    chart[wm.end_node].push((*sc + wm.score, next_seq));
                }
                prune_beam(&mut chart[wm.end_node], beam_k);
            }
        }

        let finals = &chart[n - 1];
        if finals.is_empty() {
            return ParseDistribution {
                hypotheses: Vec::new(),
                unresolved_mass: 1.0,
            };
        }

        // Marginalize distinct surface sequences that denote the EXACT same semantic `ParsedSpeechAct`!
        let mut grouped: BTreeMap<ParsedSpeechAct, (f32, f32, Vec<&'static str>)> = BTreeMap::new();
        for (sc, seq) in finals {
            if let Some(act) = interpret_tokens(&self.entries, seq, metre.intonation) {
                let words: Vec<&'static str> = seq.iter().map(|&idx| self.entries[idx].orth).collect();
                grouped
                    .entry(act)
                    .and_modify(|(lse_sc, best_sc, best_words)| {
                        if *sc > *best_sc {
                            *best_sc = *sc;
                            *best_words = words.clone();
                        }
                        *lse_sc = log_sum_exp(*lse_sc, *sc);
                    })
                    .or_insert((*sc, *sc, words));
            }
        }

        if grouped.is_empty() {
            return ParseDistribution {
                hypotheses: Vec::new(),
                unresolved_mass: 1.0,
            };
        }

        let mut raw_hyps: Vec<LatticeParseHypothesis> = grouped
            .into_iter()
            .map(|(act, (log_score, _, surface_words))| LatticeParseHypothesis {
                surface_words,
                act,
                log_score,
                posterior: 0.0,
            })
            .collect();

        raw_hyps.sort_by(|a, b| b.log_score.total_cmp(&a.log_score));

        let mut z_lex = f32::NEG_INFINITY;
        for h in &raw_hyps {
            z_lex = log_sum_exp(z_lex, h.log_score);
        }
        // Account for acoustic mismatch & noise: if even `z_lex` is very negative (`< -3.5` per word),
        // decay resolved budget rather than forcing surviving lexical matches to sum to `1.0`!
        let fit_factor = (z_lex / 6.0).exp().clamp(0.10, 1.0);
        let resolved_budget = (intel * (0.45 + 0.55 * fit_factor)).clamp(0.0, 0.99);
        for h in &mut raw_hyps {
            h.posterior = (resolved_budget * (h.log_score - z_lex).exp()).clamp(0.0, 1.0);
        }
        raw_hyps.truncate(max_hyps);
        let sum_post: f32 = raw_hyps.iter().map(|h| h.posterior).sum();
        let unresolved_mass = (1.0 - sum_post).clamp(0.0, 1.0);

        ParseDistribution {
            hypotheses: raw_hyps,
            unresolved_mass,
        }
    }

    /// Convenience wrapper returning ranked `LatticeParseHypothesis` entries.
    pub fn parse_lattice(
        &self,
        lattice: &PhonemeLattice,
        max_hyps: usize,
    ) -> Vec<LatticeParseHypothesis> {
        self.parse_distribution(lattice, max_hyps).hypotheses
    }
}

fn prosodic_stress_bonus(
    lattice: &PhonemeLattice,
    syl_by_span: &BTreeMap<(u16, u16), f32>,
    arc: &LatticeArc,
    expect_stressed: bool,
    polysyllabic: bool,
) -> f32 {
    if !polysyllabic || !arc.phone.is_vowel() {
        return 0.0;
    }
    let f0 = lattice.nodes[arc.src.0 as usize].frame_20ms;
    let f1 = lattice.nodes[arc.dst.0 as usize].frame_20ms;
    let prom = syl_by_span.get(&(f0, f1)).copied().unwrap_or(0.5);
    if expect_stressed {
        (prom - 0.5) * 0.9
    } else {
        (0.5 - prom) * 0.6
    }
}

fn prune_beam(beam: &mut Vec<(f32, Vec<usize>)>, k: usize) {
    beam.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut seen: Vec<Vec<usize>> = Vec::new();
    beam.retain(|(_, seq)| {
        if seen.contains(seq) {
            false
        } else {
            seen.push(seq.clone());
            true
        }
    });
    if beam.len() > k {
        beam.truncate(k);
    }
}

fn interpret_tokens(
    entries: &[LexEntry],
    seq: &[usize],
    intonation: IntonationContour,
) -> Option<ParsedSpeechAct> {
    let mut saw_mol = false;
    let mut saw_govoryat = false;
    let mut saw_yakoby = false;
    let mut saw_okazyvaetsya = false;
    let mut negated = false;
    let mut saw_li = false;
    let mut wh: Option<QuestionKind> = None;
    let mut nom_persons: Vec<&'static str> = Vec::new();
    let mut acc_persons: Vec<&'static str> = Vec::new();
    let mut verb: Option<(ActionPredicate, VerbalAspect, bool)> = None;
    let mut nom_acc_obj: Option<LexicalEntity> = None;
    let mut ins_obj: Option<LexicalEntity> = None;
    let mut place: Option<LexicalEntity> = None;
    let mut saw_ignorance = false;
    let mut saw_accept = false;
    let mut saw_refuse = false;

    let mut tokens = seq.iter().copied().peekable();
    while let Some(idx) = tokens.next() {
        match entries[idx].kind {
            LexTokenKind::Evidential(EvidentialMarker::Mol) => saw_mol = true,
            LexTokenKind::Evidential(EvidentialMarker::Govoryat) => saw_govoryat = true,
            LexTokenKind::Evidential(EvidentialMarker::Yakoby) => saw_yakoby = true,
            LexTokenKind::Evidential(EvidentialMarker::Okazyvaetsya) => saw_okazyvaetsya = true,
            LexTokenKind::Evidential(EvidentialMarker::Direct) => {}
            LexTokenKind::Negation if tokens.peek().is_some_and(|&i| matches!(entries[i].kind, LexTokenKind::Know)) => {
                tokens.next();
                saw_ignorance = true;
            }
            LexTokenKind::Negation => negated = true,
            LexTokenKind::PolarParticle => saw_li = true,
            LexTokenKind::Wh(q) => wh = Some(q),
            LexTokenKind::Know => {}
            LexTokenKind::IgnorancePhrase => saw_ignorance = true,
            LexTokenKind::AcceptWord => saw_accept = true,
            LexTokenKind::RefuseWord => saw_refuse = true,
            LexTokenKind::Verb {
                pred,
                aspect,
                impersonal_pl,
            } => {
                if verb.is_none() {
                    verb = Some((pred, aspect, impersonal_pl));
                }
            }
            LexTokenKind::Person { canon, cases } => {
                if (cases & CASE_NOM) != 0 {
                    nom_persons.push(canon);
                } else if (cases & CASE_ACC) != 0 {
                    acc_persons.push(canon);
                }
            }
            LexTokenKind::Object { canon, cases } => {
                if (cases & CASE_INS) != 0 && (cases & (CASE_NOM | CASE_ACC)) == 0 {
                    ins_obj = Some(LexicalEntity::ObjectKind(canon));
                } else {
                    nom_acc_obj = Some(LexicalEntity::ObjectKind(canon));
                }
            }
            LexTokenKind::Place(pl) => place = Some(LexicalEntity::PlaceKind(pl)),
            LexTokenKind::Preposition => {}
        }
    }

    if saw_refuse && verb.is_none() {
        return Some(ParsedSpeechAct::Refuse);
    }
    if saw_accept && verb.is_none() {
        return Some(ParsedSpeechAct::Accept);
    }
    if saw_ignorance && verb.is_none() && wh.is_none() {
        return Some(ParsedSpeechAct::Evade);
    }

    // Negated future commitment (`не понесу́` / `не отнесу́`) is a bilateral `Refuse`!
    if let Some((pred, _, _)) = verb {
        if negated && matches!(pred, ActionPredicate::PledgeAct) && nom_persons.is_empty() {
            return Some(ParsedSpeechAct::Refuse);
        }
    }

    // Resolve attributed source vs grammatical subject:
    // In «Марфа мол Фёдор открыл сундук» (or OVS «Марфа мол сундук открыл Фёдор»),
    // the first Nominative person before `мол` is the attributed speaker and the second is the subject!
    let (attributed_source, subject_name) = if saw_mol && nom_persons.len() >= 2 {
        (Some(nom_persons[0]), Some(nom_persons[1]))
    } else if let Some((_, _, true)) = verb {
        // 3pl impersonal (`сунду́к откры́ли` / `печа́ть слома́ли`) or stative (`сума́ запеча́тана`):
        // if `мол` is present with 1 person, that person is the attributed speaker (`Марфа мол печать сломали`)!
        if saw_mol && nom_persons.len() == 1 {
            (Some(nom_persons[0]), None)
        } else {
            (None, None)
        }
    } else if saw_mol && nom_persons.len() == 1 {
        (Some(nom_persons[0]), Some(nom_persons[0]))
    } else {
        (None, nom_persons.first().copied())
    };

    let object = nom_acc_obj.or_else(|| acc_persons.first().copied().map(LexicalEntity::PersonName));

    let source_kind = if let Some(sp) = attributed_source {
        EvidentialSource::NamedReport(sp)
    } else if saw_govoryat || saw_mol {
        EvidentialSource::AnonymousReport
    } else {
        EvidentialSource::Direct
    };

    let stance = if saw_yakoby {
        EpistemicStance::Dubitative
    } else if saw_okazyvaetsya {
        EpistemicStance::Mirative
    } else {
        EpistemicStance::Vouch
    };

    let evidential = if saw_mol {
        EvidentialMarker::Mol
    } else if saw_govoryat {
        EvidentialMarker::Govoryat
    } else if saw_yakoby {
        EvidentialMarker::Yakoby
    } else if saw_okazyvaetsya {
        EvidentialMarker::Okazyvaetsya
    } else {
        EvidentialMarker::Direct
    };

    let prop = verb.map(|(predicate, aspect, _)| ClaimProposition {
        subject: subject_name.map(LexicalEntity::PersonName),
        predicate,
        aspect,
        object: object.clone(),
        instrument: ins_obj,
        place: place.clone(),
        polarity: !negated,
    });

    if let Some(q_kind) = wh {
        return Some(ParsedSpeechAct::Ask {
            kind: q_kind,
            focus: if q_kind==QuestionKind::Where && prop.is_none() {
                subject_name.map(|name|ClaimProposition{subject:None,predicate:ActionPredicate::See,aspect:VerbalAspect::Imperfective,
                    object:Some(LexicalEntity::PersonName(name)),instrument:None,place:None,polarity:true})
            } else {prop},
        });
    }

    if saw_li || intonation == IntonationContour::Ik3PolarQuestion {
        return Some(ParsedSpeechAct::Ask {
            kind: QuestionKind::PolarYesNo,
            focus: prop,
        });
    }

    let prop = prop?;
    if prop.predicate == ActionPredicate::PledgeAct
        && source_kind == EvidentialSource::Direct
        && stance == EpistemicStance::Vouch
        && prop.polarity
    {
        return Some(ParsedSpeechAct::Pledge {
            promisor: subject_name,
            action: prop.predicate,
            object,
            place,
        });
    }

    Some(ParsedSpeechAct::Assert {
        proposition: prop,
        evidential,
        attributed_source,
        source_kind,
        stance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phoneme::{BandAttenuation, PoeticFoot};

    #[test]
    fn ignorance_tokens_do_not_swallow_an_independent_assertion() {
        let lex = RussianLexicon::town_default();
        for text in [
            "погляди́м, Фёдор откры́л сунду́к",
            "не зна́ю, Фёдор откры́л сунду́к",
            "Фёдор откры́л сунду́к, не зна́ю",
        ] {
            let l = synthesize_russian_lattice(
                text,
                DialectProfile::MoscowStandard,
                IntonationContour::Ik1Declarative,
                26.,
            );
            assert!(
                matches!(&lex.parse_lattice(&l, 1)[0].act, ParsedSpeechAct::Assert { proposition, .. }
                if proposition.predicate == ActionPredicate::Open && proposition.polarity)
            );
        }
    }

    #[test]
    fn mol_binds_the_source_without_repeating_a_shared_subject() {
        let lex = RussianLexicon::town_default();
        for (source, pred, obj, expected) in [
            (
                "Фёдор",
                ActionPredicate::BreakSeal,
                "печать",
                "Фёдор мол лома́л печа́ть",
            ),
            (
                "Марфа",
                ActionPredicate::Open,
                "сундук",
                "Ма́рфа мол Фёдор открыва́л сунду́к",
            ),
        ] {
            let act = SpeechActIntent::Assert {
                proposition: ClaimProposition::episode(
                    Some("Фёдор"),
                    pred,
                    VerbalAspect::Imperfective,
                    Some(obj),
                    true,
                ),
                source: EvidentialSource::NamedReport(source),
                stance: EpistemicStance::Vouch,
            };
            assert_eq!(lex.wording(&act).as_deref(), Some(expected));
            let l = synthesize_russian_lattice(
                expected,
                DialectProfile::MoscowStandard,
                IntonationContour::Ik1Declarative,
                26.,
            );
            assert_eq!(lex.parse_lattice(&l, 1)[0].act, act.meaning().unwrap());
        }
    }

    #[test]
    fn ik1_statement_vs_ik3_question_on_identical_russian_words() {
        let lex = RussianLexicon::town_default();
        let text = "Фёдор откры́л сунду́к";

        let decl_lat = synthesize_russian_lattice(
            text,
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            24.0,
        );
        let q_lat = synthesize_russian_lattice(
            text,
            DialectProfile::MoscowStandard,
            IntonationContour::Ik3PolarQuestion,
            24.0,
        );

        let decl_hyps = lex.parse_lattice(&decl_lat, 4);
        let q_hyps = lex.parse_lattice(&q_lat, 4);
        assert!(!decl_hyps.is_empty() && !q_hyps.is_empty());

        assert!(matches!(
            decl_hyps[0].act,
            ParsedSpeechAct::Assert {
                evidential: EvidentialMarker::Direct,
                source_kind: EvidentialSource::Direct,
                stance: EpistemicStance::Vouch,
                ..
            }
        ));
        assert!(matches!(
            q_hyps[0].act,
            ParsedSpeechAct::Ask {
                kind: QuestionKind::PolarYesNo,
                ..
            }
        ));
    }

    #[test]
    fn ovs_word_order_and_instrumental_case_parse_identically_to_svo() {
        let lex = RussianLexicon::town_default();
        let svo = synthesize_russian_lattice(
            "Фёдор откры́л сунду́к ключо́м",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            25.0,
        );
        let ovs = synthesize_russian_lattice(
            "сунду́к ключо́м откры́л Фёдор",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            25.0,
        );
        let h_svo = lex.parse_lattice(&svo, 2);
        let h_ovs = lex.parse_lattice(&ovs, 2);
        assert_eq!(h_svo[0].act, h_ovs[0].act);
        if let ParsedSpeechAct::Assert { proposition, .. } = &h_ovs[0].act {
            assert_eq!(proposition.subject, Some(LexicalEntity::PersonName("Фёдор")));
            assert_eq!(proposition.object, Some(LexicalEntity::ObjectKind("сундук")));
            assert_eq!(proposition.instrument, Some(LexicalEntity::ObjectKind("ключ")));
        } else {
            panic!("expected Assert");
        }
    }

    #[test]
    fn nested_evidentials_and_heavy_masking_unresolved_mass() {
        let lex = RussianLexicon::town_default();
        let nested = synthesize_russian_lattice(
            "говоря́т я́кобы Пётр снял печа́ть",
            DialectProfile::SouthernGfricative,
            IntonationContour::Ik1Declarative,
            24.0,
        );
        let dist = lex.parse_distribution(&nested, 3);
        assert!(dist.unresolved_mass < 0.25);
        match &dist.hypotheses[0].act {
            ParsedSpeechAct::Assert {
                source_kind,
                stance,
                proposition,
                ..
            } => {
                assert_eq!(*source_kind, EvidentialSource::AnonymousReport);
                assert_eq!(*stance, EpistemicStance::Dubitative);
                assert_eq!(proposition.predicate, ActionPredicate::BreakSeal);
            }
            other => panic!("unexpected {other:?}"),
        }

        // Through a thick masonry wall (`SNR <= -8 dB`), `unresolved_mass` dominates instead of hallucinating certainty!
        let masked = nested.transmit_sampled(BandAttenuation::thick_wall(46.0), 42, None);
        let masked_dist = lex.parse_distribution(&masked, 3);
        assert!(
            masked_dist.unresolved_mass > 0.90,
            "thick wall must leave >= 90% unresolved mass, got {}",
            masked_dist.unresolved_mass
        );
    }

    #[test]
    fn stress_minimal_homographs_preserve_aspect_and_meaning_in_lattice() {
        let lex = RussianLexicon::town_default();

        let perf_nurse = synthesize_russian_lattice(
            "Лука́ вы́ходил",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            25.0,
        );
        let impf_leave = synthesize_russian_lattice(
            "Лука́ выходи́л",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            25.0,
        );

        let h_nurse = lex.parse_lattice(&perf_nurse, 3);
        let h_leave = lex.parse_lattice(&impf_leave, 3);

        match &h_nurse[0].act {
            ParsedSpeechAct::Assert { proposition, .. } => {
                assert_eq!(proposition.predicate, ActionPredicate::Nurse);
                assert_eq!(proposition.aspect, VerbalAspect::Perfective);
            }
            other => panic!("expected Assert, got {other:?}"),
        }
        match &h_leave[0].act {
            ParsedSpeechAct::Assert { proposition, .. } => {
                assert_eq!(proposition.predicate, ActionPredicate::Leave);
                assert_eq!(proposition.aspect, VerbalAspect::Imperfective);
            }
            other => panic!("expected Assert, got {other:?}"),
        }
    }

    #[test]
    fn syllabo_tonic_trochee_iamb_and_northern_okanje_survive_in_lattice() {
        // Pushkin trochaic tetrameter in BOTH Moscow аканье and Northern оканье!
        for prof in [DialectProfile::MoscowStandard, DialectProfile::NorthernOkanje] {
            let trochee_lat = synthesize_russian_lattice(
                "Бу́ря мгло́ю не́бо кро́ет",
                prof,
                IntonationContour::Ik1Declarative,
                26.0,
            );
            let m_trochee = trochee_lat.scan_metre();
            assert_eq!(m_trochee.syllables.len(), 8);
            assert_eq!(m_trochee.best_foot, PoeticFoot::Trochee);
            assert_eq!(m_trochee.clausula_weak_syllables, 1); // feminine ending «кро́-ет»!
        }

        let iamb_lat = synthesize_russian_lattice(
            "Моро́з и со́лнце де́нь чуде́сный",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            26.0,
        );
        let m_iamb = iamb_lat.scan_metre();
        assert_eq!(m_iamb.best_foot, PoeticFoot::Iamb);
        assert_eq!(m_iamb.clausula_weak_syllables, 1); // feminine ending «чу-де́с-ный»!
    }
}

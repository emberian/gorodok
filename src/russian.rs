//! Russian phonological G2P across regional & learner dialects, multi-arc phoneme
//! lattice synthesis with Bryzgunova intonation contours (ИК-1/2/3), and lattice-to-speech-act
//! parsing preserving verbal aspect (НСВ/СВ) and Russian evidential xenomarkers
//! (`мол`, `дескать`, `говорят`, `якобы`, `будто`, `оказывается`).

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
    letters: Vec<(char, bool)>, // (lowercase base letter, carries acute stress mark)
    is_proclitic: bool,
}

const PROCLITICS: &[&str] = &["в", "во", "с", "со", "к", "ко", "у", "о", "об", "из", "от", "по", "за", "на", "не", "ни"];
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
    let mut out = Vec::new();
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
            // Hyphenated clitics like "кто-то", "вот-де" stay in one prosodic word unless "-де"/"-то"
            let tail: String = chars[i + 1..]
                .iter()
                .take_while(|&&x| x == 'ё' || ('а'..='я').contains(&x.to_lowercase().next().unwrap_or(x)))
                .map(|x| x.to_lowercase().next().unwrap_or(*x))
                .collect();
            if tail == "де" {
                let plain: String = cur.iter().map(|x| x.0).collect();
                let is_proclitic = PROCLITICS.contains(&plain.as_str()) && !cur.iter().any(|x| x.1);
                out.push(RawToken { plain, letters: std::mem::take(&mut cur), is_proclitic });
            }
        } else if !cur.is_empty() {
            let plain: String = cur.iter().map(|x| x.0).collect();
            let is_proclitic = PROCLITICS.contains(&plain.as_str()) && !cur.iter().any(|x| x.1);
            out.push(RawToken {
                plain,
                letters: std::mem::take(&mut cur),
                is_proclitic,
            });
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

    // Genitive -ого/-его -> -ово/-ево (except много, строго, дорого, etc.)
    let plain_now: String = w.iter().map(|x| x.0).collect();
    let ogo_keep = ["много", "немного", "строго", "дорого", "убого", "ого"];
    if plain_now.chars().count() > 3
        && (plain_now.ends_with("ого") || plain_now.ends_with("его"))
        && !ogo_keep.contains(&plain_now.as_str())
    {
        let n = w.len();
        w[n - 2].0 = 'в';
    }

    // Reflexive -ться / -тся -> [tsə]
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

    // Standard cluster simplifications: сч/зч -> щ, стн->сн, здн->зн, стл->сл, рдц->рц, дц/тц->ц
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
}

/// Transcribes stress-marked Russian text into canonical segmental slots for a given `DialectProfile`,
/// joining proclitics (`не`, `в`, `с`, `из`, `к`, `от`, ...) into the following prosodic word so
/// regressive voicing assimilation and pretonic vowel reduction operate across clitic boundaries.
pub fn transcribe_russian(text: &str, dialect: DialectProfile) -> Vec<TranscribedPhone> {
    let tokens = tokenize_russian(text);
    if tokens.is_empty() {
        return Vec::new();
    }

    // Group proclitics with their host word into prosodic words (`фонетическое слово`).
    let mut prosodic_groups: Vec<Vec<(usize, &RawToken)>> = Vec::new();
    let mut pending: Vec<(usize, &RawToken)> = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.is_proclitic && idx + 1 < tokens.len() {
            pending.push((idx, tok));
        } else if ENCLITICS_OR_PARTICLES.contains(&tok.plain.as_str()) && !prosodic_groups.is_empty() && pending.is_empty() {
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
        // Flatten letters across the prosodic word while remembering token indices & word-initial offset.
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

        // Find primary stress syllable in the prosodic word: explicit acute / ё, else monosyllabic content word,
        // else penultimate/initial heuristic if unmarked.
        let mut stress_syllable: Option<usize> = vowel_positions
            .iter()
            .position(|&li| gletters[li].marked);
        if stress_syllable.is_none() && !vowel_positions.is_empty() {
            if vowel_positions.len() == 1 {
                stress_syllable = Some(0);
            } else {
                // Fallback for unmarked polysyllable: stress first non-proclitic vowel.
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
                let iot = (is_iotated_vowel_char(gl.ch) && (prev_vowel_or_start || gl.token_initial || after_sign))
                    || (gl.ch == 'и' && after_sign);
                if iot {
                    group_phones.push(TranscribedPhone {
                        primary: Phone::J,
                        underlying_o: false,
                        word_index: gl.word_idx,
                        stressed: false,
                        prosodic_word_end: false,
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
                let after_hard_sib = prev_cons.map_or(false, |p| matches!(p, Phone::Zh | Phone::Sh | Phone::Ts));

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
                    after_hard_sib,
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
                });
                vowel_ord += 1;
                prev_vowel_or_start = true;
                i += 1;
            } else if let Some(base_p) = base_consonant_phone(gl.ch, dialect) {
                // Collapse geminate consonant letters within the same token (`касса`, `будто`).
                let mut j = i;
                while j + 1 < gletters.len()
                    && gletters[j + 1].ch == gl.ch
                    && gletters[j + 1].word_idx == gl.word_idx
                    && gl.ch != 'й'
                {
                    j += 1;
                }
                let next_ch = gletters.get(j + 1).and_then(|nx| {
                    // Palatalization does not cross a prosodic token boundary except assimilated clusters.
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
                });
                prev_vowel_or_start = false;
                i = j + 1;
            } else {
                // 'ь' / 'ъ'
                prev_vowel_or_start = false;
                i += 1;
            }
        }

        // Regressive voicing assimilation + final devoicing across the entire prosodic word!
        // Remember Russian phonological law: /v, vʲ/ undergo final devoicing & assimilation to
        // voiceless obstruents (`в лавке` stays [v], `в комнате` -> [f]), while /v, vʲ/ DO NOT
        // trigger voicing of a preceding voiceless obstruent (`с вами` stays [s vamʲɪ]!).
        let m = group_phones.len();
        for k in (0..m).rev() {
            let p = group_phones[k].primary;
            if p.is_vowel() || !p.is_obstruent() {
                continue;
            }
            if k + 1 == m {
                // Prosodic word-final devoicing (`код` -> [kot], `кровь` -> [krofʲ], `бог` -> [box]).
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

        if let Some(last) = group_phones.last_mut() {
            last.prosodic_word_end = true;
        }
        all_phones.extend(group_phones);
    }

    all_phones
}

fn realize_russian_vowel(
    ch: char,
    slot: VowelSlot,
    after_soft: bool,
    after_hard_sib: bool,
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
            if after_hard_sib {
                Phone::Y // жить [ʐɨtʲ], шить [ʂɨtʲ]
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
                    Phone::A // Southern strong yakanye!
                } else if token_final && slot == VowelSlot::OtherUnstressed {
                    Phone::Schwa // неде́ля [nʲɪˈdʲelʲə]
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
            if after_hard_sib {
                Phone::Y // жена́ [ʐɨˈna], шесто́й [ʂɨˈstoj]
            } else {
                Phone::NearI
            }
        }
        other => other,
    }
}

/// Synthesizes a multi-hypothesis 50 Hz `PhonemeLattice` for a spoken Russian utterance,
/// preserving dialectal vowel reduction, palatalization, learner pronunciation errors,
/// syllable timing, and Bryzgunova intonation contours (**ИК-1 / ИК-2 / ИК-3**).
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
        };
    }

    // Identify the intonational centre (last stressed vowel in phrase by default for Russian ИК-1/3,
    // or first stressed wh-word/focus vowel for ИК-2).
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
                if is_center { 8 } else { 7 } // 140-160 ms
            } else if matches!(p, Phone::TurnA | Phone::OpenO) {
                5 // 100 ms first pretonic
            } else {
                3 // 60 ms reduced vowel
            }
        } else if p == Phone::Shch {
            6 // 120 ms long soft sibilant
        } else {
            4 // 80 ms consonant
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

        // Emit primary realization plus natural acoustic/ZIPA secondary hypotheses (or L2 learner confusions!).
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
                // Natural minor acoustic neighbor uncertainty (as seen in 50 Hz CTC posteriors).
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

        // Insert a prosodic `WordBreak` between distinct prosodic words.
        if seg.prosodic_word_end && idx + 1 < segs.len() {
            let b_src = dst;
            cur_frame += 1;
            nodes.push(LatticeNode { frame_20ms: cur_frame });
            let b_dst = NodeId((nodes.len() - 1) as u16);
            arcs.push(LatticeArc {
                src: b_src,
                dst: b_dst,
                phone: Phone::WordBreak,
                log_prob: 0.0,
                prosody: ArcProsody {
                    duration_ms: 20,
                    energy_db: -50.0,
                    pitch_st: None,
                    pitch_slope_st: 0.0,
                },
            });
        }
    }

    let mut lat = PhonemeLattice {
        nodes,
        arcs,
        total_frames: cur_frame,
        snr_db,
    };
    lat.normalize_locally();
    lat
}

// ============================================================================
// Russian Aspect, Evidential Xenomarkers, and Lattice-to-Speech-Act Parser
// ============================================================================

/// Russian verbal aspect (*вид глагола*): essential to whether a witness claims a completed
/// state transition (`Perfective`, СВ) or an uncompleted/ongoing/general-factual process (`Imperfective`, НСВ).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum VerbalAspect {
    /// Несовершенный вид (НСВ): ongoing process, attempt, repeated habit, or annulled result.
    Imperfective,
    /// Совершенный вид (СВ): bounded event reaching its internal result boundary.
    Perfective,
}

/// Russian evidential / epistemic stance marking (Arutyunova 2000; Plungian 2008;
/// Dobrovol'skij, Zalizniak & Levontina 2026).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EvidentialMarker {
    /// Unmarked indicative: speaker assumes direct epistemic responsibility (eyewitness or deduction).
    Direct,
    /// `мол` / `дескать` / `-де`: attributed quotative or behavioral implicature of a specific speaker.
    Mol,
    /// `говорят`: anonymous / communal hearsay report.
    Govoryat,
    /// `якобы` / `будто`: dubitative reportative — reports hearsay while signaling skepticism/disbelief.
    Yakoby,
    /// `оказывается`: mirative discovery of an unexpected fact from fresh inspection or testimony.
    Okazyvaetsya,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ActionPredicate {
    Open,      // откры́л (СВ) / открыва́л (НСВ)
    Take,      // взял (СВ) / брал (НСВ)
    BreakSeal, // слома́л (СВ) / лома́л (НСВ)
    Leave,     // ушёл (СВ, stayed gone) / уходи́л (НСВ, left & may have returned)
    Nurse,     // вы́ходил (СВ, nursed to health) — stress-minimal pair with выходи́л (НСВ, Leave)!
    Pour,      // насы́пал (СВ, poured full) vs насыпа́л (НСВ, was pouring) — stress-minimal pair!
    Cut,       // отре́зал (СВ, severed) vs отреза́л (НСВ, was cutting) — stress-minimal pair!
    Return,    // верну́л (СВ) / возвраща́л (НСВ)
    See,       // уви́дел (СВ) / ви́дел (НСВ)
    PledgeAct, // пообеща́л (СВ) / обеща́л (НСВ)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum QuestionKind {
    PolarYesNo, // Distinguished on identical declarative word order solely by ИК-3 rising contour!
    Who,        // кто
    Where,      // где
    When,       // когда́
    WithWhat,   // чем
    HowKnow,    // отку́да (demands epistemic backing / witness vs hearsay chain!)
}

/// Surface entity/object/place nominal token recognized in speech (NOT an engine ID;
/// resolved by each listener against their own `PrivateMemory`!).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum LexicalEntity {
    PersonName(&'static str),
    ObjectKind(&'static str),
    PlaceKind(&'static str),
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ClaimProposition {
    pub subject: Option<LexicalEntity>,
    pub predicate: ActionPredicate,
    pub aspect: VerbalAspect,
    pub object: Option<LexicalEntity>,
    pub place: Option<LexicalEntity>,
    pub polarity: bool, // false if negated with `не`
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ParsedSpeechAct {
    Assert {
        proposition: ClaimProposition,
        evidential: EvidentialMarker,
        attributed_source: Option<&'static str>,
    },
    Ask {
        kind: QuestionKind,
        focus: Option<ClaimProposition>,
    },
    Pledge {
        promisor: Option<&'static str>,
        action: ActionPredicate,
        object: Option<LexicalEntity>,
    },
    Evade,
}

#[derive(Clone, PartialEq, Debug)]
pub struct LatticeParseHypothesis {
    pub surface_words: Vec<&'static str>,
    pub act: ParsedSpeechAct,
    /// Combined phonetic + prosodic log-score.
    pub log_score: f32,
    /// Posterior probability normalized across the top-K speech-act parses of this lattice.
    pub posterior: f32,
}

#[derive(Clone, Debug)]
enum LexTokenKind {
    Evidential(EvidentialMarker),
    Negation,
    Wh(QuestionKind),
    IgnorancePhrase, // незна́ю / непомню
    Verb(ActionPredicate, VerbalAspect),
    Person(&'static str),
    Object(&'static str),
    Place(&'static str),
    Preposition, // в, на, у, из, от
}

#[derive(Clone, Debug)]
struct PronVariant {
    phones: Vec<Phone>,
    stressed_vowel_pos: Option<usize>, // index among segmental phones in `phones`
}

#[derive(Clone, Debug)]
struct LexEntry {
    orth: &'static str,
    kind: LexTokenKind,
    variants: Vec<PronVariant>,
}

/// Pronunciation-aware Russian lexicon for lattice intersection (covering all three regional
/// dialects plus stress-minimal aspectual and nominal pairs).
pub struct RussianLexicon {
    entries: Vec<LexEntry>,
}

impl Default for RussianLexicon {
    fn default() -> Self {
        Self::town_default()
    }
}

impl RussianLexicon {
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

        // Negation, evasion, & interrogatives
        lex.add("не", LexTokenKind::Negation);
        lex.add("незна́ю", LexTokenKind::IgnorancePhrase);
        lex.add("кто", LexTokenKind::Wh(QuestionKind::Who));
        lex.add("где", LexTokenKind::Wh(QuestionKind::Where));
        lex.add("когда́", LexTokenKind::Wh(QuestionKind::When));
        lex.add("чем", LexTokenKind::Wh(QuestionKind::WithWhat));
        lex.add("отку́да", LexTokenKind::Wh(QuestionKind::HowKnow));

        // Prepositions (for cliticized locative/ablative phrases when separated or joined)
        for prep in ["в", "на", "у", "из", "от", "с"] {
            lex.add(prep, LexTokenKind::Preposition);
        }

        // Aspectual verb pairs — including homograph stress-minimal pairs!
        let verbs = [
            ("откры́л", ActionPredicate::Open, VerbalAspect::Perfective),
            ("откры́ла", ActionPredicate::Open, VerbalAspect::Perfective),
            ("открыва́л", ActionPredicate::Open, VerbalAspect::Imperfective),
            ("открыва́ла", ActionPredicate::Open, VerbalAspect::Imperfective),
            ("взял", ActionPredicate::Take, VerbalAspect::Perfective),
            ("взяла́", ActionPredicate::Take, VerbalAspect::Perfective),
            ("брал", ActionPredicate::Take, VerbalAspect::Imperfective),
            ("брала́", ActionPredicate::Take, VerbalAspect::Imperfective),
            ("слома́л", ActionPredicate::BreakSeal, VerbalAspect::Perfective),
            ("слома́ла", ActionPredicate::BreakSeal, VerbalAspect::Perfective),
            ("лома́л", ActionPredicate::BreakSeal, VerbalAspect::Imperfective),
            ("лома́ла", ActionPredicate::BreakSeal, VerbalAspect::Imperfective),
            ("ушёл", ActionPredicate::Leave, VerbalAspect::Perfective),
            ("ушла́", ActionPredicate::Leave, VerbalAspect::Perfective),
            ("уходи́л", ActionPredicate::Leave, VerbalAspect::Imperfective),
            ("уходи́ла", ActionPredicate::Leave, VerbalAspect::Imperfective),
            // Stress-minimal homograph pair #1: вы́ходил (СВ, nursed) vs выходи́л (НСВ, walked out)!
            ("вы́ходил", ActionPredicate::Nurse, VerbalAspect::Perfective),
            ("выходи́л", ActionPredicate::Leave, VerbalAspect::Imperfective),
            // Stress-minimal homograph pair #2: насы́пал (СВ) vs насыпа́л (НСВ)!
            ("насы́пал", ActionPredicate::Pour, VerbalAspect::Perfective),
            ("насыпа́л", ActionPredicate::Pour, VerbalAspect::Imperfective),
            // Stress-minimal homograph pair #3: отре́зал (СВ) vs отреза́л (НСВ)!
            ("отре́зал", ActionPredicate::Cut, VerbalAspect::Perfective),
            ("отреза́л", ActionPredicate::Cut, VerbalAspect::Imperfective),
            ("верну́л", ActionPredicate::Return, VerbalAspect::Perfective),
            ("возвраща́л", ActionPredicate::Return, VerbalAspect::Imperfective),
            ("уви́дел", ActionPredicate::See, VerbalAspect::Perfective),
            ("ви́дел", ActionPredicate::See, VerbalAspect::Imperfective),
            ("пообеща́л", ActionPredicate::PledgeAct, VerbalAspect::Perfective),
            ("обеща́л", ActionPredicate::PledgeAct, VerbalAspect::Imperfective),
        ];
        for (w, pred, asp) in verbs {
            lex.add(w, LexTokenKind::Verb(pred, asp));
        }

        // 12 Residents of Почтовая станция «Берёзовка»
        for name in [
            "Пётр", "Фёдор", "Ма́рфа", "Ники́та", "Самсо́н", "Кузьма́",
            "Архи́п", "Со́фья", "Ереме́й", "Ду́ня", "Ти́хон", "Игна́тий", "Лука́",
        ] {
            // Strip acute for canonical person label
            let clean = match name {
                "Ма́рфа" => "Марфа",
                "Ники́та" => "Никита",
                "Самсо́н" => "Самсон",
                "Кузьма́" => "Кузьма",
                "Архи́п" => "Архип",
                "Со́фья" => "Софья",
                "Ереме́й" => "Еремей",
                "Ду́ня" => "Дуня",
                "Ти́хон" => "Тихон",
                "Игна́тий" => "Игнатий",
                "Лука́" => "Лука",
                other => other,
            };
            lex.add(name, LexTokenKind::Person(clean));
        }

        // Objects (including stress-minimal замо́к [padlock] vs за́мок [castle/manor]
        // and muffled paronym ключ [key] vs клич [shout]!)
        let objects = [
            ("сунду́к", "сундук"),
            ("замо́к", "замок_засов"),
            ("за́мок", "замок_усадьба"),
            ("печа́ть", "печать"),
            ("суму́", "сума"),
            ("сума́", "сума"),
            ("ключ", "ключ"),
            ("клич", "клич"),
            ("серебро́", "серебро"),
            ("фона́рь", "фонарь"),
            ("лу́пу", "лупа"),
            ("лу́па", "лупа"),
            ("зерно́", "зерно"),
            ("порошо́к", "порошок"),
        ];
        for (surface, canon) in objects {
            lex.add(surface, LexTokenKind::Object(canon));
        }

        // Places (including stress-minimal до́ма [at home] vs дома́ [houses] and assimilated в ла́вке!)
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
            ("перепра́ве", "переправа"),
            ("часо́вне", "часовня"),
            ("до́ма", "дома_жилище"),
            ("дома́", "дома_здания"),
        ];
        for (surface, canon) in places {
            lex.add(surface, LexTokenKind::Place(canon));
        }

        lex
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
            if !variants.iter().any(|v| v.phones == phones && v.stressed_vowel_pos == stressed_vowel_pos) {
                variants.push(PronVariant {
                    phones,
                    stressed_vowel_pos,
                });
            }
        }
        // Also add final-voiced sandhi variant if word ends in a voiceless obstruent (for regressive voicing before voiced onset!).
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

    /// Intersects `lattice` with `self`, scoring both segmental log-posteriors and prosodic
    /// stress alignment (`prominence + vowel fullness` on each candidate word's stressed syllable),
    /// and combines with the lattice's intonation contour (**ИК-1/2/3**) to produce posterior-ranked
    /// speech-act hypotheses.
    pub fn parse_lattice(&self, lattice: &PhonemeLattice, max_hyps: usize) -> Vec<LatticeParseHypothesis> {
        let n = lattice.nodes.len();
        if n < 2 {
            return Vec::new();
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

        // Step 1: Find all word matches `(start_node, end_node, entry_idx, match_log_score)`.
        // `start_node` is either 0 or immediately follows a `WordBreak`/`PhraseBreak` (or clitic join).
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
                    // Match `var.phones` starting at `u0` (allowing no internal WordBreak except inside joined proclitic entries).
                    let m = var.phones.len();
                    // frontier: map node -> best log_score after matching `step` phones
                    let mut frontier: BTreeMap<usize, f32> = BTreeMap::new();
                    frontier.insert(u0, 0.0);
                    for (step, &want_p) in var.phones.iter().enumerate() {
                        let mut next_f: BTreeMap<usize, f32> = BTreeMap::new();
                        for (&u, &sc) in &frontier {
                            for &arc in &by_src[u] {
                                // Allow optional internal WordBreak inside fused preposition+noun entries (`вла́вке`).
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
                                                .and_modify(|v| *v = v.max(cand))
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
                                        .and_modify(|v| *v = v.max(cand))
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
                        // Also allow consuming a trailing WordBreak/PhraseBreak so the next word starts cleanly.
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
                        // Mark `end_u` as valid start for clitic-joined words (`не откры́л`).
                        if matches!(entry.kind, LexTokenKind::Negation | LexTokenKind::Preposition) {
                            valid_word_starts[end_u] = true;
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

        // Step 2: K-best word sequences from node 0 to node `n - 1`.
        let beam_k = (max_hyps * 4).max(8);
        let mut chart: Vec<Vec<(f32, Vec<usize>)>> = vec![Vec::new(); n];
        chart[0].push((0.0, Vec::new()));

        for u in 0..n {
            if chart[u].is_empty() {
                continue;
            }
            let prefixes = chart[u].clone();
            // Allow skipping leading/trailing boundary arcs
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
            return Vec::new();
        }

        let mut raw_hyps: Vec<LatticeParseHypothesis> = Vec::new();
        for (sc, seq) in finals {
            if let Some(act) = interpret_tokens(&self.entries, seq, metre.intonation) {
                let surface_words = seq.iter().map(|&idx| self.entries[idx].orth).collect();
                raw_hyps.push(LatticeParseHypothesis {
                    surface_words,
                    act,
                    log_score: *sc,
                    posterior: 0.0,
                });
            }
        }

        if raw_hyps.is_empty() {
            return Vec::new();
        }

        raw_hyps.sort_by(|a, b| b.log_score.total_cmp(&a.log_score));
        raw_hyps.truncate(max_hyps);
        let mut z = f32::NEG_INFINITY;
        for h in &raw_hyps {
            z = log_sum_exp(z, h.log_score);
        }
        for h in &mut raw_hyps {
            h.posterior = (h.log_score - z).exp().clamp(0.0, 1.0);
        }
        raw_hyps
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
    let mut evidential = EvidentialMarker::Direct;
    let mut negated = false;
    let mut wh: Option<QuestionKind> = None;
    let mut persons: Vec<&'static str> = Vec::new();
    let mut verb: Option<(ActionPredicate, VerbalAspect)> = None;
    let mut obj: Option<LexicalEntity> = None;
    let mut place: Option<LexicalEntity> = None;
    let mut saw_ignorance = false;

    for &idx in seq {
        match entries[idx].kind {
            LexTokenKind::Evidential(ev) => evidential = ev,
            LexTokenKind::Negation => negated = true,
            LexTokenKind::Wh(q) => wh = Some(q),
            LexTokenKind::IgnorancePhrase => saw_ignorance = true,
            LexTokenKind::Verb(p, a) => {
                if verb.is_none() {
                    verb = Some((p, a));
                }
            }
            LexTokenKind::Person(name) => persons.push(name),
            LexTokenKind::Object(o) => obj = Some(LexicalEntity::ObjectKind(o)),
            LexTokenKind::Place(pl) => place = Some(LexicalEntity::PlaceKind(pl)),
            LexTokenKind::Preposition => {}
        }
    }

    if saw_ignorance {
        return Some(ParsedSpeechAct::Evade);
    }

    // If two persons appear alongside `мол` (e.g. "Марфа мол Фёдор откры́л сунду́к"),
    // the first person is the attributed speaker and the second is the claim's subject!
    let (attributed_source, subject_name) = if evidential == EvidentialMarker::Mol && persons.len() >= 2 {
        (Some(persons[0]), Some(persons[1]))
    } else {
        (None, persons.first().copied())
    };

    let prop = verb.map(|(predicate, aspect)| ClaimProposition {
        subject: subject_name.map(LexicalEntity::PersonName),
        predicate,
        aspect,
        object: obj.clone(),
        place,
        polarity: !negated,
    });

    if let Some(q_kind) = wh {
        return Some(ParsedSpeechAct::Ask {
            kind: q_kind,
            focus: prop,
        });
    }

    // Bryzgunova ИК-3 polar question on declarative word order!
    // ("Фёдор откры́л сунду́к?" vs "Фёдор откры́л сунду́к." — identical words, opposite speech acts!)
    if intonation == IntonationContour::Ik3PolarQuestion {
        return Some(ParsedSpeechAct::Ask {
            kind: QuestionKind::PolarYesNo,
            focus: prop,
        });
    }

    let prop = prop?;
    if prop.predicate == ActionPredicate::PledgeAct && evidential == EvidentialMarker::Direct {
        return Some(ParsedSpeechAct::Pledge {
            promisor: subject_name,
            action: prop.predicate,
            object: obj,
        });
    }

    Some(ParsedSpeechAct::Assert {
        proposition: prop,
        evidential,
        attributed_source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phoneme::PoeticFoot;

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
    fn stress_minimal_homographs_preserve_aspect_and_meaning_in_lattice() {
        let lex = RussianLexicon::town_default();

        // Identical unaccented Cyrillic "Лука выходил" — opposite aspect & verb by stress + vowel reduction!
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

        // Identical unaccented Cyrillic "замок": замо́к (padlock) vs за́мок (manor)!
        let padlock = synthesize_russian_lattice(
            "Пётр слома́л замо́к",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            25.0,
        );
        let manor = synthesize_russian_lattice(
            "Пётр уви́дел за́мок",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            25.0,
        );
        let hp = lex.parse_lattice(&padlock, 2);
        let hm = lex.parse_lattice(&manor, 2);
        match &hp[0].act {
            ParsedSpeechAct::Assert { proposition, .. } => {
                assert_eq!(proposition.object, Some(LexicalEntity::ObjectKind("замок_засов")));
            }
            other => panic!("unexpected {other:?}"),
        }
        match &hm[0].act {
            ParsedSpeechAct::Assert { proposition, .. } => {
                assert_eq!(proposition.object, Some(LexicalEntity::ObjectKind("замок_усадьба")));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn hearsay_xenomarkers_and_dialects_parse_from_phoneme_lattices() {
        let lex = RussianLexicon::town_default();

        // Northern оканье + мол with attributed speaker Марфа
        let north_mol = synthesize_russian_lattice(
            "Ма́рфа мол Фёдор открыва́л сунду́к",
            DialectProfile::NorthernOkanje,
            IntonationContour::Ik1Declarative,
            22.0,
        );
        let hm = lex.parse_lattice(&north_mol, 3);
        match &hm[0].act {
            ParsedSpeechAct::Assert {
                proposition,
                evidential,
                attributed_source,
            } => {
                assert_eq!(*evidential, EvidentialMarker::Mol);
                assert_eq!(*attributed_source, Some("Марфа"));
                assert_eq!(proposition.subject, Some(LexicalEntity::PersonName("Фёдор")));
                assert_eq!(proposition.aspect, VerbalAspect::Imperfective);
            }
            other => panic!("unexpected {other:?}"),
        }

        // Southern Russian [ɣ] + говорят + якобы
        let south_gov = synthesize_russian_lattice(
            "говоря́т Пётр взял серебро́",
            DialectProfile::SouthernGfricative,
            IntonationContour::Ik1Declarative,
            22.0,
        );
        // Verify [ɣ] is genuinely in the lattice!
        assert!(south_gov.arcs.iter().any(|a| a.phone == Phone::Gamma));
        let hg = lex.parse_lattice(&south_gov, 3);
        match &hg[0].act {
            ParsedSpeechAct::Assert { evidential, proposition, .. } => {
                assert_eq!(*evidential, EvidentialMarker::Govoryat);
                assert_eq!(proposition.aspect, VerbalAspect::Perfective);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn syllabo_tonic_trochee_and_iamb_survive_in_phoneme_lattice() {
        // Pushkin trochaic tetrameter: «Бу́ря мгло́ю не́бо кро́ет» (— ◡ — ◡ — ◡ — ◡)
        let trochee_lat = synthesize_russian_lattice(
            "Бу́ря мгло́ю не́бо кро́ет",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            26.0,
        );
        let m_trochee = trochee_lat.scan_metre();
        assert_eq!(m_trochee.syllables.len(), 8);
        assert_eq!(m_trochee.best_foot, PoeticFoot::Trochee);

        // Pushkin iambic tetrameter: «Моро́з и со́лнце день чуде́сный» (◡ — ◡ — ◡ — ◡ — ◡)
        let iamb_lat = synthesize_russian_lattice(
            "Моро́з и со́лнце де́нь чуде́сный",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            26.0,
        );
        let m_iamb = iamb_lat.scan_metre();
        assert_eq!(m_iamb.best_foot, PoeticFoot::Iamb);
    }
}

use gorodok::philology::*;

fn mass(tradition: &Tradition, source: &str, surface: &str) -> f32 {
    let f = tradition.pronunciation(&read_score(source).unwrap());
    log_mass(&f, &read_score(surface).unwrap()).exp()
}

#[test]
fn northern_isoglosses_allow_real_loss_and_preserve_posttonics() {
    let n = Tradition::new(Valley::North);
    for (source, surface, p) in [
        ("tɕˈudo", "tsˈudɔ", 0.55),
        ("tsˈudo", "tsˈudo", 0.45),
        ("ˈavu", "ˈau", 0.35),
        ("ˈavu", "ˈawu", 0.65),
        ("ˈava", "ˈawa", 1.0),
        ("vˈus", "vˈus", 1.0),
        ("ˈav u", "ˈav u", 1.0),
        ("lʲˈѣs", "lʲˈis", 0.45),
        ("lʲˈes", "lʲˈis", 0.0),
        ("mˈatuka", "mˈatuka", 1.0),
    ] {
        assert!(
            (mass(&n, source, surface) - p).abs() < 1e-5,
            "{source} → {surface}"
        );
    }
}

#[test]
fn southern_tables_predict_the_next_nucleus_only_inside_the_word() {
    for (profile, rows) in [
        (Vocalism::Strong, ["a", "a", "a"]),
        (Vocalism::Zhizdra, ["i", "a", "a"]),
        (Vocalism::Don, ["i", "i", "a"]),
    ] {
        let s = Tradition::new(Valley::South(profile));
        for (stressed, expected) in ["a", "o", "u"].into_iter().zip(rows) {
            for input in ["e", "o", "a"] {
                let src = format!("nʲ{input}strˈ{stressed}");
                let dst = format!("nʲ{expected}strˈ{stressed}");
                assert!((mass(&s, &src, &dst) - 1.0).abs() < 1e-5, "{src} → {dst}");
            }
        }
        assert_eq!(mass(&s, "nʲes trˈa", "nʲɪs trˈa"), 1.0);
        assert_eq!(mass(&s, "nʲesotˈu", "nʲɪsatˈu"), 1.0);
        let hard = if profile == Vocalism::Strong {
            "vadˈa"
        } else {
            "vədˈa"
        };
        assert_eq!(mass(&s, "vodˈa", hard), 1.0);
    }
}

#[test]
fn final_fricative_and_inflection_are_word_local_and_syncope_changes_length() {
    let s = Tradition::new(Valley::South(Vocalism::Zhizdra));
    for (src, dst, p) in [
        ("ɡˈus", "ɣˈus", 1.0),
        ("snʲˈeɡ", "snʲˈex", 1.0),
        ("snʲˈeɡ ɡˈus", "snʲˈex ɣˈus", 1.0),
        ("nʲesʲˈot³", "nʲasʲˈotʲ", 0.85),
        ("nʲesʲˈot³", "nʲasʲˈot", 0.15),
        ("kˈot", "kˈotʲ", 0.0),
        ("zˈoloto", "zˈoltə", 0.28),
        ("zˈoloto", "zˈolətə", 0.72),
        ("zˈoloto", "zˈolt", 0.0),
    ] {
        assert!((mass(&s, src, dst) - p).abs() < 1e-5, "{src} → {dst}");
    }
}

use gorodok::phoneme::BandAttenuation;

fn hearth() -> BandAttenuation {
    BandAttenuation::open_distance(1.2, 37.0)
}
fn wind() -> BandAttenuation {
    BandAttenuation::open_distance(1.12, 39.0)
}

#[test]
fn twelve_generations_reperform_the_heard_memory() {
    assert_eq!(CORPUS.len(), 7);
    for (valley, channel, seed) in [
        (Valley::North, hearth(), 1100),
        (Valley::South(Vocalism::Zhizdra), wind(), 2200),
    ] {
        let tradition = Tradition::new(valley);
        let first_losses = if valley == Valley::North {
            [2, 5, 1, 1, 1, 1, 1, 2]
        } else {
            [1, 4, 7, 1, 1, 1, 4, 3]
        };
        for (i, charm) in CORPUS[..6].iter().chain([&RIDGE, &CORPUS[6]]).enumerate() {
            let founder = read_score(charm.score).unwrap();
            let law = CharmLaw::measure(&founder);
            assert_eq!(law.beats.len(), 2);
            assert!(law.works(&founder));
            assert!(!law.alliteration.is_empty());
            if charm.title == "Дождик" {
                assert_eq!(
                    law.beats,
                    vec![vec![true, false, true, false, true, false]; 2]
                );
            }
            let history = tradition.chain(&founder, 12, channel, seed + i as u64);
            let mut curve = String::new();
            let mut syllables = Vec::new();
            for hop in &history {
                hop.heard.validate().unwrap();
                curve.push(if law.works(&hop.memory) { '+' } else { '.' });
                syllables.push(hop.memory.iter().filter(|s| s.phone.is_vowel()).count());
            }
            println!("{valley:?} {} {curve} {syllables:?}", charm.title);
            assert_eq!(
                curve,
                format!(
                    "{}{}",
                    "+".repeat(first_losses[i] - 1),
                    ".".repeat(13 - first_losses[i])
                )
            );
            assert_eq!(history.len(), 12);
            if charm.title == RIDGE.title {
                assert_ne!(history[0].memory, founder);
                if valley != Valley::North {
                    assert_eq!(syllables, [11, 11, 11, 11, 11, 10, 10, 9, 9, 9, 9, 9]);
                }
            }
        }
    }
}

#[test]
fn efficacy_requires_resonance_beat_and_repeated_onset_independently() {
    let score = read_score("tɕˈaʂa tɕˈaʂa").unwrap();
    let law = CharmLaw::measure(&score);
    for (broken, tests) in [
        ("tɕˈoʂa tɕˈaʂa", (false, true, true)),
        ("tɕˈaʂaa tɕˈaʂa", (true, false, true)),
        ("tsˈaʂa tsˈaʂa", (true, true, false)),
    ] {
        let measured = CharmLaw::measure(&read_score(broken).unwrap());
        assert_eq!(
            (
                law.resonance == measured.resonance,
                law.beats == measured.beats,
                law.alliteration == measured.alliteration
            ),
            tests
        );
    }
}

/// Unit edit distance on audible phones and prominence, with free lexical metadata.
fn edits(source: &[Segment], copy: &[Segment]) -> usize {
    let mut row = (0..=copy.len()).collect::<Vec<_>>();
    for (i, s) in source.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, t) in copy.iter().enumerate() {
            let deletion = row[j + 1] + 1;
            let insertion = row[j] + 1;
            let different = (s.phone, s.stressed) != (t.phone, t.stressed);
            let substitution = diagonal + usize::from(different);
            diagonal = row[j + 1];
            row[j + 1] = deletion.min(insertion).min(substitution);
        }
    }
    row[copy.len()]
}

#[test]
fn compare_only_the_two_descendant_recordings() {
    let n = Tradition::new(Valley::North);
    let s = Tradition::new(Valley::South(Vocalism::Zhizdra));
    let founder = read_score(RIDGE.score).unwrap();
    let law = CharmLaw::measure(&founder);
    let ns = n.chain(&founder, 12, hearth(), 1106);
    let ss = s.chain(&founder, 12, wind(), 2206);

    for g in 1usize..=12 {
        let count = g.try_into().unwrap();
        let (nr, sr) = (&ns[g - 1], &ss[g - 1]);
        let na = n.ancestors(&nr.heard, count);
        let sa = s.ancestors(&sr.heard, count);
        let common = na.common(&sa);
        let forms = [na.phones(), sa.phones(), common.phones()];
        let candidates = forms.each_ref();
        let errors = candidates.map(|a| a.most_likely().map(|v| edits(&founder, &v)));
        let support = candidates.map(|a| a.support(&founder));
        let sounds = [law.works(&nr.memory), law.works(&sr.memory)];
        let active = candidates.map(|a| a.most_likely().is_some_and(|v| law.works(&v)));
        println!("Ridge G{g} recovered efficacy {active:?}");
        println!("Ridge G{g} edits {errors:?} support {support:?} working {sounds:?}");
        assert!(nr.heard.arcs.len() > nr.spoken.len() && sr.heard.arcs.len() > sr.spoken.len());
        if g == 3 {
            assert!(active[2]);
            assert!(support[2] > support[0] && support[2] > support[1]);
            assert!(matches!(errors, [Some(n), Some(s), Some(0)] if n > 0 && s > 0));
        }
        if g == 4 {
            assert_eq!(errors[2], Some(1));
        }
    }
}

#[test]
fn close_hearth_preserves_complementary_contrasts_after_syncope() {
    let n = Tradition::new(Valley::North);
    let s = Tradition::new(Valley::South(Vocalism::Zhizdra));
    // Two tellers seated close together. Fixed seeds match the exposed histories.
    let channel = BandAttenuation::open_distance(1.0, 37.0);
    for (charm, index) in [(&CORPUS[3], 3u64), (&RIDGE, 6)] {
        let founder = read_score(charm.score).unwrap();
        let law = CharmLaw::measure(&founder);
        let north = n.chain(&founder, 12, channel, 1100 + index);
        let south = s.chain(&founder, 12, channel, 2200 + index);
        for g in [3usize, 6, 12] {
            let count = g.try_into().unwrap();
            if g == 12 && charm.title == "Оратай" {
                // An independent fieldworker listens to the *same* worn G12
                // singers from farther away, retaining competing analyses.
                let capture = |pass: &Passage, distance, seed| {
                    let field = recite(&pass.spoken).transmit_sampled(distance, seed, None);
                    assert!(field.arcs.len() > pass.spoken.len());
                    field
                };
                let nf = capture(&north[g - 1], hearth(), 12);
                let sf = capture(&south[g - 1], wind(), 12);
                let na = n.ancestors(&nf, count);
                let sa = s.ancestors(&sf, count);
                let forms = [na.phones(), sa.phones(), na.common(&sa).phones()];
                let errors = forms
                    .each_ref()
                    .map(|f| f.most_likely().map(|v| edits(&founder, &v)));
                println!("Оратай G12 independent field recordings, edits {errors:?}, {} reference phones",
                    founder.iter().filter(|s| s.phone.is_segmental()).count());
                assert!(matches!(errors, [Some(n), Some(s), Some(0)] if n > 0 && s > 0));
            }
            let na = n.ancestors(&north[g - 1].heard, count);
            let sa = s.ancestors(&south[g - 1].heard, count);
            let both = na.common(&sa);
            let forms = [na.phones(), sa.phones(), both.phones()];
            let candidates = forms.each_ref();
            let errors = candidates.map(|a| a.most_likely().map(|v| edits(&founder, &v)));
            let active = candidates.map(|a| a.most_likely().is_some_and(|v| law.works(&v)));
            if g >= 6 {
                assert_eq!(
                    [
                        law.works(&north[g - 1].memory),
                        law.works(&south[g - 1].memory)
                    ],
                    [false; 2]
                );
                assert!(active[2]);
                if charm.title == "Оратай" {
                    assert_eq!(active, [false, false, true]);
                }
                assert!(matches!(errors, [Some(n), Some(s), Some(0)] if n > 0 && s > 0));
                let support = candidates.map(|a| a.support(&founder));
                assert!(support[2] > support[0] && support[2] > support[1]);
                let restored = candidates[2].most_likely().unwrap();
                let performance = recite(&restored).transmit_sampled(channel, 42, None);
                assert!(law.heard_in(&performance));
                if charm.title == RIDGE.title {
                    let merged_affricate = read_score(&charm.score.replace("tɕ", "ts")).unwrap();
                    let merged_vowel = read_score(&charm.score.replace("pod·z", "pad·z")).unwrap();
                    assert!((candidates[0].support(&merged_affricate) - support[0]).abs() < 1e-5);
                    assert!((candidates[1].support(&merged_vowel) - support[1]).abs() < 1e-6);
                    assert!(support[2] > 0.9999);
                    assert_eq!(candidates[2].support(&merged_affricate), 0.0);
                    assert_eq!(candidates[2].support(&merged_vowel), 0.0);
                }
            }
            println!(
                "Close {} G{g} edits {errors:?} supports {:?} copies {:?} readings {active:?}",
                charm.title,
                candidates.map(|a| a.support(&founder)),
                [
                    law.works(&north[g - 1].memory),
                    law.works(&south[g - 1].memory)
                ]
            );
        }
    }
}

#[test]
fn exposed_histories_can_lose_all_common_readings() {
    let founder = read_score(RIDGE.score).unwrap();
    let n = Tradition::new(Valley::North);
    let s = Tradition::new(Valley::South(Vocalism::Zhizdra));
    let ns = n.chain(
        &founder,
        4,
        BandAttenuation::open_distance(1.75, 39.0),
        1106,
    );
    let ss = s.chain(&founder, 4, BandAttenuation::open_distance(1.8, 44.0), 2206);
    let count = 4usize.try_into().unwrap();
    let north = n.ancestors(&ns[3].heard, count);
    let south = s.ancestors(&ss[3].heard, count);
    assert!(north.phones().most_likely().is_some() && south.phones().most_likely().is_some());
    assert!(north.common(&south).phones().most_likely().is_none());
}

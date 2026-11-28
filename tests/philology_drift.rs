use gorodok::philology::*;

fn mass(tradition: &Tradition, source: &str, surface: &str) -> f32 {
    let f = tradition.pronunciation(&read_score(source).unwrap());
    log_mass(&f, &read_score(surface).unwrap()).exp()
}

#[test]
fn northern_isoglosses_allow_real_loss_and_preserve_posttonics() {
    let n = Tradition::new(Valley::North);
    for (source, surface, p) in [
        ("tɕˈudo", "tsˈudɔ", 0.55), ("tsˈudo", "tsˈudo", 0.45),
        ("ˈavu", "ˈau", 0.35), ("ˈavu", "ˈawu", 0.65), ("ˈava", "ˈawa", 1.0),
        ("vˈus", "vˈus", 1.0), ("ˈav u", "ˈav u", 1.0),
        ("lʲˈѣs", "lʲˈis", 0.45), ("lʲˈes", "lʲˈis", 0.0),
        ("mˈatuka", "mˈatuka", 1.0),
    ] {
        assert!((mass(&n, source, surface) - p).abs() < 1e-5, "{source} → {surface}");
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
        let hard = if profile == Vocalism::Strong { "vadˈa" } else { "vədˈa" };
        assert_eq!(mass(&s, "vodˈa", hard), 1.0);
    }
}

#[test]
fn final_fricative_and_inflection_are_word_local_and_syncope_changes_length() {
    let s = Tradition::new(Valley::South(Vocalism::Zhizdra));
    for (src, dst, p) in [
        ("ɡˈus", "ɣˈus", 1.0), ("snʲˈeɡ", "snʲˈex", 1.0),
        ("snʲˈeɡ ɡˈus", "snʲˈex ɣˈus", 1.0),
        ("nʲesʲˈot³", "nʲasʲˈotʲ", 0.85), ("nʲesʲˈot³", "nʲasʲˈot", 0.15),
        ("kˈot", "kˈotʲ", 0.0), ("zˈoloto", "zˈoltə", 0.28),
        ("zˈoloto", "zˈolətə", 0.72), ("zˈoloto", "zˈolt", 0.0),
    ] {
        assert!((mass(&s, src, dst) - p).abs() < 1e-5, "{src} → {dst}");
    }
}

use gorodok::phoneme::BandAttenuation;

fn hearth() -> BandAttenuation { BandAttenuation::open_distance(1.9, 39.0) }
fn wind() -> BandAttenuation { BandAttenuation::open_distance(2.1, 44.0) }

#[test]
fn twelve_generations_reperform_the_heard_memory() {
    assert_eq!(CORPUS.len(), 6);
    for (valley, channel, seed) in [
        (Valley::North, hearth(), 1100),
        (Valley::South(Vocalism::Zhizdra), wind(), 2200),
    ] {
        let tradition = Tradition::new(valley);
        for (i, charm) in CORPUS.iter().chain([&RIDGE]).enumerate() {
            let founder = read_score(charm.score).unwrap();
            let law = CharmLaw::measure(&founder);
            assert_eq!(law.beats.len(), 2);
            assert!(law.works(&founder));
            let history = tradition.chain(&founder, 12, channel, seed + i as u64);
            let mut curve = String::new();
            let mut syllables = Vec::new();
            for hop in &history {
                hop.heard.validate().unwrap();
                curve.push(if law.works(&hop.memory) { '+' } else { '.' });
                syllables.push(hop.memory.iter().filter(|s| s.phone.is_vowel()).count());
            }
            println!("{valley:?} {} {curve} {syllables:?}", charm.title);
            assert_eq!(history.len(), 12);
            if charm.title == RIDGE.title {
                assert_ne!(history[0].memory, founder);
                assert_ne!(history[0].memory, history[11].memory);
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
        assert_eq!((law.resonance == measured.resonance, law.beats == measured.beats,
            law.alliteration == measured.alliteration), tests);
    }
}

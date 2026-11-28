//! Received mono PCM is the only acoustic input to recognition.
use crate::percept::{PitchRegister, RelativeDirection, VoiceCue};
use crate::phoneme::{ArcProsody, PhonemeLattice};
use realfft::RealFftPlanner;
use rubato::{FftFixedInOut, Resampler};
use std::f64::consts::PI;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

mod ctc;
pub type AudioResult<T> = Result<T, Box<dyn std::error::Error>>;
const RATE: usize = 16_000;
const WINDOW: usize = 400;
const FFT: usize = 512;
const BINS: usize = 80;
const VOCAB: usize = 127;

#[derive(Debug, Clone)]
pub struct Wave {
    pub rate: u32,
    pub samples: Vec<f32>,
}

impl Wave {
    pub fn read(path: &Path) -> AudioResult<Self> {
        let mut wav = hound::WavReader::open(path)?;
        let spec = wav.spec();
        if spec.channels != 1 || !(8000..=192000).contains(&spec.sample_rate) {
            return Err("expected a mono WAV at 8–192 kHz".into());
        }
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => wav.samples().collect::<Result<_, _>>()?,
            hound::SampleFormat::Int => {
                let scale = 2f32.powi(i32::from(spec.bits_per_sample) - 1);
                wav.samples::<i32>()
                    .map(|v| v.map(|x| x as f32 / scale))
                    .collect::<Result<_, _>>()?
            }
        };
        if !samples.iter().all(|s| s.is_finite()) {
            return Err("non-finite WAV sample".into());
        }
        Ok(Self {
            rate: spec.sample_rate,
            samples,
        })
    }

    pub fn write(&self, path: &Path) -> AudioResult<()> {
        let mut wav = hound::WavWriter::create(
            path,
            hound::WavSpec {
                channels: 1,
                sample_rate: self.rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )?;
        for &v in &self.samples {
            wav.write_sample((v * 32768.0).round().clamp(-32768.0, 32767.0) as i16)?;
        }
        wav.finalize()?;
        Ok(())
    }

    pub fn mono_16k(&self) -> AudioResult<Vec<f32>> {
        if self.rate == RATE as u32 {
            return Ok(self.samples.clone());
        }
        let mut resampler = FftFixedInOut::<f32>::new(self.rate as usize, RATE, 1024, 1)?;
        let delay = resampler.output_delay();
        let len = (self.samples.len() * RATE + self.rate as usize / 2) / self.rate as usize;
        let mut out = Vec::new();
        let mut buffer = vec![0.; resampler.input_frames_next()];
        for chunk in self.samples.chunks(buffer.len()) {
            buffer.fill(0.);
            buffer[..chunk.len()].copy_from_slice(chunk);
            out.extend_from_slice(&resampler.process(&[&buffer], None)?[0]);
        }
        buffer.fill(0.);
        while out.len() < delay + len {
            out.extend_from_slice(&resampler.process(&[&buffer], None)?[0]);
        }
        Ok(out[delay..delay + len].to_vec())
    }
}

/// Source level at one metre, barrier transmission, and receiver-local noise.
#[derive(Debug, Copy, Clone)]
pub enum Barrier {
    Open,
    TimberDoor,
    LatchedShutter,
}
#[derive(Debug, Copy, Clone)]
pub struct RoomChannel {
    pub metres: f32,
    pub barrier: Barrier,
    pub noise_dbfs: f32,
    pub seed: u64,
}

impl RoomChannel {
    pub fn receive(self, wave: &Wave) -> Wave {
        let (cutoff, loss_db) = match self.barrier {
            Barrier::Open => (None, 0.),
            Barrier::TimberDoor => (Some(1100.), 9.),
            Barrier::LatchedShutter => (Some(680.), 13.),
        };
        let gain = 10f32.powf(-loss_db / 20.) / self.metres.max(1.);
        let omega = 2. * std::f32::consts::PI * cutoff.unwrap_or(1000.) / wave.rate as f32;
        let cos = omega.cos();
        let alpha = omega.sin() / 2f32.sqrt();
        let b0 = (1. - cos) / (2. * (1. + alpha));
        let a1 = -2. * cos / (1. + alpha);
        let a2 = (1. - alpha) / (1. + alpha);
        let (mut z1, mut z2) = (0., 0.);
        let mut state = self.seed;
        let mut pink = [0.; 3];
        let noise_gain = 10f32.powf(self.noise_dbfs / 20.);
        let samples = wave
            .samples
            .iter()
            .map(|&input| {
                let signal = if cutoff.is_some() {
                    let y = b0 * input + z1;
                    z1 = 2. * b0 * input - a1 * y + z2;
                    z2 = b0 * input - a2 * y;
                    y
                } else {
                    input
                };
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let white = ((state >> 40) as f32 / 8388608. - 1.) * 3f32.sqrt();
                // Three leaky integrators approximate a 1/f power spectrum.
                pink[0] = 0.99765 * pink[0] + 0.099046 * white;
                pink[1] = 0.963 * pink[1] + 0.2965164 * white;
                pink[2] = 0.57 * pink[2] + 1.0526913 * white;
                gain * signal + noise_gain * (pink.iter().sum::<f32>() + 0.1848 * white) / 3.0
            })
            .collect();
        Wave {
            rate: wave.rate,
            samples,
        }
    }
}

pub struct Features {
    pub mel: Vec<f32>,
    /// 10 ms measurements at fbank frame centres (first at 5 ms).
    pub acoustics: Vec<(f32, Option<f32>)>,
    pub median_hz: Option<f32>,
}

impl Features {
    /// Centre of gravity on the mel scale, expressed in the voice cue's byte range.
    pub fn spectral_brightness(&self) -> u8 {
        let (mut moment, mut total) = (0., 0.);
        for row in self.mel.chunks_exact(BINS) {
            for (bin, &lp) in row.iter().enumerate() {
                let e = lp.exp();
                moment += bin as f32 * e;
                total += e;
            }
        }
        (255. * moment / ((BINS - 1) as f32 * total.max(f32::MIN_POSITIVE))).round() as u8
    }
}

fn yin(x: &[f64]) -> Option<f32> {
    // A fixed comparison window keeps the long-lag estimates unbiased.
    const MAX: usize = 229; // 70 Hz
    let mut diff = [1.; MAX + 1];
    let mut sum = 0.;
    for lag in 1..=MAX {
        let d: f64 = (0..x.len() - MAX)
            .map(|i| (x[i] - x[i + lag]).powi(2))
            .sum();
        sum += d;
        if sum > 1e-10 {
            diff[lag] = d * lag as f64 / sum;
        }
        if lag > 34 && diff[lag - 1] < 0.15 && diff[lag] >= diff[lag - 1] {
            let (a, b, c) = (diff[lag - 2], diff[lag - 1], diff[lag]);
            let offset = (a - c) / (2. * (a - 2. * b + c)).max(1e-12);
            return Some((RATE as f64 / (lag as f64 - 1. + offset)) as f32);
        }
    }
    None
}

pub fn features(x: &[f32]) -> Features {
    let window: Vec<_> = (0..WINDOW)
        .map(|i| (0.5 - 0.5 * (2. * PI * i as f64 / 399.).cos()).powf(0.85))
        .collect();
    let mel = |hz: f64| 1127. * (1. + hz / 700.).ln();
    let step = (mel(7600.) - mel(20.)) / 81.;
    let filters: Vec<Vec<_>> = (0..BINS)
        .map(|b| {
            (0..256)
                .filter_map(|k| {
                    let w = 1. - ((mel(k as f64 * 31.25) - mel(20.)) / step - (b + 1) as f64).abs();
                    (w > 0.).then_some((k, w))
                })
                .collect()
        })
        .collect();
    let fft = RealFftPlanner::<f64>::new().plan_fft_forward(FFT);
    let mut input = fft.make_input_vec();
    let mut output = fft.make_output_vec();
    let mut scratch = fft.make_scratch_vec();
    let mut frame = [0.; WINDOW];
    let mut result = Features {
        mel: Vec::new(),
        acoustics: Vec::new(),
        median_hz: None,
    };
    if x.len() <= WINDOW {
        return result;
    }
    let win_power: f64 = window.iter().map(|w| w * w).sum();
    for f in 0..(x.len() + 80) / 160 {
        for (i, v) in frame.iter_mut().enumerate() {
            let j = (f * 160 + i) as isize - 120;
            let mirrored = if j < 0 {
                -1 - j
            } else if j >= x.len() as isize {
                2 * x.len() as isize - 1 - j
            } else {
                j
            };
            *v = x[mirrored as usize] as f64;
        }
        let mean = frame.iter().sum::<f64>() / WINDOW as f64;
        for v in &mut frame {
            *v -= mean;
        }
        let pitch = yin(&frame);
        for i in 0..WINDOW {
            input[i] = frame[i] * window[i];
        }
        input[WINDOW..].fill(0.);
        fft.process_with_scratch(&mut input, &mut output, &mut scratch)
            .unwrap();
        let energy: f64 = output[10..=96].iter().map(|c| c.norm_sqr()).sum();
        let db = 10. * (2. * energy / (FFT as f64 * win_power)).max(1e-12).log10();
        result
            .acoustics
            .push((db as f32, pitch.filter(|_| db > -65.)));
        for i in 0..WINDOW {
            input[i] = (frame[i] - 0.97 * frame[i.saturating_sub(1)]) * window[i];
        }
        input[WINDOW..].fill(0.);
        fft.process_with_scratch(&mut input, &mut output, &mut scratch)
            .unwrap();
        for filter in &filters {
            let e: f64 = filter.iter().map(|&(k, w)| w * output[k].norm_sqr()).sum();
            result.mel.push(e.max(f32::EPSILON as f64).ln() as f32);
        }
    }
    let mut hz: Vec<_> = result.acoustics.iter().filter_map(|x| x.1).collect();
    hz.sort_by(f32::total_cmp);
    result.median_hz = hz.get(hz.len() / 2).copied();
    if let Some(median) = result.median_hz {
        for (_, p) in &mut result.acoustics {
            *p = p.map(|f| 12. * (f / median).log2());
        }
    }
    result
}

/// Align a CTC spike with local acoustic measurements. The first ZIPA
/// receptive field is centered at 35 ms; frame i advances by 20 ms.
fn prosody(ac: &[(f32, Option<f32>)], start: usize, end: usize) -> ArcProsody {
    let slice = &ac[(2 * start + 3).min(ac.len())..(2 * end + 3).min(ac.len())];
    let mut voiced: Vec<_> = slice.iter().filter_map(|x| x.1).collect();
    // A one-hop octave jump is a common YIN period-doubling error at onset.
    // Preserve a sustained rise, which accumulates across successive hops.
    let mut previous = None;
    let mut slope = 0.;
    for (i, p) in slice
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.1.map(|p| (i, p)))
    {
        if let Some((j, q)) = previous {
            let mut delta: f32 = p - q;
            if i - j <= 2 && (delta.abs() - 12.).abs() < 2. {
                delta -= 12. * delta.signum();
            }
            slope += delta;
        }
        previous = Some((i, p));
    }
    voiced.sort_by(f32::total_cmp);
    ArcProsody {
        duration_ms: ((end - start) * 20).min(65535) as u16,
        energy_db: slice.iter().map(|x| x.0).fold(-120., f32::max),
        pitch_st: voiced.get(voiced.len() / 2).copied(),
        pitch_slope_st: slope,
    }
}

pub fn silero_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c == '\u{301}' {
            if let Some(v) = out.pop() {
                out.push('+');
                out.push(v);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Identifying cues and segmental evidence from the same receiver window.
#[derive(Clone, Debug, PartialEq)]
pub struct Hearing {
    pub lattice: PhonemeLattice,
    pub voice: VoiceCue,
}

pub struct Models {
    child: Child,
    input: Option<ChildStdin>,
    output: ChildStdout,
    pub tokens: Vec<String>,
}
impl Models {
    pub fn open(dir: &Path) -> AudioResult<Self> {
        let vocab = std::fs::read_to_string(dir.join("zipa-small-crctc-ns-700k/tokens.txt"))?;
        let tokens = read_tokens(&vocab)?;
        let mut child =
            Command::new(std::env::var_os("GORODOK_PYTHON").unwrap_or_else(|| "python3".into()))
                .args(["-u", "-c", include_str!("audio/worker.py")])
                .arg(dir)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?;
        Ok(Self {
            input: child.stdin.take(),
            output: child.stdout.take().unwrap(),
            child,
            tokens,
        })
    }

    fn request(&mut self, op: u8, data: &[u8]) -> AudioResult<Vec<f32>> {
        let input = self.input.as_mut().unwrap();
        input.write_all(&[op])?;
        input.write_all(&u32::try_from(data.len())?.to_le_bytes())?;
        input.write_all(data)?;
        input.flush()?;
        let mut hdr = [0; 5];
        self.output.read_exact(&mut hdr)?;
        let n = u32::from_le_bytes(hdr[1..].try_into()?) as usize;
        let mut bytes = vec![0; n];
        self.output.read_exact(&mut bytes)?;
        if hdr[0] != 0 {
            return Err(String::from_utf8_lossy(&bytes).into_owned().into());
        }
        if n % 4 != 0 {
            return Err("incomplete inference response".into());
        }
        Ok(bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect())
    }

    pub fn synthesize(&mut self, text: &str, voice: &str) -> AudioResult<Wave> {
        let samples = self.request(b'S', format!("{}\0{}", voice, silero_text(text)).as_bytes())?;
        Ok(Wave {
            rate: 24000,
            samples,
        })
    }

    pub fn posteriors(&mut self, f: &Features) -> AudioResult<Vec<f32>> {
        self.request(
            b'Z',
            &f.mel
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<_>>(),
        )
    }

    pub fn listen(
        &mut self,
        wave: &Wave,
        direction: RelativeDirection,
    ) -> AudioResult<(Hearing, Option<f32>)> {
        let f = features(&wave.mono_16k()?);
        let posterior = self.posteriors(&f)?;
        let lattice = decode(&posterior, &self.tokens, &f)?;
        let register = match f.median_hz {
            Some(h) if h < 115. => PitchRegister::LowBass,
            Some(h) if h < 175. => PitchRegister::Baritone,
            Some(h) if h > 235. => PitchRegister::HighSoprano,
            Some(_) => PitchRegister::TenorContralto,
            None => PitchRegister::Unmeasured,
        };
        let voice = VoiceCue {
            register,
            spectral_brightness: f.spectral_brightness(),
            direction,
            snr_db: lattice.snr_db,
        };
        Ok((Hearing { lattice, voice }, f.median_hz))
    }

    pub fn hear(&mut self, wave: &Wave) -> AudioResult<PhonemeLattice> {
        Ok(self.listen(wave, RelativeDirection::SameRoom)?.0.lattice)
    }
}
impl Drop for Models {
    fn drop(&mut self) {
        // Close the request stream so the worker exits normally at EOF.
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

pub fn read_tokens(text: &str) -> AudioResult<Vec<String>> {
    let mut tokens = Vec::new();
    for line in text.lines() {
        let (token, id) = line.rsplit_once(' ').ok_or("invalid ZIPA token table")?;
        if id.parse::<usize>()? != tokens.len() {
            return Err("noncontiguous ZIPA token IDs".into());
        }
        tokens.push(token.to_string());
    }
    if tokens.len() != VOCAB || tokens[0] != "<blk>" {
        return Err("unexpected ZIPA vocabulary".into());
    }
    Ok(tokens)
}
pub fn decode(logp: &[f32], tokens: &[String], f: &Features) -> AudioResult<PhonemeLattice> {
    if tokens.len() != VOCAB
        || logp.is_empty()
        || logp.len() % tokens.len() != 0
        || logp.len() / tokens.len() > u16::MAX as usize
    {
        return Err(
            io::Error::new(io::ErrorKind::InvalidData, "unsupported ZIPA frame count").into(),
        );
    }
    ctc::decode(logp, tokens, &f.acoustics)
}

pub(crate) fn phone_ctc(
    lp: &[f32],
    vocab: &[crate::phoneme::Phone],
    ac: Option<&[(f32, Option<f32>)]>,
    beam: f32,
    snr: f32,
) -> PhonemeLattice {
    // Legacy callers provide measurements already centered on the 50 Hz rows.
    let mut track = vec![(-120., None); 3];
    for &point in ac.unwrap_or(&[]) {
        track.extend([point, point]);
    }
    let mut lattice = ctc::decode_labels(lp, vocab.len() + 1, &track, beam as f64, |runs| {
        vec![(
            runs.iter().map(|&(k, a, b)| (vocab[k - 1], a, b)).collect(),
            0.,
        )]
    })
    .expect("valid CTC matrix");
    lattice.snr_db = snr;
    lattice
}

impl Models {
    pub fn perform(
        &mut self,
        text: &str,
        voice: &str,
        contour: crate::phoneme::IntonationContour,
    ) -> AudioResult<Wave> {
        let mut wave = self.synthesize(text, voice)?;
        if contour == crate::phoneme::IntonationContour::Ik3PolarQuestion {
            raise_nucleus(&mut wave)?;
        }
        // The listener observes exactly the PCM16 performance that can be saved.
        for s in &mut wave.samples {
            *s = (*s * 32768.).round().clamp(-32768., 32767.) / 32768.;
        }
        Ok(wave)
    }
}

/// Pitch-synchronous overlap-add on the final voiced nucleus. Silero's question
/// punctuation alone can leave a falling nucleus. Change the emitted pressure
/// wave so the requested ИК-3 must survive the listener's own pitch analysis.
fn raise_nucleus(wave: &mut Wave) -> AudioResult<()> {
    let f = features(&wave.mono_16k()?);
    let Some(median) = f.median_hz else {
        return Err("no voiced nucleus for ИК-3".into());
    };
    let track = &f.acoustics;
    let mut regions = Vec::new();
    let mut i = 0;
    while i < track.len() {
        if track[i].1.is_none() {
            i += 1;
            continue;
        }
        let start = i;
        while i < track.len() && track[i].1.is_some() {
            i += 1;
        }
        if i - start >= 4 {
            regions.push((start, i));
        }
    }
    let &(a, b) = regions.last().ok_or("no sustained nucleus for ИК-3")?;
    let hop = wave.rate as usize / 100;
    let from = a * hop;
    let to = (b * hop).min(wave.samples.len());
    let period = |n: usize| {
        let st = track[(n / hop).clamp(a, b - 1)].1.unwrap_or(0.);
        wave.rate as f64 / (median * 2f32.powf(st / 12.)) as f64
    };
    let mut marks = Vec::new();
    let mut pos = from;
    while pos < to {
        marks.push(pos);
        let p = period(pos);
        let next = pos + p.round() as usize;
        let radius = (p * 0.18) as usize;
        // Align epochs on the same polarity of the glottal cycle.
        pos = (next - radius..=(next + radius).min(to.saturating_sub(1)))
            .max_by(|&i, &j| wave.samples[i].total_cmp(&wave.samples[j]))
            .unwrap_or(to);
    }
    if marks.len() < 3 {
        return Err("voiced nucleus too short for ИК-3".into());
    }
    let mut accum = vec![0.; to - from];
    let mut weights = vec![0.; to - from];
    let mut dest = from as f64;
    while (dest as usize) < to {
        let t = dest as usize;
        let index = marks.partition_point(|&m| m < t);
        let mark = match (index.checked_sub(1), marks.get(index)) {
            (Some(j), Some(&m)) if t - marks[j] < m - t => marks[j],
            (_, Some(&m)) => m,
            _ => *marks.last().unwrap(),
        };
        let p = period(mark);
        let width = p.round() as isize;
        for offset in -width..=width {
            let out = t as isize + offset;
            let inp = mark as isize + offset;
            if out < from as isize
                || out >= to as isize
                || inp < 0
                || inp >= wave.samples.len() as isize
            {
                continue;
            }
            let w = (0.5 + 0.5 * (PI * offset as f64 / width as f64).cos()) as f32;
            accum[out as usize - from] += w * wave.samples[inp as usize];
            weights[out as usize - from] += w;
        }
        // Rise across the nucleus, arriving high before the final consonant.
        let phase = ((dest - from as f64) / (to - from) as f64).clamp(0., 1.);
        dest += p / 2f64.powf((-3. + 14. * phase) / 12.);
    }
    for j in 0..accum.len() {
        if weights[j] > 0.01 {
            let blend = (j.min(accum.len() - 1 - j) as f32 / (0.006 * wave.rate as f32)).min(1.);
            wave.samples[from + j] =
                wave.samples[from + j] * (1. - blend) + accum[j] / weights[j] * blend;
        }
    }
    Ok(())
}

/// Measured realization for one listener, using only the speaker's selected
/// intent or local recitation source. The returned WAV is the received signal.
pub fn realize_utterance(
    models: &mut Models,
    log: &[crate::percept::InhabitantPercept],
    lexicon: &crate::russian::RussianLexicon,
    proposal: &crate::epistemic::ProposedUtterance,
    voice: &str,
    room: RoomChannel,
) -> AudioResult<(Wave, PhonemeLattice)> {
    use crate::{percept::PerceptObservation, russian::SpeechActIntent};
    let mut words = match proposal.act {
        SpeechActIntent::Recite { source_seq } => match &log
            .get(source_seq.0 as usize)
            .ok_or("missing recitation source")?
            .observation
        {
            PerceptObservation::Visual { objects, .. } => objects
                .iter()
                .find_map(|o| o.inscription_text)
                .ok_or("no legible inscription")?
                .to_string(),
            PerceptObservation::Speech { lattice, .. } => {
                let reading = lexicon
                    .parse_lattice(lattice, 1)
                    .into_iter()
                    .next()
                    .filter(|h| h.posterior >= crate::epistemic::TAU_HEAR)
                    .ok_or("no intelligible wording for vocal reproduction")?;
                reading.surface_words.join(" ")
            }
            _ => return Err("recitation needs a speech or inscription percept".into()),
        },
        _ => lexicon
            .wording(&proposal.act)
            .ok_or("intent has no Russian inflection")?,
    };
    if matches!(proposal.act, SpeechActIntent::Ask { .. }) {
        words.push('?');
    } else {
        words.push('.');
    }
    let emitted = models.perform(&words, voice, proposal.contour)?;
    let mut received = room.receive(&emitted);
    for s in &mut received.samples {
        *s = (*s * 32768.).round().clamp(-32768., 32767.) / 32768.;
    }
    let lattice = models.hear(&received)?;
    Ok((received, lattice))
}

# Speaking to Берёзовка

`gorodok speak` starts a fresh inhabited Berezovka, **not** the scripted test incident. It appends the visitor's received phone lattice to the addressed resident's log. The reply policy reads that resident's memory. A citable question can elicit an eyewitness answer, an unsupported question elicits «не знаю», and an unclear recording elicits «повторите». The trace prints the local percept number, vowel measurements, represented readings, unresolved mass, intended reply, evidence, and audit grade.

Set `GORODOK_MODELS_DIR` to a directory containing these three files. Use trusted model files because Torch loads the Silero package as Python code.

| File relative to the model directory | SHA-256 of the recording source |
|---|---|
| `silero/v5_6_ru.pt` | `04cc9b1d08ce38bcaa9d02c488d80d3e6806d17f7eaa7c95982f36a3cbf50b2e` |
| `zipa-small-crctc-ns-700k/model.onnx` | `6ae923a80103809041d7b3d53f1bff5215690c598b110a8ad4d1f402a8811a7a` |
| `zipa-small-crctc-ns-700k/tokens.txt` | `f8e042a0c9130532b22d03ec7cae2f75a23fbec70c450c31a8efb51787b2b8fe` |

The persistent local worker uses float32 ONNX Runtime's CPU execution provider and CPU Torch. The recordings used Python 3.14.4, Torch 2.15.0+cpu, ONNX Runtime 1.32.0, NumPy 2.5.5, and OmegaConf 2.4.0. To reproduce that environment and try the conversation, run the following on the build host with `VENV` set to the chosen environment directory.

```sh
uv venv --python 3.14 "$VENV"
uv pip install --python "$VENV/bin/python" --index-url https://download.pytorch.org/whl/cpu 'torch==2.15.0+cpu'
uv pip install --python "$VENV/bin/python" 'onnxruntime==1.32.0' 'numpy==2.5.5' 'omegaconf==2.4.0'
export GORODOK_PYTHON="$VENV/bin/python"
cargo build --release --bin gorodok
target/release/gorodok synth-question --models-dir "$GORODOK_MODELS_DIR" --text 'Кто́ открывал сунду́к?' --out question.wav
target/release/gorodok speak --models-dir "$GORODOK_MODELS_DIR" --to Марфа --wav question.wav --out-wav reply.wav
target/release/gorodok inspect-berezovka
```

## What changed on contact with speech

ZIPA often emits a one-frame spike followed by blanks. Wave 1 treated each argmax span as one Russian phone and averaged the probability it kept per span. Repeated labels separated by a blank can be distinct segments. A blank between a consonant and `ʲ` can still belong to one palatalized phone. The decoder now searches collapsed scalar prefixes with distinct blank and nonblank continuations, then scores all alignments of each surviving string against the full matrix. The sum of those disjoint string probabilities is `retained_mass`. A Viterbi alignment provides one timing for each reading. Scalar spelling rules join modifiers and affricates. Unsupported material survives as an unknown phone.

The old metre scanner pooled vowel arcs from mutually exclusive readings. The displayed scan now follows the best complete timed CTC path. Lexical inference scans each retained path separately. It infers boundaries and scores local pronunciation differences, including reduction and hard/soft alternation. Each path has an unknown competitor. The resulting semantic weights depend on the small town lexicon and edit costs. They are uncalibrated. A listener can cite a claim only when the readings that entail it together carry more than half of the whole mass, unresolved part included, and more than the room's own noise gives any reading. The speaker's gate requires a licence for every reading that can contribute to such a claim, on every lattice, however little mass it retains.

The noise condition is measured, not chosen. `cargo test --release --test hearing_floor -- --ignored` pushes 512 takes of the room's pink noise with nobody speaking (1 s and 2.5 s; -58, -46, -34 and -22 dBFS; seeds 0 to 63) through the same recogniser, decoder and parser and records the largest pooled reading mass in `fixtures/hearing/noise_floor.tsv`. All 512 decoded to a lattice and none received any reading, so the measured floor is zero. In the live test the stress-shifted learner question «Кто́ откры́вал сунду́к?» kept 0.062 of its mass in the lattice and gave its strongest reading 0.032. That is above the noise and far below one half: something was said, and it was not understood.

The Rust frontend mirrors the end samples, removes DC, applies pre-emphasis and the Povey window, then computes a 512-point power spectrum and 80 log-mel bands. A separate window before pre-emphasis measures 300–3000 Hz energy. Pitch is measured every 10 ms with YIN and expressed relative to the voiced median of the take. CTC alignment uses a 35 ms receptive-field offset. Xenia's native punctuation gave the final vowel of «Фёдор открыл сундук?» a slope of −0.36 semitones. Explicit ИК-3 realization therefore applies pitch-synchronous overlap-add to the voiced nucleus before transmission. The receiver obtains contour exclusively from the resulting PCM.

The fixture pairs contain Silero's 24 kHz PCM16 and the raw little-endian float32 ZIPA output, one row of 127 log probabilities per 20 ms. Every take uses Xenia. The shutter take uses the statement waveform, three metres of distance, a 680 Hz low-pass, and receiver-local noise seeded with 17. The file pair `fbank-{input,reference}.f32` contains a separate 16 kHz signal and an independent NumPy implementation of the Swift framing equations.

```sh
cargo test --release --test audio_contact -- --nocapture
cargo test --release --test audio_contact live_silero_and_zipa -- --ignored
```

The live check compares all eight takes to the unchanged recorded fixtures. With the same model hashes and package versions on a second CPU, peak differences reached 3.61 PCM16 units and `1.91e-5` in log probability; the largest per-frame total variation was `1.52e-6`. Each decoded best phone string and metre scan was identical. The portable gate checks sample rate and count, peak error at most four PCM16 units, RMS at most half a unit, peak log-probability error at most `2e-5`, total variation at most `2e-6` on **every** frame, and the decoded results. Set `GORODOK_STRICT_AUDIO_REFERENCE=1` to additionally require the original single-unit peak PCM and `1e-5` log-probability limits. These are numerical reproducibility controls, not lexical calibration.

## What reached the listener

In «за́мок», the two noun vowels spanned 100 and 60 ms. In «замо́к», they spanned 60 and 80 ms and the final vowel was heard as /o/. The two Лука performances differed in timing and energy, although ZIPA gave both the same leading scalar string. In the verb’s first vowel, the «вы́ходил» take reached −19.7 dBFS and the «выходи́л» take reached −20.7 dBFS. At the last vowel the respective peaks were −28.7 and −22.9 dBFS.

The final /u/ of the statement fell 1.29 semitones. The corresponding vowel of the performed question rose 7.58 semitones. Closing the shutter and adding rain to the statement left five /a/ segments on the leading path and no measurable pitch. «Кто́ открывал сунду́к?» stresses the monosyllable «кто» and leaves the verb unmarked. The live test also moves the stress explicitly to «откры́вал».

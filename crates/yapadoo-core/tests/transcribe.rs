//! Runs the real model. Needs scripts/get-models.sh to have been run.

use std::path::Path;
use yapadoo_core::{Engine, detect::Detector};

#[test]
fn transcribes_real_speech() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let engine = Engine::load(&root.join("models/en-ru-uk.tzf"), &root.join("models/silero_vad.onnx"), 4)
        .expect("models missing: run scripts/get-models.sh");
    for (clip, expected) in [
        ("2830-3980-0043", "Experience proves this."),
        ("4507-16021-0012", "Why should one halt on the way?"),
        ("8455-210777-0068", "Your power is sufficient, I said."),
    ] {
        let samples = clip_samples(clip);
        // As recorded, and from a microphone that is far too quiet.
        for volume in [1.0, 0.003] {
            let mut dictation = engine.dictate("en", &no_words).unwrap();
            for chunk in samples.chunks(1600) {
                dictation.push(&chunk.iter().map(|s| s * volume).collect::<Vec<_>>());
            }
            assert_eq!(dictation.finish().clean, expected, "{clip} at {volume}");
        }
    }
}

#[test]
fn loads_the_bangla_pack() {
    let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let engine =
        Engine::load(&models.join("bn.tzf"), &models.join("silero_vad.onnx"), 1).expect("models missing: run scripts/get-models.sh");
    assert_eq!(engine.languages(), ["bn"]);
    assert!(engine.dictate("bn", &no_words).is_ok());
}

#[test]
fn picks_the_language_being_spoken() {
    let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let vad = models.join("silero_vad.onnx");
    let detector = Detector::load(&models.join("tinylid.bin"), &vad).expect("models missing: run scripts/get-models.sh");
    let english = Engine::load(&models.join("en-ru-uk.tzf"), &vad, 4).unwrap();
    let bangla = Engine::load(&models.join("bn.tzf"), &vad, 4).unwrap();
    // Bangla first, so English can't win by being the fallback.
    let engines = [("bn", &bangla), ("en", &english)];
    for (clip, language, expected) in [
        ("4507-16021-0012", "en", "Why should one halt on the way?"),
        ("bn-070a2946a9", "bn", "বিষয়টি পুলিশকে জানানো হয়।"),
    ] {
        for volume in [1.0, 0.003] {
            let mut dictation = detector.dictate(&engines, &no_words).unwrap();
            for chunk in clip_samples(clip).chunks(1600) {
                dictation.push(&chunk.iter().map(|s| s * volume).collect::<Vec<_>>()).unwrap();
            }
            let (heard, _, transcript) = dictation.finish().unwrap();
            assert_eq!((heard, transcript.clean.as_str()), (language, expected), "{clip} at {volume}");
        }
    }

    let mut silence = detector.dictate(&engines, &no_words).unwrap();
    silence.push(&[0.0; 48_000]).unwrap();
    assert_eq!(silence.finish().unwrap().2.clean, "");
}

#[test]
fn follows_from_one_language_to_the_other() {
    let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let vad = models.join("silero_vad.onnx");
    let detector = Detector::load(&models.join("tinylid.bin"), &vad).expect("models missing: run scripts/get-models.sh");
    let english = Engine::load(&models.join("en-ru-uk.tzf"), &vad, 4).unwrap();
    let bangla = Engine::load(&models.join("bn.tzf"), &vad, 4).unwrap();
    let engines = [("en", &english), ("bn", &bangla)];
    let (en, bn) = ("Why should one halt on the way?", "বিষয়টি পুলিশকে জানানো হয়।");
    for (clips, expected) in [
        (["4507-16021-0012", "bn-070a2946a9"], format!("{en} {bn}")),
        (["bn-070a2946a9", "4507-16021-0012"], format!("{bn} {en}")),
    ] {
        for volume in [1.0, 0.003] {
            let mut dictation = detector.dictate(&engines, &no_words).unwrap();
            for clip in clips {
                let mut samples = clip_samples(clip);
                samples.extend([0.0; 8_000]);
                for chunk in samples.chunks(1600) {
                    dictation.push(&chunk.iter().map(|s| s * volume).collect::<Vec<_>>()).unwrap();
                }
            }
            assert_eq!(dictation.finish().unwrap().2.clean, expected, "{clips:?} at {volume}");
        }
    }

    // A long silence is cut short, and nothing around it is lost.
    let mut dictation = detector.dictate(&engines, &no_words).unwrap();
    let samples = [
        clip_samples("4507-16021-0012"),
        vec![0.0; 25 * 16_000],
        clip_samples("bn-070a2946a9"),
    ]
    .concat();
    for chunk in samples.chunks(1600) {
        dictation.push(chunk).unwrap();
    }
    assert_eq!(dictation.finish().unwrap().2.clean, format!("{en} {bn}"));
}

fn no_words(_: &str) -> Vec<String> {
    Vec::new()
}

fn clip_samples(clip: &str) -> Vec<f32> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../tests/audio/{clip}.wav"));
    let bytes = std::fs::read(path).unwrap();
    let (samples, _) = bytes[44..].as_chunks::<2>();
    samples.iter().map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.0).collect()
}

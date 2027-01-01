//! Developer tool: `yapadoo <file.wav> [--lang en] [--words "Name,Other name"]`

use std::path::PathBuf;
use yapadoo_core::{Engine, SAMPLE_RATE, languages};

fn main() {
    if let Err(error) = run() {
        eprintln!("yapadoo: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let (mut file, mut language, mut words) = (None, "en".to_string(), String::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--lang" => language = args.next().ok_or("--lang needs a value")?,
            "--words" => words = args.next().ok_or("--words needs a value")?,
            _ => file = Some(PathBuf::from(arg)),
        }
    }
    let file = file.ok_or("usage: yapadoo <file.wav> [--lang en] [--words \"Name,Other name\"]")?;
    let models = PathBuf::from(std::env::var("YAPADOO_MODELS").unwrap_or_else(|_| "models".into()));
    let pack = languages::language(&language)
        .ok_or_else(|| format!("unknown language: {language}"))?
        .pack;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    let engine = Engine::load(&models.join(format!("{pack}.tzf")), &models.join("silero_vad.onnx"), threads)
        .map_err(|e| format!("{e} (run scripts/get-models.sh {pack} first)"))?;

    let words = |_: &str| {
        words
            .split(',')
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(String::from)
            .collect()
    };
    let mut dictation = engine.dictate(&language, &words)?;
    for chunk in read_wav(&file)?.chunks(SAMPLE_RATE as usize / 10) {
        dictation.push(chunk);
    }
    println!("{}", dictation.finish().clean);
    Ok(())
}

fn read_wav(path: &std::path::Path) -> Result<Vec<f32>, String> {
    let mut wav = hound::WavReader::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let spec = wav.spec();
    if spec.channels != 1 || spec.sample_rate != SAMPLE_RATE || spec.bits_per_sample != 16 {
        return Err(format!("{}: needs to be mono, 16 kHz, 16-bit", path.display()));
    }
    wav.samples::<i16>()
        .map(|s| s.map(|s| f32::from(s) / 32768.0).map_err(|e| e.to_string()))
        .collect()
}

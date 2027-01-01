//! What the Android app calls. Two functions are enough: [`Yapadoo::call`] takes and returns JSON, and `push` takes audio.

mod app;
mod listener;
mod settings;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::OnceLock;

use jni::JNIEnv;
use jni::objects::{JClass, JFloatArray, JString};
use jni::sys::jstring;
use serde_json::{Value, json};

pub use app::Yapadoo;

static APP: OnceLock<Yapadoo> = OnceLock::new();

/// `{"ok": result}` or `{"error": text}`. The first call has to be "open", with the folder to keep everything in.
#[unsafe(no_mangle)]
extern "system" fn Java_app_yapadoo_Core_call(mut env: JNIEnv, _: JClass, method: JString, arguments: JString) -> jstring {
    let mut text = |string: &JString| env.get_string(string).map(String::from).map_err(|e| e.to_string());
    let result = text(&method).and_then(|method| {
        let arguments = serde_json::from_str(&text(&arguments)?).map_err(|e| e.to_string())?;
        catch_unwind(AssertUnwindSafe(|| run(&method, arguments))).unwrap_or_else(|_| Err("Something went wrong in Yapadoo".into()))
    });
    let answer = match result {
        Ok(value) => json!({ "ok": value }),
        Err(error) => json!({ "error": error }),
    };
    env.new_string(answer.to_string()).map_or(std::ptr::null_mut(), |s| s.into_raw())
}

fn run(method: &str, arguments: Value) -> Result<Value, String> {
    if method == "open" {
        let folder = arguments["folder"].as_str().ok_or("open needs a folder")?;
        APP.get_or_init(|| Yapadoo::open(folder.as_ref()));
        return Ok(Value::Null);
    }
    APP.get().ok_or("Yapadoo isn’t open yet")?.call(method, arguments)
}

/// The next piece of audio, mono at 16 kHz.
#[unsafe(no_mangle)]
extern "system" fn Java_app_yapadoo_Core_push(env: JNIEnv, _: JClass, samples: JFloatArray, length: i32) {
    let mut copy = vec![0.0; length.max(0) as usize];
    if let (Some(app), Ok(())) = (APP.get(), env.get_float_array_region(&samples, 0, &mut copy)) {
        app.push(copy);
    }
}

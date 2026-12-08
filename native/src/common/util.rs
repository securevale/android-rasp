#![allow(dead_code)]

use jni::objects::{JObject, JString};
use jni::JNIEnv;

pub fn throw_java(env: &mut JNIEnv, message: &str) {
    let _ = env.throw(format!("Securevale exception: {}", message));
}

pub fn ignore_error(env: &mut JNIEnv) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

pub fn ignore_error_with_default<V>(env: &mut JNIEnv, f: impl FnOnce() -> V) -> V {
    ignore_error(env);
    f()
}

pub fn jstring_to_option_string(env: &mut JNIEnv, obj: JObject) -> Option<String> {
    if obj.is_null() {
        return None;
    }

    let jstr = JString::from(obj);
    let result = match env.get_string(&jstr) {
        Ok(java_str) => Some(String::from(java_str)),
        Err(_) => None,
    };
    if result.is_none() {
        ignore_error(env);
    }
    result
}

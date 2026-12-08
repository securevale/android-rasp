use std::collections::HashMap;
use std::sync::Mutex;

use crate::common::util;
use jni::errors::Error;
use jni::objects::{JObject, JValue};
use jni::JNIEnv;
use once_cell::sync::Lazy;

/**
 * Helper class which purpose is to store properties that was accessed alongside with its access status.
 * @property failedViaReflection whether accessing property with reflections failed.
 * @property failedViaProcessOut whether accessing property with reading getprop process
 * output failed.
 */
#[allow(dead_code)]
struct PropertiesAccessStatus {
    tried_with_reflection: bool,
    tried_with_process_out: bool,
    value: Option<String>,
}

/**
 * Map of the property names and its accessing status(whether they were attempted to access already or not).
 */
static FAILED_ATTEMPTS_MAP: Lazy<Mutex<HashMap<String, PropertiesAccessStatus>>> =
    Lazy::new(|| {
        let map = HashMap::new();
        Mutex::new(map)
    });

pub fn get_prop(env: &mut JNIEnv, property_name: &String) -> String {
    if let Some(property) = FAILED_ATTEMPTS_MAP
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(property_name)
    {
        if property.tried_with_process_out && property.value.is_some() {
            return flatten_result(property.value.to_owned());
        } else if property.tried_with_process_out && property.value.is_none() {
            return "".to_string();
        }
    }

    let result = try_with_system_out(env, property_name);

    flatten_result(result)
}

fn flatten_result(result: Option<String>) -> String {
    result.unwrap_or_default()
}

fn try_with_system_out(env: &mut JNIEnv, property_name: &String) -> Option<String> {
    let result = try_with_system_out_inner(env, property_name);
    util::ignore_error(env);
    result
}

fn try_with_system_out_inner(env: &mut JNIEnv, property_name: &String) -> Option<String> {
    let runtime_clz = env.find_class("java/lang/Runtime").ok()?;

    let runtime_obj = JObject::try_from(
        env.call_static_method(runtime_clz, "getRuntime", "()Ljava/lang/Runtime;", &[])
            .ok()?,
    )
    .ok()?;
    if runtime_obj.is_null() {
        return None;
    }

    let cmd = env.new_string(format!("getprop {property_name}")).ok()?;
    let process_obj = JObject::try_from(
        env.call_method(
            runtime_obj,
            "exec",
            "(Ljava/lang/String;)Ljava/lang/Process;",
            &[JValue::Object(&JObject::from(cmd))],
        )
        .ok()?,
    )
    .ok()?;
    if process_obj.is_null() {
        return None;
    }

    let buff_reader_clz = env.find_class("java/io/BufferedReader").ok()?;
    let input_stream_reader_clz = env.find_class("java/io/InputStreamReader").ok()?;

    let input_stream_obj = JObject::try_from(
        env.call_method(
            &process_obj,
            "getInputStream",
            "()Ljava/io/InputStream;",
            &[],
        )
        .ok()?,
    )
    .ok()?;
    if input_stream_obj.is_null() {
        let _ = env.call_method(&process_obj, "destroy", "()V", &[]);
        return None;
    }

    let input_stream_reader_obj = env
        .new_object(
            &input_stream_reader_clz,
            "(Ljava/io/InputStream;)V",
            &[JValue::Object(&input_stream_obj)],
        )
        .ok()?;

    let reader = env
        .new_object(
            &buff_reader_clz,
            "(Ljava/io/Reader;)V",
            &[JValue::Object(&input_stream_reader_obj)],
        )
        .ok()?;

    let line = env
        .call_method(&reader, "readLine", "()Ljava/lang/String;", &[])
        .ok()?;
    let property = JObject::try_from(line).ok()?;
    let raw_value = util::jstring_to_option_string(env, property);

    let _ = env.call_method(&reader, "close", "()V", &[]);
    let _ = env.call_method(&process_obj, "destroy", "()V", &[]);

    let result = raw_value.filter(|s| !s.is_empty());

    update_attempts_map(property_name.clone(), true, false, &result);

    result
}

fn update_attempts_map(key: String, process: bool, reflection: bool, result: &Option<String>) {
    FAILED_ATTEMPTS_MAP
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(
            key,
            PropertiesAccessStatus {
                tried_with_reflection: reflection,
                tried_with_process_out: process,
                value: result.clone(),
            },
        );
}

pub fn get_system_service<'a>(
    env: &mut JNIEnv<'a>,
    context: JObject<'a>,
    service_name: &str,
) -> Result<JObject<'a>, Error> {
    if context.is_null() {
        return Ok(JObject::null());
    }

    let service_name_jstr = env.new_string(service_name)?;
    let system_service = env.call_method(
        context,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&JObject::from(service_name_jstr))],
    )?;
    JObject::try_from(system_service)
}

pub fn sensor_names<'a>(env: &mut JNIEnv<'a>, context: JObject<'a>) -> Vec<String> {
    let names = sensor_names_inner(env, context).unwrap_or_default();
    util::ignore_error(env);
    names
}

fn sensor_names_inner<'a>(env: &mut JNIEnv<'a>, context: JObject<'a>) -> Option<Vec<String>> {
    if context.is_null() {
        return Some(Vec::new());
    }

    let sensor_manager_obj = get_system_service(env, context, "sensor").ok()?;
    if sensor_manager_obj.is_null() {
        return Some(Vec::new());
    }

    let sensor_list_obj = JObject::try_from(
        env.call_method(
            &sensor_manager_obj,
            "getSensorList",
            "(I)Ljava/util/List;",
            &[JValue::Int(-1)],
        )
        .ok()?,
    )
    .ok()?;
    if sensor_list_obj.is_null() {
        return Some(Vec::new());
    }

    let sensor_list = env.get_list(&sensor_list_obj).ok()?;
    let mut iterator = sensor_list.iter(env).ok()?;
    let mut names = Vec::new();

    loop {
        enum Step {
            Next(Option<String>),
            Done,
        }

        let step = env.with_local_frame(16, |env| -> Result<Step, Error> {
            match iterator.next(env)? {
                Some(sensor) => {
                    if sensor.is_null() {
                        return Ok(Step::Next(None));
                    }
                    let name_val =
                        env.call_method(&sensor, "getName", "()Ljava/lang/String;", &[])?;
                    let name_obj = JObject::try_from(name_val)?;
                    Ok(Step::Next(util::jstring_to_option_string(env, name_obj)))
                }
                None => Ok(Step::Done),
            }
        });

        match step {
            Ok(Step::Next(Some(name))) => names.push(name),
            Ok(Step::Next(None)) => {}
            Ok(Step::Done) | Err(_) => break,
        }
    }

    Some(names)
}

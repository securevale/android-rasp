use jni::objects::{JClass, JObject};
use jni::sys::jboolean;
use jni::JNIEnv;

use crate::common::system;

fn is_suspicious_sensor_name(name: Option<&str>) -> bool {
    match name {
        Some(sensor_name) => sensor_name.to_lowercase().contains("goldfish"),
        None => false,
    }
}

// areSensorsFromEmulator
#[no_mangle]
pub unsafe extern "C" fn Java_com_securevale_rasp_android_emulator_checks_SensorChecks_g<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass,
    context: JObject<'a>,
) -> jboolean {
    let suspicious = system::sensor_names(&mut env, context)
        .into_iter()
        .any(|name| is_suspicious_sensor_name(Some(&name)));

    u8::from(suspicious)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_name_none_is_not_suspicious() {
        assert!(!is_suspicious_sensor_name(None));
    }

    #[test]
    fn sensor_name_goldfish_is_suspicious() {
        assert!(is_suspicious_sensor_name(Some("Goldfish 3-axis Accelerometer")));
    }

    #[test]
    fn sensor_name_real_hardware_is_not_suspicious() {
        assert!(!is_suspicious_sensor_name(Some("LSM6DSO Accelerometer")));
    }
}

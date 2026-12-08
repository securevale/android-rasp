use jni::objects::{JClass, JObject, JString};
use jni::sys::jboolean;
use jni::JNIEnv;

use crate::common::{system, util};

fn is_suspicious_radio_version(radio_version: Option<&str>) -> bool {
    match radio_version {
        Some(version) => version.is_empty() || version.trim() == "1.0.0.0",
        None => false,
    }
}

fn is_suspicious_operator_name(operator_name: Option<&str>) -> bool {
    match operator_name {
        Some(name) => name.to_lowercase() == "android",
        None => false,
    }
}

fn jstring_to_option_string(env: &mut JNIEnv, obj: JObject) -> Option<String> {
    if obj.is_null() {
        return None;
    }

    let jstr = JString::from(obj);
    let result = match env.get_string(&jstr) {
        Ok(java_str) => java_str.to_str().ok().map(str::to_owned),
        Err(_) => None,
    };
    if result.is_none() {
        util::ignore_error(env);
    }
    result
}

// isRadioVersionSuspicious
#[no_mangle]
pub unsafe extern "C" fn Java_com_securevale_rasp_android_emulator_checks_DeviceChecks_u(
    mut env: JNIEnv,
    _class: JClass,
) -> jboolean {
    let Ok(build_clazz) = env.find_class("android/os/Build") else {
        return util::ignore_error_with_default(&mut env, || u8::from(false));
    };

    let Ok(radio_value) =
        env.call_static_method(build_clazz, "getRadioVersion", "()Ljava/lang/String;", &[])
    else {
        return util::ignore_error_with_default(&mut env, || u8::from(false));
    };

    let Ok(radio_obj) = JObject::try_from(radio_value) else {
        return util::ignore_error_with_default(&mut env, || u8::from(false));
    };

    let radio_version = jstring_to_option_string(&mut env, radio_obj);
    u8::from(is_suspicious_radio_version(radio_version.as_deref()))
}

// isOperatorNameAndroid
#[no_mangle]
pub unsafe extern "C" fn Java_com_securevale_rasp_android_emulator_checks_DeviceChecks_c<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass,
    context: JObject<'a>,
) -> jboolean {
    if context.is_null() {
        return u8::from(false);
    }

    let Ok(telephony_manager_obj) = system::get_system_service(&mut env, context, "phone") else {
        return util::ignore_error_with_default(&mut env, || u8::from(false));
    };

    if telephony_manager_obj.is_null() {
        return u8::from(false);
    }

    let Ok(operator_value) = env.call_method(
        telephony_manager_obj,
        "getNetworkOperatorName",
        "()Ljava/lang/String;",
        &[],
    ) else {
        return util::ignore_error_with_default(&mut env, || u8::from(false));
    };

    let Ok(operator_obj) = JObject::try_from(operator_value) else {
        return util::ignore_error_with_default(&mut env, || u8::from(false));
    };

    let operator_name = jstring_to_option_string(&mut env, operator_obj);
    u8::from(is_suspicious_operator_name(operator_name.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_version_none_is_not_suspicious() {
        assert!(!is_suspicious_radio_version(None));
    }

    #[test]
    fn radio_version_empty_is_suspicious() {
        assert!(is_suspicious_radio_version(Some("")));
    }

    #[test]
    fn radio_version_emulator_default_is_suspicious() {
        assert!(is_suspicious_radio_version(Some("1.0.0.0")));
        assert!(is_suspicious_radio_version(Some(" 1.0.0.0 \n")));
    }

    #[test]
    fn radio_version_physical_baseband_is_not_suspicious() {
        assert!(!is_suspicious_radio_version(Some("A135FXXU5DXA1")));
        assert!(!is_suspicious_radio_version(Some("unknown")));
    }

    #[test]
    fn operator_name_none_is_not_suspicious() {
        assert!(!is_suspicious_operator_name(None));
    }

    #[test]
    fn operator_name_android_case_insensitive_is_suspicious() {
        assert!(is_suspicious_operator_name(Some("Android")));
        assert!(is_suspicious_operator_name(Some("android")));
    }

    #[test]
    fn operator_name_real_carrier_is_not_suspicious() {
        assert!(!is_suspicious_operator_name(Some("Telkomsel")));
        assert!(!is_suspicious_operator_name(Some("")));
    }
}

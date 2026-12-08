#![allow(non_snake_case)]

use jni::objects::{JClass, JObject};
use jni::sys::jstring;
use jni::JNIEnv;

use crate::common::build::get_build_config_value;
use crate::common::property::emulator_properties_found;
use crate::{common::build, common::files, common::system, common::util};

// TODO add info about root
#[no_mangle]
pub unsafe extern "C" fn Java_com_securevale_rasp_android_util_DeviceInfoKt_deviceInfo(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let result = format!(
        "
         Bootloader: {}
         Device: {}
         Model: {}
         Product: {}
         Manufacturer: {}
         Brand: {}
         Board: {}
         Hardware: {}
         Host: {}
         Fingerprint: {}
         Tags: {}",
        get_build_config_value(&mut env, build::BOOTLOADER),
        get_build_config_value(&mut env, build::DEVICE),
        get_build_config_value(&mut env, build::MODEL),
        get_build_config_value(&mut env, build::PRODUCT),
        get_build_config_value(&mut env, build::MANUFACTURER),
        get_build_config_value(&mut env, build::BRAND),
        get_build_config_value(&mut env, build::BOARD),
        get_build_config_value(&mut env, build::HARDWARE),
        get_build_config_value(&mut env, build::HOST),
        get_build_config_value(&mut env, build::FINGERPRINT),
        get_build_config_value(&mut env, build::TAGS)
    );

    env.new_string(result)
        .expect("Unable to collect device info.")
        .into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_securevale_rasp_android_util_DeviceInfoKt_extendedDeviceInfo(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let result = format!(
        "
         Nox files: {}
         Andy files: {}
         Blue files: {}
         X86 files: {}
         Emulator files: {}
         Genymotion files: {}
         Emulator Pipes: {}
         Qemu Property ro.kernel.qemu: {}
         Qemu Properties found: {}
        ",
        files::has_nox_files(),
        files::has_andy_files(),
        files::has_bluestack_files(),
        files::has_x86_files(),
        files::has_emu_files(),
        files::has_genymotion_files(),
        files::has_pipes(),
        system::get_prop(&mut env, &"ro.kernel.qemu".to_string()) == "1",
        emulator_properties_found(&mut env),
    );

    env.new_string(result)
        .expect("Unable to collect device info.")
        .into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_securevale_rasp_android_util_DeviceInfoKt_sensorInfo<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass,
    context: JObject<'a>,
) -> jstring {
    let mut result = String::new();
    for name in system::sensor_names(&mut env, context) {
        result.push('\n');
        result.push_str(&name);
    }

    match env.new_string(result) {
        Ok(jstr) => jstr.into_raw(),
        Err(_) => {
            util::ignore_error(&mut env);
            JObject::null().into_raw()
        }
    }
}

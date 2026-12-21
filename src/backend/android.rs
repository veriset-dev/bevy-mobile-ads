//! Android arka ucu: `android/` modülündeki `org.veriset.ads.VerisetAds` Java sınıfını JNI ile çağırır.
//!
//! Sınıf Activity'nin sınıf yükleyicisinden bulunur (yerel iş parçacıkları yalnız sistem yükleyicisini görür) ve
//! `nativeOnEvent` çalışma anında kaydedilir; böylece GameActivity ve NativeActivity ile aynı şekilde çalışır.
//! Bütün SDK çağrıları Java tarafında UI iş parçacığına aktarılır.

use std::ffi::c_void;

use jni::objects::{GlobalRef, JClass, JObject, JString, JValue};
use jni::sys::{jint, jlong};
use jni::{JNIEnv, JavaVM, NativeMethod};

use super::{emit, Backend, InitOptions, Raw};
use crate::config::{AdFormat, BannerPosition, BannerSize};

const CLASS: &str = "org.veriset.ads.VerisetAds";

/// (JavaVM*, Activity jobject) — `set_activity` ile verilir. android-activity 0.6 `ndk-context`'e Activity değil
/// Application koyar; reklamlar Activity ister.
/// Geri tuşuyla çıkıp yeniden açınca süreç yaşar, Activity yenilenir: değer değiştirilebilir olmalı.
static ACTIVITY: std::sync::Mutex<Option<(usize, usize)>> = std::sync::Mutex::new(None);

/// Reklamların bağlanacağı Activity. Bevy eklentisi kendisi çağırır; motorsuz kullanımda `AdsCore::new`'den önce:
/// `bevy_mobile_ads::android::set_activity(app.vm_as_ptr(), app.activity_as_ptr())` (android-activity `AndroidApp`).
pub fn set_activity(vm: *mut c_void, activity: *mut c_void) {
    *ACTIVITY.lock().unwrap_or_else(|e| e.into_inner()) = Some((vm as usize, activity as usize));
}

pub(crate) struct Android { vm: JavaVM, class: GlobalRef, activity: GlobalRef }

impl Android {
    pub(crate) fn new() -> Result<Self, String> {
        let (vm_ptr, act_ptr) = match *ACTIVITY.lock().unwrap_or_else(|e| e.into_inner()) {
            Some((v, a)) => (v as *mut c_void, a as *mut c_void),
            None => { let c = ndk_context::android_context(); (c.vm(), c.context()) }
        };
        // SAFETY: android-activity süreç VM'sini ve Activity'nin (ya da Application'ın) global referansını verir.
        let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) }.map_err(|e| e.to_string())?;
        let activity = unsafe { JObject::from_raw(act_ptr.cast()) };
        let mut env = vm.attach_current_thread_permanently().map_err(|e| e.to_string())?;
        if !env.is_instance_of(&activity, "android/app/Activity").unwrap_or(false) {
            clear(&mut env);
            return Err("bağlam bir Activity değil: AdsCore::new'den önce bevy_mobile_ads::android::set_activity(..) çağırın".into());
        }
        let r = (|| -> jni::errors::Result<(GlobalRef, GlobalRef)> {
            let loader = env.call_method(&activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
            let name = env.new_string(CLASS)?;
            let class = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])?.l()?;
            let class = JClass::from(class);
            env.register_native_methods(&class, &[NativeMethod {
                name: "nativeOnEvent".into(),
                sig: "(IIIJLjava/lang/String;Ljava/lang/String;)V".into(),
                fn_ptr: native_on_event as *mut c_void,
            }])?;
            Ok((env.new_global_ref(class)?, env.new_global_ref(&activity)?))
        })();
        let (class, activity) = r.map_err(|e| { clear(&mut env); format!("{CLASS} yüklenemedi; android/ modülü Gradle derlemesinde mi? ({e})") })?;
        Ok(Self { vm, class, activity })
    }

    fn call(&self, what: &str, f: impl FnOnce(&mut JNIEnv, &JClass, &JObject) -> jni::errors::Result<()>) {
        let Ok(mut env) = self.vm.attach_current_thread_permanently() else { return };
        let class: &JClass = self.class.as_obj().into();
        if let Err(e) = f(&mut env, class, self.activity.as_obj()) {
            clear(&mut env);
            log::error!("bevy_mobile_ads: {what} başarısız: {e}");
        }
    }
}

fn clear(env: &mut JNIEnv) {
    if env.exception_check().unwrap_or(false) { let _ = env.exception_describe(); let _ = env.exception_clear(); }
}

impl Backend for Android {
    fn init(&self, o: &InitOptions) {
        let ids = o.test_device_ids.join(",");
        self.call("init", |env, c, act| {
            let ids = env.new_string(&ids)?;
            let rating = env.new_string(o.max_rating)?;
            env.call_static_method(c, "init", "(Landroid/app/Activity;Ljava/lang/String;IZZIILjava/lang/String;)V", &[
                JValue::Object(act), JValue::Object(&ids), JValue::Int(o.debug_geography),
                JValue::Bool(o.force_consent_testing as u8), JValue::Bool(o.under_age_of_consent as u8), JValue::Int(o.child_directed),
                JValue::Int(o.age_treatment), JValue::Object(&rating),
            ])?;
            Ok(())
        });
    }
    fn load(&self, slot: i32, format: AdFormat, unit: &str, position: BannerPosition, size: BannerSize) {
        self.call("load", |env, c, _| {
            let unit = env.new_string(unit)?;
            env.call_static_method(c, "load", "(IILjava/lang/String;II)V", &[
                JValue::Int(slot), JValue::Int(format as i32), JValue::Object(&unit), JValue::Int(position as i32), JValue::Int(size as i32),
            ])?;
            Ok(())
        });
    }
    fn show(&self, slot: i32) { self.call("show", |env, c, _| { env.call_static_method(c, "show", "(I)V", &[JValue::Int(slot)])?; Ok(()) }); }
    fn hide(&self, slot: i32) { self.call("hide", |env, c, _| { env.call_static_method(c, "hide", "(I)V", &[JValue::Int(slot)])?; Ok(()) }); }
    fn show_privacy_options(&self) {
        self.call("showPrivacyOptions", |env, c, _| { env.call_static_method(c, "showPrivacyOptions", "()V", &[])?; Ok(()) });
    }
    fn set_muted(&self, muted: bool) {
        self.call("setAppMuted", |env, c, _| { env.call_static_method(c, "setAppMuted", "(Z)V", &[JValue::Bool(muted as u8)])?; Ok(()) });
    }
    fn set_volume(&self, volume: f32) {
        self.call("setAppVolume", |env, c, _| { env.call_static_method(c, "setAppVolume", "(F)V", &[JValue::Float(volume)])?; Ok(()) });
    }
    fn set_ssv(&self, user_id: &str, custom_data: &str) {
        self.call("setServerSideVerification", |env, c, _| {
            let (u, d) = (env.new_string(user_id)?, env.new_string(custom_data)?);
            env.call_static_method(c, "setServerSideVerification", "(Ljava/lang/String;Ljava/lang/String;)V", &[JValue::Object(&u), JValue::Object(&d)])?;
            Ok(())
        });
    }
    fn open_ad_inspector(&self) {
        self.call("openAdInspector", |env, c, _| { env.call_static_method(c, "openAdInspector", "()V", &[])?; Ok(()) });
    }
    fn open_debug_menu(&self, unit: &str) {
        self.call("openDebugMenu", |env, c, _| {
            let u = env.new_string(unit)?;
            env.call_static_method(c, "openDebugMenu", "(Ljava/lang/String;)V", &[JValue::Object(&u)])?;
            Ok(())
        });
    }
    fn reset_consent(&self) {
        self.call("resetConsent", |env, c, _| { env.call_static_method(c, "resetConsent", "()V", &[])?; Ok(()) });
    }
}

fn opt(env: &mut JNIEnv, s: &JString) -> Option<String> {
    if s.is_null() { return None; }
    env.get_string(s).ok().map(Into::into)
}

extern "system" fn native_on_event(mut env: JNIEnv, _: JClass, kind: jint, slot: jint, code: jint, value: jlong, a: JString, b: JString) {
    let a = opt(&mut env, &a);
    let b = opt(&mut env, &b);
    emit(Raw { kind, slot, code, value, a, b });
}

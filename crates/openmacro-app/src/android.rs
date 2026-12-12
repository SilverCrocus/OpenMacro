//! Android platform calls over JNI, shared by the updater and export.

use std::sync::Mutex;
use std::sync::mpsc::{self, TryRecvError};
use std::time::Duration;

use jni::objects::{GlobalRef, JClass, JObject, JValue, WeakRef};
use jni::{JNIEnv, JavaVM};
use once_cell::sync::OnceCell;

// Tao 0.35 no longer initialises ndk-context for Dioxus. An Application
// lives for the whole process. Activities can be recreated at any time.
static APPLICATION: OnceCell<GlobalRef> = OnceCell::new();
static ACTIVITY: Mutex<Option<WeakRef>> = Mutex::new(None);

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_dioxus_main_MainActivity_bindContext(
    env: JNIEnv,
    activity: JObject,
    application: JObject,
) {
    *ACTIVITY.lock().unwrap() = env.new_weak_ref(activity).ok().flatten();
    APPLICATION.get_or_init(|| {
        let app = env
            .new_global_ref(application)
            .expect("Android application");
        let vm = env.get_java_vm().expect("Android JVM");
        // SAFETY: before starting Dioxus, once per process. APPLICATION
        // owns the global reference and the VM lives until process exit.
        unsafe {
            ndk_context::initialize_android_context(
                vm.get_java_vm_pointer().cast(),
                app.as_obj().as_raw().cast(),
            )
        }
        app
    });
}

/// The process lifecycle starts Rust on a worker before Wry finishes
/// registering the first activity. Wait here, never on the Java UI thread.
pub fn wait_for_activity() {
    APPLICATION.wait();
}

/// Runs `f` with the JNI environment and the activity, freeing local
/// references afterwards. Java exceptions become `None`.
pub fn with_activity<T>(
    f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>,
) -> Option<T> {
    let ctx = ndk_context::android_context();
    // SAFETY: bindContext stores a process-lifetime JavaVM pointer.
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let reference = ACTIVITY.lock().ok()?.clone()?;
    let result = env.with_local_frame(32, |env| {
        let Some(activity) = reference.upgrade_local(env)? else {
            return Ok(None);
        };
        f(env, &activity).map(Some)
    });
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
        return None;
    }
    result.ok().flatten()
}

/// One of the app's own classes (from android/MainActivity.kt), through
/// the app's class loader: JNI's own lookup only sees system classes from
/// threads Rust started.
pub fn app_class<'a>(
    env: &mut JNIEnv<'a>,
    activity: &JObject,
    name: &str,
) -> jni::errors::Result<JClass<'a>> {
    let loader = env
        .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;
    let name = env.new_string(name)?;
    let class = env
        .call_method(
            &loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&name)],
        )?
        .l()?;
    Ok(JClass::from(class))
}

/// Runs blocking `f` on a thread of its own and waits for it without
/// blocking the UI. `None` if it panicked.
pub async fn off_thread<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    loop {
        match rx.try_recv() {
            Ok(value) => return Some(value),
            Err(TryRecvError::Empty) => tokio::time::sleep(Duration::from_millis(50)).await,
            Err(TryRecvError::Disconnected) => return None,
        }
    }
}

/// The device's API level (`Build.VERSION.SDK_INT`).
pub fn sdk_version() -> Option<i32> {
    with_activity(|env, _| {
        env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()
    })
}

/// Writes a file to the shared Downloads folder, in `folder`, through
/// MediaStore. Needs Android 10 (API 29) or later and no permission. If a
/// file with that name exists, Android picks a new name.
pub fn save_to_downloads(name: &str, mime: &str, folder: &str, bytes: &[u8]) -> Option<()> {
    let relative_path = format!("Download/{folder}");
    let saved = with_activity(|env, activity| {
        let resolver = env
            .call_method(
                activity,
                "getContentResolver",
                "()Landroid/content/ContentResolver;",
                &[],
            )?
            .l()?;
        let values = env.new_object("android/content/ContentValues", "()V", &[])?;
        for (key, value) in [
            ("_display_name", name),
            ("mime_type", mime),
            ("relative_path", relative_path.as_str()),
        ] {
            let key = env.new_string(key)?;
            let value = env.new_string(value)?;
            env.call_method(
                &values,
                "put",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[JValue::Object(&key), JValue::Object(&value)],
            )?;
        }
        let downloads = env
            .get_static_field(
                "android/provider/MediaStore$Downloads",
                "EXTERNAL_CONTENT_URI",
                "Landroid/net/Uri;",
            )?
            .l()?;
        let uri = env
            .call_method(
                &resolver,
                "insert",
                "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;",
                &[JValue::Object(&downloads), JValue::Object(&values)],
            )?
            .l()?;
        if uri.is_null() {
            return Ok(false);
        }
        let stream = env
            .call_method(
                &resolver,
                "openOutputStream",
                "(Landroid/net/Uri;)Ljava/io/OutputStream;",
                &[JValue::Object(&uri)],
            )?
            .l()?;
        if stream.is_null() {
            return Ok(false);
        }
        let array = env.byte_array_from_slice(bytes)?;
        env.call_method(&stream, "write", "([B)V", &[JValue::Object(&array)])?;
        env.call_method(&stream, "close", "()V", &[])?;
        Ok(true)
    })?;
    saved.then_some(())
}

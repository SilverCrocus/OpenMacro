# Dioxus/Wry and OpenMacro use JNI lookups by class and method name. This
# small package contains the native WebView glue, Health Connect and HTTP
# bridges and touch feedback. Keep it intact when R8 shrinks dependencies.
-keep class dev.dioxus.main.** { *; }

# UniFFI + JNA R8 Full-Mode preservation rules
-keep class uniffi.notoplus_mobile_ffi.** { *; }
-keep class * implements uniffi.notoplus_mobile_ffi.AndroidSecretBridge { *; }
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.Library { *; }
-keep class * implements com.sun.jna.Callback { *; }
-keepclassmembers class * extends com.sun.jna.Structure {
    public <fields>;
    public <init>(...);
}
-keepattributes *Annotation*,InnerClasses,EnclosingMethod,Signature
-dontwarn java.awt.**

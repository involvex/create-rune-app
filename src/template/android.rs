use super::ProjectCtx;

pub fn android_manifest(ctx: &ProjectCtx<'_>) -> String {
    let package = &ctx.opts.identifier;
    let label = &ctx.title;
    let lib = &ctx.lib_stem;
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{package}"
    android:versionCode="1"
    android:versionName="0.1.0">

    <uses-sdk
        android:minSdkVersion="26"
        android:targetSdkVersion="35" />

    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />

    <application
        android:label="{label}"
        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher_round"
        android:theme="@android:style/Theme.DeviceDefault.NoActionBar"
        android:hasCode="true">
        <uses-library
            android:name="androidx.window.extensions"
            android:required="false" />
        <activity
            android:name="dev.rune.RuneActivity"
            android:exported="true"
            android:launchMode="singleTask"
            android:hardwareAccelerated="false"
            android:windowSoftInputMode="adjustNothing"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|uiMode|keyboard|keyboardHidden|navigation|density|fontScale|locale|layoutDirection">
            <meta-data
                android:name="dev.rune.lib_name"
                android:value="{lib}" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
        <provider
            android:name="dev.rune.RuneClipboardProvider"
            android:authorities="{package}.rune.clipboard"
            android:exported="false"
            android:grantUriPermissions="true" />
        <provider
            android:name="dev.rune.RuneShareProvider"
            android:authorities="{package}.rune.share"
            android:exported="false"
            android:grantUriPermissions="true" />
    </application>
</manifest>
"#
    )
}

/// Relative paths under `mobile/android/res/` and their contents (adaptive XML icons).
pub fn android_res_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("values/colors.xml", COLORS_XML),
        ("drawable/ic_launcher_foreground.xml", FOREGROUND_XML),
        ("mipmap-anydpi-v26/ic_launcher.xml", ADAPTIVE_ICON_XML),
        ("mipmap-anydpi-v26/ic_launcher_round.xml", ADAPTIVE_ICON_XML),
    ]
}

const COLORS_XML: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="ic_launcher_background">#000000</color>
    <color name="ic_launcher_foreground">#39D353</color>
</resources>
"##;

const FOREGROUND_XML: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp"
    android:height="108dp"
    android:viewportWidth="108"
    android:viewportHeight="108">
    <!-- Simple prompt caret '>' in the adaptive safe zone -->
    <path
        android:fillColor="#39D353"
        android:pathData="M34,28 L74,54 L34,80 L34,68 L58,54 L34,40 Z" />
</vector>
"##;

const ADAPTIVE_ICON_XML: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
</adaptive-icon>
"##;

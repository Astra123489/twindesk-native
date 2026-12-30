# TwinDesk Companion (Android)

Small Java app that pairs with the computer's TLS phone hub (`native/src/net/phone_hub.rs`):

- **MainActivity** – computer address (`ip:47830`) + 6-digit pairing code, status line, permission shortcuts. Can also be launched from adb:
  `adb shell am start -n dev.twindesk.companion/.MainActivity --es host 192.168.1.20:47830 --es code 123456`
- **HubService** – foreground service holding the TLS connection (pair with the code, then reconnect with the saved token), receives `sms` requests and hands them to Android's `SmsManager`, answers `sms_result`.
- **NotifListener** – NotificationListenerService forwarding posted notifications as `notif` lines (needs notification access; on MIUI also allow autostart).

Build without Gradle (needs the Android SDK build-tools + platform and a JDK):

    python companion/android/build.py   # -> companion/android/TwinDeskCompanion.apk

Install: `adb install -r companion/android/TwinDeskCompanion.apk`, turn the Phone hub on in the computer's Android overview page, create a pairing code and enter it in the app.

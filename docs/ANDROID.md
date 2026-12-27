# AirFrameXR Android 2.2.0

The Quest and PICO builds share Rust sources. The PICO Cargo package points at the same library entry point as Quest.
Its manifest selects the PICO application ID, launcher and VR metadata. Cargo features select the Space Pro display name
and visor artwork. Keep each packaging command separate so Cargo cannot unify the two feature sets.

## Build and verify

Use the [Android toolchain in the README](../README.md#build) and Python 3.11 or newer for verification.
Run these commands at the repository root after preparing the Android dependencies.

```sh
cargo xtask build-client --release --headset quest
cargo xtask build-client --release --headset pico
python3 alvr/xtask/verify_android.py quest build/alvr_client_android/alvr_client_android.apk
python3 alvr/xtask/verify_android.py pico build/alvr_client_android/alvr_client_pico.apk
```

Omitting the selector still builds Quest. The verifier checks both version declarations, Android signature, application ID,
launch activity, runtime discovery, vendor metadata, ARM64 loader and the exact lobby pixels inside the native library.
Set `EXPECTED_CERT_SHA256` to the signing certificate digest to also enforce its identity.

A local release-mode build uses a development key unless a release keystore is supplied. A differently signed build
cannot update a store or GitHub release in place. Preserve your existing installation and pairing by using a matching
signed update. The PICO application ID is `airframexr.client.pico`.

## PICO Space Pro first run

With developer mode enabled and USB debugging authorized, install the PICO build and launch it from the headset.

```sh
adb install -r build/alvr_client_android/alvr_client_pico.apk
adb shell am start -n airframexr.client.pico/android.app.NativeActivity
```

1. Verify that a stereo panel shows a dark visor, the headset ID and IP. Turn and lean to verify world tracking.
2. Start **Find headset** on the PC and select that ID. Automatic pairing and connection do not require a controller click.
3. Try the PICO trigger with each hand. Check aim, grip, buttons, thumbsticks and vibration in a game. The client suggests
   PICO 4S, PICO 4 and Touch profiles and logs the active profile. It sends standard Touch-compatible actions to the streamer.
4. For Xbox gameplay pair the gamepad with the PC. For local panel testing, pair a gamepad with the PICO instead.
   D-pad down/right selects the next enabled button, up/left selects the previous one, A activates and B returns.
   These Android inputs depend on the OS delivering events to the app and are consumed only in the lobby.
5. Start with HEVC Main10 and passthrough disabled. Check the two eyes, black levels, audio, head motion, height and recentering.
   Increase resolution gradually and compare frame repeats and decode timing. Reconnect after headset sleep.
6. Enable the streamer's **HMD** logging and reconnect to check the 10-second timing windows. The existing streamer
   keys the Android performance schema on the legacy label `quest`. A PICO session can show this label in timing
   lines while identifying itself as PICO Space Pro in the handshake.

For the first launch, record Android logs and inspect the OpenXR extension list, suggested and active bindings, display
rate, swapchain and decoder messages. The renderer requires `XR_KHR_vulkan_enable2`, `XR_KHR_convert_timespec_time`,
Vulkan 1.1, Android hardware-buffer import and sampler YCbCr conversion. Missing optional passthrough leaves opaque video.
PICO does not advertise AV1 in this first build. PICO controller calibration, latency, chroma key and sustained high-resolution
decoding require hardware checks. A missing floor space falls back to LOCAL with a nominal eye height of 1.6 m.

```sh
adb logcat -d | grep -Ei 'AirFrameXR|OpenXR|Vulkan|MediaCodec|AHardwareBuffer|alvr_client'
```

## Reproduce the tests and panel

Run the tests separately. The [Quest UI guide](../QUEST_UI.md) explains the original panel and atlas.
The PICO atlas reuses its logo and icon rows and substitutes the original SVG visor illustration.

```sh
alvr/graphics/resources/bake_pico.sh
PANEL_PREVIEW=/tmp/quest.rgba cargo test --locked --lib -p alvr_client_openxr -p alvr_client_core -p alvr_graphics -p alvr_packets
PANEL_PREVIEW=/tmp/pico.rgba cargo test --locked --lib -p alvr_client_pico -p alvr_client_core -p alvr_graphics -p alvr_packets
ffmpeg -f rawvideo -pixel_format rgba -video_size 1024x1024 -i /tmp/pico.rgba -frames:v 1 -y PICO_UI_panel_preview.png
```

On Arch with libspa 0.8, bindgen can emit an opaque `spa_pod_builder` with no data or size fields. For Linux host
tests only, run the following before the test commands. This leaves the installed system header untouched.

```sh
mkdir -p build/test
sed '/^struct spa_pod_builder;$/d' /usr/include/spa-0.2/spa/pod/builder.h > build/test/builder.h
export BINDGEN_EXTRA_CLANG_ARGS="-std=gnu11 -include $PWD/build/test/builder.h"
```

Unset `BINDGEN_EXTRA_CLANG_ARGS` before building APKs.

## Release automation

The Android release workflow signs with the existing AirFrameXR certificate and verifies each artifact. A manual run
produces artifacts only. An `android-v<version>` tag builds both APKs and their SHA-256 files in a single prerelease.
The `quest-v<version>` and `pico-v<version>` tags select one device. Version tags must match both Cargo package versions.

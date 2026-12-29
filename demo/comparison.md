# ROM QA / Before & After

**Source:** synthetic → synthetic  
**Identity:** Vendor identity hints match; same physical unit is NOT proven.  
**Signal:** 1 feature advertisement loss(es); 1 inconclusive feature comparison(s); 1 manual regression(s); 1 manual fail(s); 16 pending manual test(s).

Feature advertisement is not evidence that hardware works. Manual PASS/FAIL is an explicit human attestation, not automatic certification.

## Device & firmware

| Property | Before | After | Delta |
| --- | --- | --- | --- |
| vendor-device | demo-board | demo-board | UNCHANGED |
| vendor-model | Demo Phone | Demo Phone | UNCHANGED |
| vendor-manufacturer | Example | Example | UNCHANGED |
| system-device | demo-board | generic-arm64 | CHANGED |
| system-model | unknown:not-collected | unknown:not-collected | INCONCLUSIVE |
| android-release | 14 | 15 | CHANGED |
| sdk | 34 | 35 | CHANGED |
| security-patch | unknown:not-collected | unknown:not-collected | INCONCLUSIVE |
| build-id | DEMO.001 | GSI.002 | CHANGED |
| build-incremental | unknown:not-collected | unknown:not-collected | INCONCLUSIVE |
| vendor-sdk | 34 | 34 | UNCHANGED |
| vendor-patch | 2025-01-05 | 2025-01-05 | UNCHANGED |
| abi | arm64-v8a,armeabi-v7a | arm64-v8a,armeabi-v7a | UNCHANGED |
| vndk | unknown:not-collected | unknown:not-collected | INCONCLUSIVE |
| treble | true | true | UNCHANGED |
| boot-completed | 1 | 1 | UNCHANGED |

## Advertised platform features

| Feature | Before | After | Delta |
| --- | --- | --- | --- |
| camera | ADVERTISED | ADVERTISED | UNCHANGED |
| front-camera | ADVERTISED | ADVERTISED | UNCHANGED |
| microphone | ADVERTISED | ADVERTISED | UNCHANGED |
| wifi | ADVERTISED | ADVERTISED | UNCHANGED |
| bluetooth | ADVERTISED | ADVERTISED | UNCHANGED |
| telephony | ADVERTISED | ADVERTISED | UNCHANGED |
| gps | ADVERTISED | unknown:timeout | INCONCLUSIVE |
| fingerprint | ADVERTISED | ADVERTISED | UNCHANGED |
| nfc | ADVERTISED | NOT ADVERTISED | ADVERTISEMENT LOST |
| accelerometer | ADVERTISED | ADVERTISED | UNCHANGED |
| gyroscope | ADVERTISED | ADVERTISED | UNCHANGED |
| proximity | ADVERTISED | ADVERTISED | UNCHANGED |
| usb-host | ADVERTISED | ADVERTISED | UNCHANGED |
| vulkan | ADVERTISED | ADVERTISED | UNCHANGED |

## Manual compatibility matrix

| Check | Before | After | Delta |
| --- | --- | --- | --- |
| boot-reboot | NOT TESTED | NOT TESTED | NOT VERIFIED |
| touch-display | NOT TESTED | NOT TESTED | NOT VERIFIED |
| wifi | PASS | PASS | UNCHANGED |
| bluetooth | NOT TESTED | NOT TESTED | NOT VERIFIED |
| mobile-data | NOT TESTED | NOT TESTED | NOT VERIFIED |
| calls-sms | NOT TESTED | NOT TESTED | NOT VERIFIED |
| camera-photo | PASS | NOT TESTED | RETEST REQUIRED |
| camera-video | NOT TESTED | NOT TESTED | NOT VERIFIED |
| microphone | NOT TESTED | NOT TESTED | NOT VERIFIED |
| speaker | PASS | NOT TESTED | RETEST REQUIRED |
| headphones | NOT TESTED | NOT TESTED | NOT VERIFIED |
| fingerprint | NOT TESTED | NOT TESTED | NOT VERIFIED |
| gps | NOT TESTED | NOT TESTED | NOT VERIFIED |
| nfc | NOT TESTED | NOT TESTED | NOT VERIFIED |
| sensors | NOT TESTED | NOT TESTED | NOT VERIFIED |
| charging | NOT TESTED | NOT TESTED | NOT VERIFIED |
| usb | NOT TESTED | NOT TESTED | NOT VERIFIED |
| vibration | PASS | FAIL | MANUAL REGRESSION |

Review before sharing: selected build metadata may identify a custom build. No compatibility guarantee.

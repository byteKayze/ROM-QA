#!/usr/bin/env python3
"""Synthetic local ADB simulator. Never invokes adb or touches hardware."""
import sys, os, time, subprocess, pathlib
args = sys.argv[1:]
if len(args) < 3 or args[0] != '-s' or args[1] != 'SYNTHETIC123':
    sys.exit(71)
args = args[2:]
mode = os.environ.get('ROMQA_FAKE_MODE','normal')
if args == ['get-state']:
    if mode=='offline': print('offline')
    elif mode=='unauthorized': print('unauthorized')
    else: print('device')
elif len(args)==3 and args[:2]==['shell','getprop']:
    vals = {
      'ro.product.vendor.device':'demo-board','ro.product.vendor.model':'Demo Phone',
      'ro.product.vendor.manufacturer':'Example','ro.product.device':'generic-arm64',
      'ro.product.model':'Android','ro.build.version.release':'15','ro.build.version.sdk':'35',
      'ro.build.version.security_patch':'2025-01-05','ro.build.id':'DEMO.001',
      'ro.build.version.incremental':'demo-123','ro.vendor.build.version.sdk':'34',
      'ro.vendor.build.security_patch':'2025-01-05','ro.product.cpu.abilist':'arm64-v8a,armeabi-v7a',
      'ro.vndk.version':'34','ro.treble.enabled':'true','sys.boot_completed':'1',
    }
    if args[2] not in vals: sys.exit(72)
    if args[2]=='ro.build.id' and mode=='unstable':
        counter=pathlib.Path(os.environ['ROMQA_FAKE_COUNTER'])
        if counter.exists(): print('DEMO.002');sys.exit()
        counter.write_text('seen')
    if args[2]=='ro.build.version.incremental':
        if mode=='leak': print('User-SYNTHETIC123'); print('private-stderr',file=sys.stderr);sys.exit()
        if mode=='control': print('test\x1b[31m');sys.exit()
        if mode=='timeout': time.sleep(4);print('late-result');sys.exit()
        if mode=='inherited-pipe': subprocess.Popen([sys.executable,'-c','import time;time.sleep(4)']);sys.exit()
        if mode=='error': print('private-stderr',file=sys.stderr);sys.exit(1)
        if mode=='huge': print('X'*100000);sys.exit()
        if mode=='huge-stderr': print('X'*10000,file=sys.stderr);sys.exit()
    print(vals[args[2]])
elif args == ['shell','pm','list','features']:
    if mode=='bad-feature': print('feature:android.hardware.camera.any=xxx');sys.exit()
    if mode=='empty-feature': sys.exit()
    if mode=='feature-error': sys.exit(1)
    print('feature:reqGlEsVersion=0x30002')
    for f in ('camera.any','camera.front','microphone','wifi','bluetooth','telephony','location.gps','fingerprint','nfc','sensor.accelerometer','sensor.gyroscope','sensor.proximity','usb.host','vulkan.level'):
        print('feature:android.hardware.'+f+('=1' if f=='vulkan.level' else ''))
else:
    sys.exit(73)

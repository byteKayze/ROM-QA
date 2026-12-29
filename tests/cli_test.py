#!/usr/bin/env python3
"""Real CLI subprocess acceptance, synthetic ADB only."""
import os, pathlib, subprocess, sys, tempfile, time
ROOT=pathlib.Path(__file__).resolve().parents[1]
BIN=pathlib.Path(sys.argv[1]).resolve() if len(sys.argv)>1 else ROOT/'target/release/romqa'
ADB=ROOT/'tests/fake-adb.py'
# A capture launches up to 23 Python helpers. Give each normal startup
# headroom on loaded CI workers; the slow fixtures still exceed this budget.
FAKE_PROBE_TIMEOUT_MS=1500
CAPTURE_TEST_BUDGET_S=40
passed=0
def check(v,name):
    global passed
    if not v: raise AssertionError(name)
    passed+=1;print('PASS',name)
def call(*args,mode='normal',expected=0):
    r=subprocess.run([str(BIN),*map(str,args)],env={**os.environ,'ROMQA_FAKE_MODE':mode},capture_output=True,timeout=CAPTURE_TEST_BUDGET_S,text=True)
    if r.returncode!=expected:raise AssertionError((args,r.returncode,expected,r.stdout,r.stderr))
    return r
with tempfile.TemporaryDirectory(prefix='romqa-cli-') as td:
    d=pathlib.Path(td)
    os.environ['ROMQA_FAKE_COUNTER']=str(d/'counter')
    check('ROM QA' in call('--help').stdout,'help')
    check('0.1.0' in call('--version').stdout,'version')
    check('camera-photo' in call('checks').stdout,'manual list')
    check('ADVERTISEMENT LOST' in call('demo').stdout,'demo regression')
    call('demo','--dir',d)
    before=d/'before.rqa'; after=d/'after.rqa'; report=d/'comparison.md'
    check(before.exists() and after.exists() and report.exists(),'demo exports')
    check('MANUAL REGRESSION' in report.read_text(),'demo matrix')
    check('NOT TESTED' in call('show',after).stdout,'manual defaults')
    check(call('compare',before,after,'--strict',expected=3).returncode==3,'strict signal')
    old=before.read_bytes();call('demo','--dir',d,expected=2)
    check(old==before.read_bytes(),'no overwrite')
    marked=d/'marked.rqa'
    call('mark',after,'--set','vibration=pass','--set','gps=not-applicable','--out',marked)
    check('manual/vibration\tpass' in marked.read_text() and 'manual/vibration\tfail' in after.read_text(),'mark copy')
    call('mark',after,'--set','vibration=pass','--set','vibration=fail','--out',d/'dup.rqa',expected=2)
    check(not (d/'dup.rqa').exists(),'reject duplicate mark')
    call('mark',after,'--set','imei=pass','--out',d/'bad.rqa',expected=2)
    check(not (d/'bad.rqa').exists(),'reject unknown manual')
    for name,raw in [('bad-schema',old.replace(b'ROMQA\t1',b'ROMQA\t2')),('bad-dup',old+b'manual/nfc\tpass\n'),('bad-control',old.replace(b'ok:demo-board',b'ok:demo\x1b[0m')),('bad-size',b'x'*65537),('bad-missing',b'ROMQA\t1\nsource\tadb\n')]:
        p=d/(name+'.rqa');p.write_bytes(raw);call('show',p,expected=2);check(True,name)
    mismatch=d/'other.rqa';mismatch.write_bytes(after.read_bytes().replace(b'ok:demo-board',b'ok:other-board'))
    rr=call('compare',before,mismatch,'--strict',expected=4)
    check('NON-COMPARABLE' in rr.stdout and 'MANUAL REGRESSION' not in rr.stdout,'strict mismatched hint and withheld claims')
    check(call('compare',before,before,'--strict',expected=5).returncode==5,'strict unknown not green')
    clear=ROOT/'tests/fixtures/all-clear.rqa'
    check(call('compare',clear,clear,'--strict').returncode==0,'strict all clear')
    mixed=ROOT/'tests/fixtures/mixed-source.rqa'
    rr=call('compare',before,mixed,'--strict',expected=5)
    check('NON-COMPARABLE' in rr.stdout and 'MANUAL REGRESSION' not in rr.stdout,'mixed provenance withheld')
    boot=d/'boot.rqa';boot.write_bytes(clear.read_bytes().replace(b'prop/boot-completed	ok:1',b'prop/boot-completed	ok:0'))
    check(call('compare',clear,boot,'--strict',expected=5).returncode==5,'strict boot evidence incomplete')
    link=d/'linked.rqa';link.symlink_to(before)
    call('show',link,expected=2);check(True,'input symlink rejected')
    fifo=d/'fifo.rqa';os.mkfifo(fifo)
    call('show',fifo,expected=2);check(True,'FIFO rejected without blocking')
    dest=d/'linked-out';dest.symlink_to(d/'missing-target')
    call('compare',before,after,'--out',dest,expected=2)
    check(not (d/'missing-target').exists(),'output dangling symlink rejected')
    def capture(name,mode='normal',timeout=FAKE_PROBE_TIMEOUT_MS,expected=0,serial='SYNTHETIC123'):
        p=d/(name+'.rqa')
        r=call('capture','--serial',serial,'--adb',ADB,'--timeout-ms',timeout,'--out',p,mode=mode,expected=expected)
        return p,r
    p,r=capture('live-fake')
    raw=p.read_text()
    check('source\tadb' in raw and 'prop/vendor-device\tok:demo-board' in raw,'capture fixed property')
    check('feature/vulkan\tpresent' in raw and 'manual/camera-photo\tnot-tested' in raw,'version feature & manual separation')
    check('SYNTHETIC123' not in raw and 'SYNTHETIC123' not in r.stdout,'serial not exported')
    p,r=capture('privacy','leak')
    check('unknown:redacted' in p.read_text() and 'private-stderr' not in p.read_text()+r.stdout+r.stderr,'raw stderr/serial redaction')
    for name,mode,reason in [('control','control','invalid'),('timeout','timeout','timeout'),('inherited-pipe','inherited-pipe','timeout'),('error','error','adb-error'),('huge','huge','too-large'),('huge-err','huge-stderr','too-large')]:
        start=time.monotonic();p,r=capture(name,mode)
        check('prop/build-incremental\tunknown:'+reason in p.read_text() and time.monotonic()-start<CAPTURE_TEST_BUDGET_S,name+' bounded')
    for name,mode,reason in [('feature-bad','bad-feature','invalid'),('feature-empty','empty-feature','empty'),('feature-error','feature-error','adb-error')]:
        p,r=capture(name,mode);check('feature/camera\tunknown:'+reason in p.read_text(),name)
    for name,mode in [('offline','offline'),('unauthorized','unauthorized')]:
        p,r=capture(name,mode,expected=2);check(not p.exists(),name+' no snapshot')
    p,r=capture('unstable',mode='unstable',expected=2)
    check(not p.exists(),'build changed during capture, no snapshot')
    p,r=capture('injection',expected=2,serial='x;echo leak')
    check(not p.exists(),'unsafe selector rejected')
    p,r=capture('other-serial',expected=2,serial='OTHER')
    check(not p.exists(),'explicit target validated by fake')
    call('capture','--adb',ADB,'--out',d/'missing.rqa',expected=2)
    check(not (d/'missing.rqa').exists(),'serial required')
    call('capture','--serial','SYNTHETIC123','--adb',ADB,'--timeout-ms','1','--out',d/'bad-time.rqa',expected=2)
    check(not (d/'bad-time.rqa').exists(),'timeout range')
print(f'{passed}/{passed} CLI checks passed')

#!/usr/bin/env python3
"""Bilingual offline wizard and review brief through actual processes.
Plain-mode suite runs on all hosts; POSIX PTY suite uses a real terminal.
"""
import errno
import os
import pathlib
import select
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
BIN = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv)>1 else ROOT/'target/release/romqa'
BEFORE = ROOT/'demo/before.rqa'
AFTER = ROOT/'demo/after.rqa'
passed = 0


def check(ok, name):
    global passed
    if not ok:
        raise AssertionError(name)
    passed += 1
    print('PASS', name)


def call(*args, commands=None, expected=0, env=None):
    r = subprocess.run([str(BIN), *map(str,args)], input=commands or "",
                       capture_output=True, timeout=10, encoding='utf-8',
                       env=env)
    if r.returncode != expected:
        raise AssertionError((args, r.returncode, expected, r.stdout, r.stderr))
    return r


def parse(path):
    return dict(line.split('\t',1) for line in path.read_text(encoding='utf-8').splitlines()[2:])


with tempfile.TemporaryDirectory(prefix='romqa-review-') as tmp:
    d = pathlib.Path(tmp)
    check('0.2.0' in call('--version').stdout, 'candidate version')
    check('Проверка прошивок Android' in call('--help','--lang','ru').stdout, 'Russian help')
    ru_checks = call('checks','--lang','ru').stdout
    en_checks = call('checks','--lang','en').stdout
    check(len(ru_checks.splitlines()) == 18 and 'Перезагрузите' in ru_checks and 'тактильную отдачу' in ru_checks, '18 RU check procedures')
    check(len(en_checks.splitlines()) == 18 and 'Check haptic feedback' in en_checks, '18 EN check procedures')
    check(call('checks','--lang','xx',expected=2).returncode == 2,'invalid language rejected')
    original = AFTER.read_bytes()
    target = d/'tested.rqa'
    # No PATH means no ADB invocation can occur; absolute executable still runs.
    env = {**os.environ,'PATH':str(d)}
    r = call('wizard',AFTER,'--out',target,'--lang','ru','--plain',
             commands='g 18\n1\ng 4\n2\nl\ns\nДа\n',env=env)
    check('Мастер ручных проверок' in r.stdout and 'Сохранить эти отметки' in r.stdout,'RU actual wizard')
    check('Новый снимок сохранён' in r.stdout and target.exists(),'explicit RU save')
    a, b = parse(AFTER), parse(target)
    check(b['manual/vibration']=='pass' and b['manual/bluetooth']=='fail', 'selected marks')
    check(all(a[k]==b[k] for k in a if k not in ['manual/vibration','manual/bluetooth']), 'other 46 fields unchanged')
    check(AFTER.read_bytes()==original and target.read_text(encoding='utf-8').startswith('ROMQA\t1\nsource\tsynthetic\n'),'v1 format + original unchanged')
    check(call('show',target).returncode==0,'old show reads new wizard snapshot')
    # Explicit non-TTY refusal, even if a save is supplied and valid.
    no_plain=d/'not-created.rqa'
    call('wizard',AFTER,'--out',no_plain,commands='1\ns\ny\n',expected=2)
    check(not no_plain.exists(),'redirected input requires --plain')
    for name, commands in [('cancel','1\nq\n'),('eof','1\ns\n'),('incomplete-confirm','s\ny'),('denied','s\nn\nq\n'),
        ('unknown','foo\nq\n'),('oversized','x'*8000+'\nq\n'),('control','\x1b[31m\nq\n')]:
        path=d/(name+'.rqa')
        rr=call('wizard',AFTER,'--out',path,'--plain',commands=commands,expected=6)
        check(not path.exists() and 'Cancelled' in rr.stdout, name+' no write')
    # Oversize line followed by valid commands must not accidentally apply the oversize text.
    recovered=d/'recovered.rqa'
    call('wizard',AFTER,'--out',recovered,'--plain',commands='1'+'x'*5000+'\ng 18\n5\ns\ny\n')
    check(parse(recovered)['manual/boot-reboot']==a['manual/boot-reboot'] and parse(recovered)['manual/vibration']=='not-applicable','oversize rejected and resumed')
    prior=target.read_bytes()
    call('wizard',AFTER,'--out',target,'--plain',commands='s\ny\n',expected=2)
    check(target.read_bytes()==prior,'wizard no overwrite')
    call('wizard',AFTER,'--out',AFTER,'--plain',commands='s\ny\n',expected=2)
    check(AFTER.read_bytes()==original,'wizard input cannot be output')
    call('wizard',AFTER,'--out',d/'odd.rqa','--plain','--plain',commands='s\ny\n',expected=2)
    check(not (d/'odd.rqa').exists(),'duplicate wizard flag rejected')
    # Existing manual statuses preserved unless explicitly changed.
    same=d/'same.rqa'
    call('wizard',AFTER,'--out',same,'--plain',commands='n\nb\ng 18\n?\nl\ns\ny\n')
    check(parse(same)==a,'navigation and no mark cannot attest')
    # Compact share format contains only known labels and aggregate counts.
    rr=call('brief',BEFORE,AFTER,'--lang','ru')
    check('СИНТЕТИЧЕСКИЕ' in rr.stdout and 'До: 4 / 0 / 0 / 14 / 0' in rr.stdout,'RU synthetic brief counts')
    check('После: 12 / 1 / 1 (14 возможностей)' in rr.stdout,'feature flags separated')
    check('Вибрация' in rr.stdout and 'NFC' in rr.stdout and 'не независимый QA' in rr.stdout,'manual and feature deltas separated')
    rr=call('brief',BEFORE,AFTER,'--lang','en')
    check('SYNTHETIC DATA' in rr.stdout and 'Advertisement lost: NFC' in rr.stdout,'EN brief')
    secret=d/'secret.rqa'
    secret.write_bytes(original.replace(b'ok:GSI.002',b'ok:PRIVATE_SECRET_012345'))
    brief=call('brief',BEFORE,secret,'--lang','ru').stdout
    check(not any(x in brief for x in ['PRIVATE_SECRET','demo-board','Demo Phone','secret.rqa','GSI.002']),'brief excludes actual arbitrary field values')
    foreign=d/'foreign.rqa'
    foreign.write_bytes(original.replace(b'ok:demo-board',b'ok:foreign-board'))
    brief=call('brief',BEFORE,foreign).stdout
    check('Comparison withheld' in brief and 'Manual pass → fail' not in brief and 'Advertisement lost' not in brief,'mismatched hints suppress deltas')
    mixed=ROOT/'tests/fixtures/mixed-source.rqa'
    brief=call('brief',BEFORE,mixed).stdout
    check('SYNTHETIC DATA' in brief and 'Comparison withheld' in brief,'mixed source never presented as real')
    out=d/'brief.txt'
    call('brief',BEFORE,AFTER,'--lang','ru','--out',out)
    first=out.read_bytes()
    check(first.decode('utf-8').startswith('ROM QA | Факты для обзора'),'UTF8 saved brief')
    call('brief',BEFORE,AFTER,'--out',out,expected=2)
    check(out.read_bytes()==first,'brief no overwrite')
    if os.name=='posix':
        link=d/'link'
        link.symlink_to(d/'missing')
        call('wizard',AFTER,'--out',link,'--plain',commands='s\ny\n',expected=2)
        call('brief',BEFORE,AFTER,'--out',link,expected=2)
        check(not (d/'missing').exists(),'both writing paths refuse dangling symlinks')
        import pty

        def terminal_case(path, actions, expected=0):
            master, slave = pty.openpty()
            proc=subprocess.Popen([str(BIN),'wizard',str(AFTER),'--out',str(path),'--lang','ru'],
                                  stdin=slave,stdout=slave,stderr=slave,close_fds=True)
            os.close(slave)
            received=bytearray()
            def wait_for(marker):
                marker=marker.encode('utf-8')
                end=time.monotonic()+5
                start=len(received)
                while marker not in received[start:]:
                    if time.monotonic()>=end:
                        raise AssertionError(('PTY wait',marker,received.decode('utf-8','replace')))
                    ready,_,_=select.select([master],[],[],0.1)
                    if ready:
                        try:
                            chunk=os.read(master,4096)
                        except OSError as e:
                            if e.errno==errno.EIO: break
                            raise
                        received.extend(chunk)
                if marker not in received[start:]:
                    raise AssertionError(('PTY marker missing',marker,received.decode('utf-8','replace')))
            try:
                for marker, action in actions:
                    wait_for(marker)
                    os.write(master, (action+'\n').encode('utf-8'))
                # Collect remaining terminal output until process exits.
                end=time.monotonic()+5
                while time.monotonic()<end:
                    ready,_,_=select.select([master],[],[],0.1)
                    if ready:
                        try: received.extend(os.read(master,4096))
                        except OSError as e:
                            if e.errno==errno.EIO: break
                            raise
                    if proc.poll() is not None and not ready: break
                assert proc.wait(timeout=5)==expected
                return received.decode('utf-8','replace')
            finally:
                os.close(master)
                if proc.poll() is None: proc.kill();proc.wait()
        path=d/'terminal.rqa'
        trace=terminal_case(path,[('> ','g 18'),('> ','2'),('> ','s'),('иначе нет] ','y')])
        check(path.exists() and parse(path)['manual/vibration']=='fail' and 'Новый снимок сохранён' in trace,'real PTY RU mark and save')
        cancel=d/'terminal-cancel.rqa'
        trace=terminal_case(cancel,[('> ','1'),('> ','q')],expected=6)
        check(not cancel.exists() and 'Отменено' in trace,'real PTY cancel')
print(f'{passed}/{passed} review checks passed (PTY only on POSIX)')

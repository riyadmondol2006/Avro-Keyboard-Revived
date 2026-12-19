"""IBus integration test client for Avro Keyboard Revived.

Run through tests/ibus/run.sh, which starts a private ibus-daemon on an
isolated D-Bus session (it never touches the desktop's real IBus).
"""
import os
import sys
import time

import gi
gi.require_version('IBus', '1.0')
from gi.repository import IBus, GLib  # noqa: E402

IBus.init()
bus = IBus.Bus()
assert bus.is_connected(), "cannot connect to the private ibus-daemon"
assert 'avro-keyboard-revived' in [e.get_name() for e in bus.list_engines()], "engine not registered"

events = []


def pump(ms=120):
    ctx = GLib.MainContext.default()
    end = time.time() + ms / 1000
    while time.time() < end:
        while ctx.iteration(False):
            pass
        time.sleep(0.005)


ic = bus.create_input_context('avro-test')
ic.set_capabilities(IBus.Capabilite.PREEDIT_TEXT | IBus.Capabilite.FOCUS
                    | IBus.Capabilite.LOOKUP_TABLE | IBus.Capabilite.AUXILIARY_TEXT)
ic.connect('commit-text', lambda _ic, t: events.append(('commit', t.get_text())))
ic.connect('update-preedit-text', lambda _ic, t, c, v: events.append(('preedit', t.get_text())))
ic.focus_in()
assert bus.set_global_engine('avro-keyboard-revived'), "cannot select the engine"
pump(1500)


def key(kv, state=0):
    handled = ic.process_key_event(kv, 0, state)
    ic.process_key_event(kv, 0, state | IBus.ModifierType.RELEASE_MASK)
    pump()
    return handled


def typ(s):
    for c in s:
        key(IBus.unicode_to_keyval(c))


def commits():
    out = [e[1] for e in events if e[0] == 'commit']
    events.clear()
    return out


failures = []


def check(name, got, want):
    status = 'ok ' if got == want else 'FAIL'
    print(f'[{status}] {name}: got {got!r}, want {want!r}')
    if got != want:
        failures.append(name)


typ('ami')
check('space commits word and space together', (key(IBus.KEY_space), commits()), (True, ['আমি ']))
typ('bangla')
check('enter commits the word', (key(IBus.KEY_Return), commits()), (True, ['বাংলা']))
typ('tumi')
ic.focus_out()
pump(300)
check('focus out keeps the word', commits(), ['তুমি'])
ic.focus_in()
pump(200)
typ('ka')
key(IBus.KEY_BackSpace)
key(IBus.KEY_BackSpace)
check('backspace removes the composition', (key(IBus.KEY_BackSpace), commits()), (False, []))
typ('ami')
check('ctrl+c commits first and passes through',
      (key(IBus.unicode_to_keyval('c'), IBus.ModifierType.CONTROL_MASK), commits()), (False, ['আমি']))
typ('ami.')
key(IBus.KEY_space)
check('dari', commits(), ['আমি। '])

if os.environ.get('AVRO_MEASURE'):
    for pid in os.listdir('/proc'):
        try:
            cmd = open(f'/proc/{pid}/cmdline', 'rb').read().replace(b'\0', b' ').decode()
        except OSError:
            continue
        if 'ibus-engine-avro-revived' in cmd and '--ibus' in cmd:
            st = {l.split(':')[0]: l.split(':')[1].strip() for l in open(f'/proc/{pid}/status') if ':' in l}
            print(f"engine memory: now {st.get('VmRSS')}, peak {st.get('VmHWM')}")

if failures:
    print('FAILED:', ', '.join(failures))
    sys.exit(1)
print('all IBus checks passed')

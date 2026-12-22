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
tables = []
ic.connect('update-lookup-table',
           lambda _ic, t, v: tables.append([t.get_candidate(i).get_text() for i in range(t.get_number_of_candidates())]))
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

cfg_path = os.path.join(os.environ['AVRO_REVIVED_CONFIG_DIR'], 'config.toml')


def edit_config(old, new):
    """Change one line of config.toml, like the settings app would."""
    with open(cfg_path) as f:
        text = f.read()
    assert old in text, (old, text)
    # Written whole and then moved into place, as every part of Avro does.
    with open(cfg_path + '.new', 'w') as f:
        f.write(text.replace(old, new))
    os.replace(cfg_path + '.new', cfg_path)


def wait_for_config(what):
    """Wait until the engine has saved a change made in its menu (a busy
    build machine can take a while)."""
    for _ in range(50):
        pump(100)
        with open(cfg_path) as f:
            if what in f.read():
                pump(200)
                return
    print(f'config.toml never got {what}')


# The settings app saves a bigger text size while the engine runs; then the
# user turns suggestions off in the IBus menu.
with open(cfg_path, 'w') as f:
    f.write('[ui]\ntext_size = "huge"\n')
ic.property_activate('suggestions', IBus.PropState.UNCHECKED)
pump(300)
with open(cfg_path) as f:
    text = f.read()
check('menu toggle keeps settings saved meanwhile',
      ('text_size = "huge"' in text, 'suggestions = false' in text), (True, True))
ic.property_activate('suggestions', IBus.PropState.CHECKED)
pump(300)

# Number pad and Backspace (phonetic).
key(IBus.KEY_KP_1)
key(IBus.KEY_KP_Decimal)
key(IBus.KEY_BackSpace)
key(IBus.KEY_space)
check('number pad 1 . Backspace', commits(), ['১ '])

# Fixed layout: keys the layout does not map end the word and are typed.
ic.property_activate('layout:probhat', IBus.PropState.CHECKED)
wait_for_config('layout = "probhat"')
edit_config('numpad_bangla = true', 'numpad_bangla = false')
ic.focus_out()
ic.focus_in()
pump(1000)
commits()
typ('k')
check('Probhat: number pad 5 after a word', (key(IBus.KEY_KP_5), commits()), (True, ['ক5']))
typ('k')
check('Probhat: number pad + after a word', (key(IBus.KEY_KP_Add), commits()), (True, ['ক+']))

# Right Alt pressed here but released in another window.
ic.process_key_event(IBus.KEY_ISO_Level3_Shift, 0, 0)
pump()
ic.focus_out()
ic.focus_in()
pump(300)
commits()
check('Right Alt released elsewhere does not stick', (key(IBus.unicode_to_keyval('k')), key(IBus.KEY_space), commits()),
      (True, True, ['ক ']))
ic.property_activate('layout:avro-phonetic', IBus.PropState.CHECKED)
wait_for_config('layout = "avro-phonetic"')

# Password fields get the keys unchanged.
ic.set_content_type(IBus.InputPurpose.PASSWORD, 0)
pump()
check('password field: keys pass through', ([key(IBus.unicode_to_keyval(c)) for c in 'ami'], commits()),
      ([False, False, False], []))
ic.set_content_type(IBus.InputPurpose.FREE_FORM, 0)
pump()
typ('ami')
check('normal field again', (key(IBus.KEY_space), commits()), (True, ['আমি ']))

# Today's date as suggestions for "tarikh".
today = time.localtime()
bn_digits = str.maketrans('0123456789', '০১২৩৪৫৬৭৮৯')
months = ['জানুয়ারি', 'ফেব্রুয়ারি', 'মার্চ', 'এপ্রিল', 'মে', 'জুন', 'জুলাই', 'আগস্ট', 'সেপ্টেম্বর',
          'অক্টোবর', 'নভেম্বর', 'ডিসেম্বর']
want_date = f'{today.tm_mday} {months[today.tm_mon - 1]} {today.tm_year}'.translate(bn_digits)
want_date = want_date.replace('\u09af\u09bc', '\u09df')
tables.clear()
typ('tarikh')
last = tables[-1] if tables else []
check('tarikh suggests today', (last[:1], last[-2:-1], last[-1:][0].endswith('বঙ্গাব্দ') if last else None),
      (['তারিখ'], [want_date], True))
key(IBus.KEY_space)
commits()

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

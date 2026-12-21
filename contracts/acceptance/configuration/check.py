import json, os, subprocess, tempfile, tomllib
from pathlib import Path

here = Path(__file__).resolve().parent
defaults = tomllib.loads((here / '../../../configurations/defaults/limits.toml').read_text())
cases = json.loads((here / '../runtime/drain-policy-fixtures.json').read_text())['deadline_cases']
if [c['id'] for c in cases] != [f'RT-DRAIN-DEADLINE-{n:02}' for n in range(1, 9)]:
    raise ValueError('Review changed deadline fixtures')

def option(x):
    return 'None' if x is None else f'Some({x})'

def vector(c):
    e = c['expect']
    local = str(c.get('caller_clock_domain', 'local') == 'local').lower()
    test = f"""
#[test]
fn {c['id'].lower().replace('-', '_')}() {{
let store=Store::new();
let mut op=Shutdown::default();
let base=store.read();
let first=store.publish(base,Limits{{drain:{c['configured_duration_ms']},..DEFAULTS}},false).unwrap();
let end=op.request(first,{c['accept_at_tick_ms']},{option(c.get('caller_deadline_tick_ms'))},{local},{c.get('max_clock_tick_ms','u64::MAX')});
assert_eq!(end,{option(e.get('deadline_tick_ms'))});
assert_eq!(op.accepted.is_some(),{str(e['accepted']).lower()});
"""
    if 'reload_after_accept_ms' in c:
        test += f"""
let new=store.publish(first,Limits{{drain:{c['reload_after_accept_ms']},..DEFAULTS}},false).unwrap();
assert_eq!(op.request(new,{c['replay_at_tick_ms']},None,true,u64::MAX),Some({e['replay_deadline_tick_ms']}));
assert_eq!(op.accepted.unwrap().1,first);
"""
    if 'observe_at_tick_ms' in c:
        test += f"""
let grace={c['stop_observed_at_tick_ms']}u64.saturating_add({c['stop_grace_ms']}).min({c['task_deadline_tick_ms']}).min(end.unwrap());
assert_eq!(grace,{e['grace_deadline_tick_ms']});
assert_eq!({c['observe_at_tick_ms']}>=end.unwrap(),{str(e['expired']).lower()});
"""
    return test+'}\n'

with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / 'cases.rs'
    path.write_text(f"""const DEFAULTS:Limits=Limits{{
layer:{defaults['configuration']['max_layer_bytes']},
items:{defaults['events']['max_subscriber_queue_items']},
drain:{defaults['runtime']['shutdown_drain_ms']}}};
""" + ''.join(map(vector, cases)))
    for level in ('0', '3'):
        binary = Path(tmp) / 'checks'
        subprocess.run(['rustc','--edition=2021','--test','-Dwarnings','-Copt-level='+level,
                        here/'reload.rs','-o',binary],env=dict(os.environ,VECTORS=str(path)),check=True)
        subprocess.run([binary],check=True)

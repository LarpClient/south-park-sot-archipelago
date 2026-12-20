"""Czyta archiwum gry i zapisuje apworld/south_park_sot/data.py (lokacje i przedmioty)."""
import os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
exec(open(os.path.join(here, 'oaf.py')).read())

# Rejony, do których fabuła raczej nie pozwala wrócić: nie trafia tam nic ważnego.
MISSABLE = ('109', '112', '113', '129', '133', '134', '137', '1073', '3')

locations, seen = [], set()
for f in sorted(N):
    if not (f.startswith('world') and f.endswith('_obj.opf')):
        continue
    stem = f.split('\\')[-1][2:-len('_obj.opf')]
    level, _, title = stem.partition('_')
    for raw in sorted(set(re.findall(rb'(?<![A-Za-z0-9_])chest_[A-Za-z0-9_]+', get(f)))):
        chest = raw.decode()
        if chest not in seen:
            seen.add(chest)
            locations.append((chest, f"{title.replace('_', ' ').title()} ({chest[6:]})", level.startswith(MISSABLE)))

items = set()
for f in N:
    if f.endswith('.amx'):
        for s in amxstrings(amxdata(get(f))[0]):
            # literówki w skryptach gry (np. "torsot03") i przedmioty samouczka pomijamy
            if re.fullmatch(r'costume_[a-z]+_(gloves|helmet|torso)(_t0\d)?|wpn_[a-z_]+(t01)?|item_[a-z_]+', s) and not s.endswith('_tut'):
                items.add(s)

def title(i):
    return re.sub(r'^(Costume|Wpn|Item) ', '', i.replace('_', ' ').title()).replace('T0', 'Tier ')

gear = sorted((title(i), i) for i in items if not i.startswith('item_'))
filler = sorted((title(i), i) for i in items if i.startswith('item_'))
assert len({n for n, _ in gear + filler}) == len(gear) + len(filler), 'powtorzone nazwy'
assert len({n for _, n, _ in locations}) == len(locations), 'powtorzone lokacje'

with open(os.path.join(here, '..', 'apworld', 'south_park_sot', 'data.py'), 'w', encoding='utf-8', newline='\n') as out:
    out.write('# Wygenerowane przez tools/gen_data.py - nie edytować ręcznie.\n')
    for name, rows in (('LOCATIONS', locations), ('GEAR', gear), ('FILLER', filler)):
        out.write(f'{name} = [\n' + ''.join(f'    {r!r},\n' for r in rows) + ']\n')
print('lokacje', len(locations), 'w tym do przegapienia', sum(m for *_, m in locations), '| sprzet', len(gear), '| mikstury', len(filler))

# --- znajomi, questy, naszywki ---
dlg_friends = set()
for f in N:
    if f.endswith('.dlg'):
        dlg_friends |= {s.decode() for s in re.findall(rb'(?<![A-Za-z0-9_])friend_[a-z_]+[a-z](?![A-Za-z0-9_])', get(f))}
strings = set()
for f in N:
    if f.endswith('.amx'):
        strings |= set(amxstrings(amxdata(get(f))[0]))
friends = sorted((dlg_friends | {s for s in strings if re.fullmatch(r'friend_[a-z_]+[a-z]', s)}) - {'friend_get_front', 'friend_chinpokomon_corporation'})

# tylko główne wpisy questów (bez podetapów typu _10_)
quests = sorted(s for s in strings if re.fullmatch(r'\d{3}_(mq|sq)\d+_[a-z][a-z_]*[a-z]', s))

# po jednej-dwóch najsłabszych naszywkach z każdej rodziny, żeby nie było za mocno
every = sorted({s.decode() for s in re.findall(rb'(?<![A-Za-z0-9_])patch_[a-z0-9_]+', get(r'global\loot_system\packages.ogd'))})
family = {}
for p in every:
    name, _, level = p.rpartition('_')
    family.setdefault(name, []).append((int(level) if level.isdigit() else 0, p))
patches = sorted(min(v)[1] for v in family.values())

def pretty(prefix, s):
    return prefix + s.replace('_', ' ').title()

with open(os.path.join(here, '..', 'apworld', 'south_park_sot', 'extra.py'), 'w', encoding='utf-8', newline='\n') as out:
    out.write('# Wygenerowane przez tools/gen_data.py - nie edytować ręcznie.\n')
    rows = {
        'FRIENDS': [(f, pretty('Znajomy: ', f[7:])) for f in friends],
        'QUESTS': [(q, f"Quest: {q[8:].strip('_').replace('_', ' ').title()} ({q[:8].rstrip('_')})") for q in quests],
        'PATCHES': [(pretty('Naszywka: ', p[6:]), p) for p in patches],
    }
    for name, items_ in rows.items():
        assert len({a for a, _ in items_}) == len(items_) and len({b for _, b in items_}) == len(items_), name
        out.write(f'{name} = [\n' + ''.join(f'    {r!r},\n' for r in items_) + ']\n')
print('znajomi', len(friends), '| questy', len(quests), '| naszywki', len(patches))


# --- Chinpokomony: pojemniki w poziomach; które można przegapić wg poradników i rejonu ---
QUEST_MISSABLE = {'roidrat', 'beetlebot', 'gunrilla', 'pterdaken', 'fetuswami', 'shoe', 'mousetik', 'poodlesaur'}
SPELLING = {'accountafsh': 'Accountafish', 'furrycat': 'Furrycat', 'flwrpotamus': 'Flowerpotamus', 'shoe': 'Shoe'}
cpm = {}
for f in sorted(N):
    if f.startswith('world') and f.endswith('_obj.opf'):
        level = f.split('\\')[-1][2:].split('_')[0]
        for raw in set(re.findall(rb'(?<![A-Za-z0-9_])chinpokomon_[a-z0-9_]+', get(f))):
            key = raw.decode()
            if '_temp' not in key:
                cpm.setdefault(key, []).append(level)
rows = []
for key, levels in sorted(cpm.items()):
    short = key.split('_', 1)[1]
    missable = short in QUEST_MISSABLE or all(level.startswith(MISSABLE) for level in levels)
    rows.append((key, 'Chinpokomon: ' + SPELLING.get(short, short.title()), missable))
with open(os.path.join(here, '..', 'apworld', 'south_park_sot', 'extra.py'), 'a', encoding='utf-8', newline='\n') as out:
    out.write('CHINPOKOMON = [\n' + ''.join(f'    {r!r},\n' for r in rows) + ']\n')
print('chinpokomony', len(rows), 'w tym do przegapienia', sum(r[2] for r in rows))

"""Genera crates/ao-protocol/src/{client,server}.rs a partir de proto.json (salida de
proto_extract.py) y de Protocol.bas del servidor (para los chequeos de largo).

Uso:
  python3 tools/gen_protocol.py /tmp/proto.json /tmp/src/Protocol.bas crates/ao-protocol/src

Los paquetes con lecturas/escrituras condicionales o en bucles se escriben a mano en
SPECIAL_CLIENT / SPECIAL_SERVER.
"""
import json, re, sys

proto = json.load(open(sys.argv[1]))
L = open(sys.argv[2], encoding='utf-8').read().split('\n')
out_dir = sys.argv[3]

RT = {'Byte': 'u8', 'Integer': 'i16', 'Long': 'i32', 'Single': 'f32', 'Boolean': 'bool',
      'ASCIIString': 'String'}
SIZE = {'Byte': 1, 'Integer': 2, 'Long': 4, 'Single': 4, 'Boolean': 1}
RD = {'Byte': 'byte', 'Integer': 'integer', 'Long': 'long', 'Single': 'single',
      'Boolean': 'boolean', 'ASCIIString': 'string'}
WR = {'Byte': 'write_byte', 'Integer': 'write_integer', 'Long': 'write_long',
      'Single': 'write_single', 'Boolean': 'write_boolean', 'ASCIIString': 'write_ascii_string'}
KEYWORDS = {'type', 'move', 'ref', 'match', 'loop', 'in', 'fn', 'mod', 'use', 'self', 'box',
            'where', 'impl', 'struct', 'enum', 'trait', 'static', 'const', 'let', 'as', 'crate',
            'super', 'dyn', 'final', 'override', 'priv', 'virtual', 'yield', 'async', 'await',
            'macro', 'abstract', 'become', 'do', 'typeof', 'unsized', 'try'}


def snake(n):
    n = re.sub(r'[^0-9A-Za-z_]', '', n)
    n = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', n)
    n = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', n)
    n = n.lower().strip('_') or 'value'
    if n[0].isdigit():
        n = 'f' + n
    if n in KEYWORDS:
        n += '_'
    return n


FIELD_OVERRIDES = {
    ('UpdateSta', 0): 'min_sta', ('UpdateMana', 0): 'min_man', ('UpdateHP', 0): 'min_hp',
    ('ChatOverHead', 2): 'red', ('ChatOverHead', 3): 'green', ('ChatOverHead', 4): 'blue',
    ('ObjectCreate', 3): 'name',
    ('UpdateUserStats', 1): 'min_hp', ('UpdateUserStats', 3): 'min_man',
    ('UpdateUserStats', 5): 'min_sta',
    ('ChangeInventorySlot', 11): 'can_use',
}


def field_name(expr):
    e = expr.strip()
    if e.startswith('"'):
        return 'text'
    # último identificador "significativo"
    e = re.sub(r'\(([^()]*)\)', '', e)  # quita índices
    e = re.sub(r'\(([^()]*)\)', '', e)
    parts = [p for p in re.split(r'[.\s]', e) if p and re.match(r'[A-Za-z_]', p)]
    if not parts:
        return 'value'
    last = parts[-1]
    for fn in ('CInt', 'CLng', 'CByte', 'val', 'Val', 'IIf', 'Abs', 'Fix', 'Int'):
        if last == fn and len(parts) > 1:
            last = parts[-2]
    return snake(last)


def uniq(names):
    seen = {}
    out = []
    for n in names:
        if n in seen:
            seen[n] += 1
            out.append(f'{n}{seen[n]}')
        else:
            seen[n] = 1
            out.append(n)
    # renombra el primero si hubo duplicados
    return out


def camel(n):
    return n[0].upper() + n[1:]


# ---------------------------------------------------------------------- cliente → servidor
SPECIAL_CLIENT = {
    'ModifySkills': {
        'fields': [('points', '[u8; 27]')],
        'decode': '            let mut points = [0u8; 27];\n'
                  '            for p in points.iter_mut() {\n                *p = r.byte()?;\n            }\n'
                  '            ClientPacket::ModifySkills { points }',
        'encode': '                for p in points {\n                    q.write_byte(*p)?;\n                }',
    },
    'BanIP': {
        'fields': [('by_ip', 'bool'), ('ip', '[u8; 4]'), ('user_name', 'String'), ('reason', 'String')],
        'decode': '            let by_ip = r.boolean()?;\n            let mut ip = [0u8; 4];\n'
                  '            let mut user_name = String::new();\n'
                  '            if by_ip {\n                for b in ip.iter_mut() {\n                    *b = r.byte()?;\n                }\n'
                  '            } else {\n                user_name = r.string()?;\n            }\n'
                  '            let reason = r.string()?;\n'
                  '            ClientPacket::BanIP { by_ip, ip, user_name, reason }',
        'encode': '                q.write_boolean(*by_ip)?;\n                if *by_ip {\n'
                  '                    for b in ip {\n                        q.write_byte(*b)?;\n                    }\n'
                  '                } else {\n                    q.write_ascii_string(user_name)?;\n                }\n'
                  '                q.write_ascii_string(reason)?;',
    },
    'LoginNewChar': None,  # Block de 27 bytes: se maneja como [u8; 27]
    # El extractor ve una sola lectura en `RGB(.ReadByte(), .ReadByte(), .ReadByte())`.
    'ChatColor': {
        'fields': [('r', 'u8'), ('g', 'u8'), ('b', 'u8')],
        'decode': '            let r_ = r.byte()?;\n            let g = r.byte()?;\n            let b = r.byte()?;\n'
                  '            ClientPacket::ChatColor { r: r_, g, b }',
        'encode': '                q.write_byte(*r)?;\n                q.write_byte(*g)?;\n                q.write_byte(*b)?;',
    },
    # HandleCreateItem (Protocol.bas:10815) lee `amount` sólo si el usuario es GM y el objeto es
    # válido, después de varios `Exit Sub`: el decoder sólo toma `obj` y el handler lee la
    # cantidad de la cola si llega a ese punto (R-019).
    'CreateItem': {
        'fields': [('obj', 'i16')],
        'decode': '            let obj = r.integer()?;\n            ClientPacket::CreateItem { obj }',
        'encode': '                q.write_integer(*obj)?;',
    },
}


def handler_length_check(start, end):
    for i in range(start, end + 1):
        m = re.search(r'incomingData\.length < ([^ ]+(?: \+ [^ ]+)?) Then', L[i - 1])
        if m:
            return m.group(1)
    return None


def VN(p):
    return camel(p['name'])


client_variants = []
client_report = []
for p in proto['client']:
    name = p['name']
    fields = []
    if name in SPECIAL_CLIENT and SPECIAL_CLIENT[name]:
        client_variants.append((p, SPECIAL_CLIENT[name]))
        continue
    raw = []
    for idx, (line, ty, nm, code) in enumerate(p['fields']):
        if ty == 'Block':
            raw.append(('skills', '[u8; 27]', 'Block', line))
            continue
        n = 'unused' if nm.startswith('(') else snake(nm)
        raw.append((n, RT[ty], ty, line))
    names = uniq([r[0] for r in raw])
    fields = [(names[i], raw[i][1], raw[i][2], raw[i][3]) for i in range(len(raw))]
    # chequeo de largo
    has_str = any(f[2] == 'ASCIIString' for f in fields)
    size = 1 + sum(27 if f[2] == 'Block' else SIZE.get(f[2], 0) for f in fields)
    check = None
    if not has_str:
        end = max([f[3] for f in fields], default=p['start'] + 15)
        check = handler_length_check(p['start'], end)
        if check is not None:
            try:
                cv = int(check)
            except ValueError:
                cv = None
            if cv is not None and cv != size:
                client_report.append(f"{p['id']} {name}: chequea length < {check}, lee {size}")
        elif len(fields) > 0:
            client_report.append(f"{p['id']} {name}: sin chequeo de largo, lee {size}")
    client_variants.append((p, {'fields': fields, 'size': size, 'check': check}))


def gen_client():
    o = []
    o.append('//! Paquetes cliente → servidor (`ClientPacketID`, Protocol.bas).\n//!\n'
             '//! **Generado** por `tools/gen_protocol.py` a partir de los `Handle*` del servidor.\n'
             '//! No editar a mano.\n')
    o.append('#![allow(clippy::too_many_lines)]\n')
    o.append('use crate::bytequeue::{ByteQueue, QResult, Reader};\n')
    o.append('/// Cantidad de IDs de cliente (`LAST_CLIENT_PACKET_ID` es 244, pero hay 248).')
    o.append(f"pub const CLIENT_PACKET_COUNT: u8 = {len(proto['client'])};\n")
    o.append('/// Un paquete del cliente ya decodificado.')
    o.append('#[derive(Debug, Clone, PartialEq)]')
    o.append('pub enum ClientPacket {')
    for p, v in client_variants:
        doc = f"    /// ID {p['id']} — `{p['handler']}` (Protocol.bas:{p['start']})."
        o.append(doc)
        if 'check' in v and v['check'] is not None:
            o.append(f"    /// Chequeo original: `incomingData.length < {v['check']}`; tamaño real {v['size']}.")
        if v['fields']:
            o.append(f"    {VN(p)} {{")
            for f in v['fields']:
                o.append(f'        {f[0]}: {f[1]},')
            o.append('    },')
        else:
            o.append(f"    {VN(p)},")
    o.append('}\n')
    o.append('impl ClientPacket {')
    o.append('    /// ID del paquete.')
    o.append('    pub fn id(&self) -> u8 {')
    o.append('        match self {')
    for p, v in client_variants:
        pat = f"ClientPacket::{VN(p)} {{ .. }}" if v['fields'] else f"ClientPacket::{VN(p)}"
        o.append(f"            {pat} => {p['id']},")
    o.append('        }')
    o.append('    }\n')
    o.append('    /// Nombre del `ClientPacketID`.')
    o.append('    pub fn name_of(id: u8) -> Option<&\'static str> {')
    o.append('        Some(match id {')
    for p, v in client_variants:
        o.append(f"            {p['id']} => \"{p['name']}\",")
    o.append('            _ => return None,')
    o.append('        })')
    o.append('    }\n')
    o.append('    /// Decodifica el paquete cuyo ID es `id` (ya leído por `r`). Devuelve\n'
             '    /// `NotEnoughData` si el paquete está incompleto. `None` si el ID es desconocido.')
    o.append('    pub fn decode_body(id: u8, r: &mut Reader<\'_>) -> QResult<Option<ClientPacket>> {')
    o.append('        Ok(Some(match id {')
    for p, v in client_variants:
        o.append(f"            {p['id']} => {{")
        if 'decode' in v:
            o.append(v['decode'])
        else:
            for f in v['fields']:
                if f[2] == 'Block':
                    o.append(f'                let {f[0]}: [u8; 27] = r.block(27)?.try_into().expect("27");')
                else:
                    o.append(f'                let {f[0]} = r.{RD[f[2]]}()?;')
            if v['fields']:
                o.append(f"                ClientPacket::{VN(p)} {{ {', '.join(f[0] for f in v['fields'])} }}")
            else:
                o.append(f"                ClientPacket::{VN(p)}")
        o.append('            }')
    o.append('            _ => return Ok(None),')
    o.append('        }))')
    o.append('    }\n')
    o.append('    /// Codifica el paquete (lo usa el cliente falso de los tests).')
    o.append('    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {')
    o.append('        q.write_byte(self.id())?;')
    o.append('        match self {')
    for p, v in client_variants:
        if v['fields']:
            names = [f[0] for f in v['fields']]
            o.append(f"            ClientPacket::{VN(p)} {{ {', '.join(names)} }} => {{")
            if 'encode' in v:
                o.append(v['encode'])
            else:
                for f in v['fields']:
                    if f[2] == 'Block':
                        o.append(f'                q.write_block({f[0]})?;')
                    elif f[2] == 'ASCIIString':
                        o.append(f'                q.write_ascii_string({f[0]})?;')
                    else:
                        o.append(f'                q.{WR[f[2]]}(*{f[0]})?;')
            o.append('            }')
        else:
            o.append(f"            ClientPacket::{VN(p)} => {{}}")
    o.append('        }')
    o.append('        Ok(())')
    o.append('    }')
    o.append('}')
    return '\n'.join(o) + '\n'


# ---------------------------------------------------------------------- servidor → cliente
SPECIAL_SERVER = {
    'ChangeSpellSlot': [('slot', 'u8', 'Byte'), ('spell_index', 'i16', 'Integer'),
                        ('name', 'String', 'ASCIIString')],
    'SendSkills': 'skills',
    'BlacksmithWeapons': 'smith',
    'BlacksmithArmors': 'smith',
    'CarpenterObjects': 'carp',
}

server_variants = []  # (id, variant_name, writer subs, fields)
for p in proto['server']:
    layouts = []
    for w in p['writers']:
        if p['name'] in SPECIAL_SERVER:
            sp = SPECIAL_SERVER[p['name']]
            if isinstance(sp, list):
                lay = sp
            else:
                lay = sp
        else:
            raw = [(FIELD_OVERRIDES.get((p['name'], i)) or field_name(f[2]), RT[f[1]], f[1])
                   for i, f in enumerate(w['fields'])]
            names = uniq([r[0] for r in raw])
            lay = [(names[i], raw[i][1], raw[i][2]) for i in range(len(raw))]
        sig = json.dumps([x[2] for x in lay]) if isinstance(lay, list) else lay
        for l in layouts:
            if l['sig'] == sig:
                l['subs'].append(w['sub'])
                break
        else:
            layouts.append({'sig': sig, 'lay': lay, 'subs': [w['sub']]})
    if not layouts:
        layouts = [{'sig': '[]', 'lay': [], 'subs': []}]
    for i, l in enumerate(layouts):
        vname = camel(p['name']) if i == 0 else camel(p['name']) + 'Alt'
        server_variants.append((p['id'], vname, l['subs'], l['lay'], p))


def gen_server():
    o = []
    o.append('//! Paquetes servidor → cliente (`ServerPacketID`, Protocol.bas).\n//!\n'
             '//! **Generado** por `tools/gen_protocol.py` a partir de los `Write*`/`PrepareMessage*`\n'
             '//! del servidor. Si un ID tiene dos escrituras con distinto formato hay dos variantes\n'
             '//! (`Nombre` y `NombreAlt`), y se envían los bytes exactos de cada una.\n//! No editar a mano.\n')
    o.append('#![allow(clippy::too_many_lines)]\n')
    o.append('use crate::bytequeue::{ByteQueue, QResult, Reader};\n')
    o.append('/// Ítem de `BlacksmithWeapons`/`BlacksmithArmors`.')
    o.append('#[derive(Debug, Clone, PartialEq, Eq)]')
    o.append('pub struct SmithItem {\n    pub name: String,\n    pub ling_h: i16,\n    pub ling_p: i16,\n    pub ling_o: i16,\n    pub index: i16,\n}\n')
    o.append('/// Ítem de `CarpenterObjects`.')
    o.append('#[derive(Debug, Clone, PartialEq, Eq)]')
    o.append('pub struct CarpItem {\n    pub name: String,\n    pub madera: i16,\n    pub index: i16,\n}\n')
    o.append(f"/// Cantidad de IDs de servidor.\npub const SERVER_PACKET_COUNT: u8 = {len(proto['server'])};\n")
    o.append('/// Un paquete del servidor.')
    o.append('#[derive(Debug, Clone, PartialEq)]')
    o.append('pub enum ServerPacket {')
    for sid, vname, subs, lay, p in server_variants:
        o.append(f"    /// ID {sid} — {', '.join('`'+s+'`' for s in subs) or '(sin escritor en el servidor)'}.")
        if lay == 'skills':
            o.append(f'    {vname} {{\n        skills: [u8; 27],\n    }},')
        elif lay == 'smith':
            o.append(f'    {vname} {{\n        items: Vec<SmithItem>,\n    }},')
        elif lay == 'carp':
            o.append(f'    {vname} {{\n        items: Vec<CarpItem>,\n    }},')
        elif lay:
            o.append(f'    {vname} {{')
            for f in lay:
                o.append(f'        {f[0]}: {f[1]},')
            o.append('    },')
        else:
            o.append(f'    {vname},')
    o.append('}\n')
    o.append('impl ServerPacket {')
    o.append('    /// ID del paquete.')
    o.append('    pub fn id(&self) -> u8 {')
    o.append('        match self {')
    for sid, vname, subs, lay, p in server_variants:
        pat = f'ServerPacket::{vname} {{ .. }}' if lay else f'ServerPacket::{vname}'
        o.append(f'            {pat} => {sid},')
    o.append('        }')
    o.append('    }\n')
    o.append('    /// Escribe el paquete en la cola, byte a byte como el VB6.')
    o.append('    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {')
    o.append('        q.write_byte(self.id())?;')
    o.append('        match self {')
    for sid, vname, subs, lay, p in server_variants:
        if lay == 'skills':
            o.append(f'            ServerPacket::{vname} {{ skills }} => {{\n                for s in skills {{\n                    q.write_byte(*s)?;\n                }}\n            }}')
        elif lay == 'smith':
            o.append(f'            ServerPacket::{vname} {{ items }} => {{\n                q.write_integer(items.len() as i16)?;\n'
                     '                for it in items {\n                    q.write_ascii_string(&it.name)?;\n'
                     '                    q.write_integer(it.ling_h)?;\n                    q.write_integer(it.ling_p)?;\n'
                     '                    q.write_integer(it.ling_o)?;\n                    q.write_integer(it.index)?;\n                }\n            }')
        elif lay == 'carp':
            o.append(f'            ServerPacket::{vname} {{ items }} => {{\n                q.write_integer(items.len() as i16)?;\n'
                     '                for it in items {\n                    q.write_ascii_string(&it.name)?;\n'
                     '                    q.write_integer(it.madera)?;\n                    q.write_integer(it.index)?;\n                }\n            }')
        elif lay:
            names = [f[0] for f in lay]
            o.append(f"            ServerPacket::{vname} {{ {', '.join(names)} }} => {{")
            for f in lay:
                if f[2] == 'ASCIIString':
                    o.append(f'                q.write_ascii_string({f[0]})?;')
                else:
                    o.append(f'                q.{WR[f[2]]}(*{f[0]})?;')
            o.append('            }')
        else:
            o.append(f'            ServerPacket::{vname} => {{}}')
    o.append('        }')
    o.append('        Ok(())')
    o.append('    }\n')
    o.append('    /// Decodifica con el formato de la **primera** variante de cada ID (cliente falso).')
    o.append('    pub fn decode(r: &mut Reader<\'_>) -> QResult<Option<ServerPacket>> {')
    o.append('        let id = r.byte()?;')
    o.append('        Ok(Some(match id {')
    done = set()
    for sid, vname, subs, lay, p in server_variants:
        if sid in done:
            continue
        done.add(sid)
        o.append(f'            {sid} => {{')
        if lay == 'skills':
            o.append('                let mut skills = [0u8; 27];\n                for s in skills.iter_mut() {\n                    *s = r.byte()?;\n                }')
            o.append(f'                ServerPacket::{vname} {{ skills }}')
        elif lay == 'smith':
            o.append('                let n = r.integer()?;\n                let mut items = Vec::new();\n'
                     '                for _ in 0..n.max(0) {\n                    items.push(SmithItem {\n'
                     '                        name: r.string()?,\n                        ling_h: r.integer()?,\n'
                     '                        ling_p: r.integer()?,\n                        ling_o: r.integer()?,\n'
                     '                        index: r.integer()?,\n                    });\n                }')
            o.append(f'                ServerPacket::{vname} {{ items }}')
        elif lay == 'carp':
            o.append('                let n = r.integer()?;\n                let mut items = Vec::new();\n'
                     '                for _ in 0..n.max(0) {\n                    items.push(CarpItem {\n'
                     '                        name: r.string()?,\n                        madera: r.integer()?,\n'
                     '                        index: r.integer()?,\n                    });\n                }')
            o.append(f'                ServerPacket::{vname} {{ items }}')
        elif lay:
            for f in lay:
                o.append(f'                let {f[0]} = r.{RD[f[2]]}()?;')
            o.append(f"                ServerPacket::{vname} {{ {', '.join(f[0] for f in lay)} }}")
        else:
            o.append(f'                ServerPacket::{vname}')
        o.append('            }')
    o.append('            _ => return Ok(None),')
    o.append('        }))')
    o.append('    }')
    o.append('}')
    return '\n'.join(o) + '\n'


assert len({VN(p) for p, _ in client_variants}) == len(client_variants)
assert len({v[1] for v in server_variants}) == len(server_variants)
open(f'{out_dir}/client.rs', 'w').write(gen_client())
open(f'{out_dir}/server.rs', 'w').write(gen_server())
print('variantes cliente', len(client_variants), 'servidor', len(server_variants))
print('chequeos de largo distintos al tamaño leído:')
for r in client_report:
    print('  ', r)

"""Run in the MSVC x64 developer shell. Pass the editor's SCons compile_commands.json."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile


def command_for(database, suffix):
    row = next(item for item in database if item["file"].replace("\\", "/").endswith(suffix))
    # Godot SCons emits cl /Fo... /c input.cpp followed by the unit's own flags.
    command = re.sub(r'/Fo(?:"[^"]+"|\S+)|/c\s+(?:"[^"]+"|\S+)', '', row["command"])
    return command, Path(row["directory"])


def run(command, cwd):
    proc = subprocess.run(command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if proc.returncode:
        raise RuntimeError((proc.stderr + proc.stdout)[-2000:].decode(errors="replace"))
    return proc.stdout


def probe(database, work):
    result = {}
    base, root = command_for(database, "scene/main/node.cpp")
    for profile, flag in [("debug_on", ""), ("debug_off", "/UDEBUG_ENABLED")]:
        output = run(base + " /E " + flag + ' "scene/main/node.cpp"', root)
        result[profile] = {
            "wrapper": bool(re.search(rb"bool\s+_gdvirtual__process_call\s*\(double\s+arg1\)", output)),
            "register": bool(re.search(rb"add_virtual_method\(get_class_static\(\),\s*_gdvirtual__process_get_method_info\(\)", output)),
        }
    base, root = command_for(database, "/openxr_extension_wrapper.cpp")
    src = work / "probe.cpp"
    src.write_text('#include "modules/openxr/extensions/openxr_extension_wrapper.h"\n', encoding="utf-8")
    for profile, flag in [("compat_on", ""), ("compat_off", "/DDISABLE_DEPRECATED")]:
        output = run(f'{base} /E {flag} "{src}"', root)
        result[profile] = {"alias": b"_get_requested_extensions_bind_compat_109302_call" in output}
    for profile, flag, size in [("single", "", 8), ("double", "/DREAL_T_IS_DOUBLE", 16)]:
        src.write_text(
            '#include "core/math/vector2.h"\n#include "core/templates/vector.h"\n'
            f'static_assert(sizeof(Vector2) == {size});\n'
            'template<int N> struct AuditElement { int value; };\n'
            'void probe(Vector<AuditElement<7>> &a, Vector<AuditElement<13>> &b)'
            ' { a.push_back({}); b.push_back({}); }\n', encoding="utf-8")
        obj = work / (profile + ".obj")
        run(f'{base} /c "{src}" /Fo"{obj}" {flag}', root)
        symbols = run(f'dumpbin /symbols "{obj}"', root).decode(errors="replace")
        emitted = sorted(set(re.findall(r'(?:Vector|CowData)<(?:struct )?AuditElement<(?:7|13)>\s*>::push_back', symbols)))
        result[profile] = {"sizeof_Vector2": size, "emitted": [name.replace("struct ", "") for name in emitted]}
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("database", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        result = probe(json.loads(args.database.read_bytes()), Path(work))
    print(json.dumps(result, indent=2))
    expected = json.loads(Path(__file__).with_name("probes.json").read_bytes())
    normalize = lambda data: json.dumps(data, sort_keys=True).replace(" ", "")
    if normalize(result) != normalize(expected):
        raise SystemExit("Результат отличается от сохранённой контрольной проверки.")

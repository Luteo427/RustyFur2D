"""Проверка автономного указателя относительно его манифеста. Python 3."""
import base64
import collections
import gzip
import hashlib
import json
import re
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def payload(path):
    encoded = path.read_text(encoding="ascii").split('"')[-2]
    return json.loads(gzip.decompress(base64.b64decode(encoded, validate=True)))


def require(value, message):
    if not value:
        raise ValueError(message)


def verify():
    coverage = json.loads((ROOT / "coverage.json").read_bytes())
    catalog = payload(ROOT / "families.js")
    conditions = payload(ROOT / "conditions.js")
    by_shard = collections.defaultdict(dict)
    keys = set()
    for name, anchor, shard, definitions, signatures, is_new in catalog["families"]:
        require(hashlib.sha256(name.encode()).hexdigest()[:16] == anchor, name)
        require(anchor not in keys, name)
        by_shard[shard][anchor] = (name, definitions, signatures)
        keys.add(anchor)
    require(set(by_shard) == set(range(coverage["shards"])), "shard sequence")
    require({"Node::_gdvirtual__process_call", "Memory::alloc_static", "Vector::push_back"}
            <= {row[0] for row in catalog["families"]}, "missing control families")
    for profile, units in catalog["units"].items():
        report = coverage["profiles"][profile]
        require(len(units) == report["objects"], profile)
        outputs=catalog["unit_outputs"][profile]
        require(len(outputs)==len(units) and len(set(outputs))==len(units), profile)
        require(all(o in conditions["outputs"][profile] for o in outputs), profile)
        require(len(units) + len(report["missing"]) + len(report["errors"]) == report["entries"], profile)
        require(all(unit in conditions["profiles"][profile] for unit in units), profile)
    total_forms = total_signatures = 0
    links = set()
    with zipfile.ZipFile(ROOT.parent / "data/godot-4.7.2-stable.zip") as archive:
        require(archive.comment.decode()==coverage["revision"], "source revision")
        source_paths={p.partition("/")[2] for p in archive.namelist()}
    for shard, expected in by_shard.items():
        data = payload(ROOT / "shards" / f"{shard}.js")
        require(data.keys() == expected.keys(), f"shard {shard}")
        for anchor, entry in data.items():
            name, nf, nv = expected[anchor]
            require(len(entry["forms"]) == nf and len(entry["variants"]) == nv, name)
            require(nf + nv > 0, name)
            for form in entry["forms"]:
                require(len(form) == 11 and form[1] and form[2] and form[3] > 0 and form[4] and form[10], name)
                for path in (form[2],form[7]):
                    require(not path or path in source_paths or ".gen." in path, path)
            for sig, witnesses in entry["variants"]:
                require(sig and witnesses, name)
                for profile, unit, count in witnesses:
                    size = len(catalog["units"][profile])
                    require(0 <= unit < size and 0 < count <= size, name)
            for _, href in entry["prior"]:
                path, _, fragment = href.partition("#")
                if path == "generated/index.html" and fragment:
                    require(fragment in keys, name)
                links.add(path)
            total_forms += nf
            total_signatures += nv
    require(all((ROOT.parent / p).is_file() for p in links), "prior reference")
    stats = coverage["stats"]
    require((len(keys), total_forms, total_signatures) ==
            (stats["families"], stats["forms"], stats["signatures"]), "coverage totals")
    shader_index=(ROOT.parent/"reader/shaderforms.js").read_text(encoding="utf-8")
    shaders=json.loads("["+shader_index.partition("(")[2].rpartition(");")[0]+"]")[1]
    require(len(shaders)==coverage["shader_forms"],"shader count")
    shader_pages=collections.defaultdict(set)
    for _,_,href in shaders:
        page,anchor=href.split("#")
        shader_pages[page].add(anchor)
    for page, anchors in shader_pages.items():
        doc=(ROOT.parent/page).read_text(encoding="utf-8")
        require(set(re.findall(r'<article id="([^"]+)">',doc))==anchors,page)
    require((ROOT/"explicit.html").read_bytes().count(b"<article>")==coverage["explicit_directives"],"explicit list")
    return {"families": len(keys), "forms": total_forms, "signatures": total_signatures}


if __name__ == "__main__":
    print(json.dumps(verify(), indent=2))

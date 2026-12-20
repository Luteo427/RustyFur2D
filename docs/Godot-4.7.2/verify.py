"""Проверка справочника по вложенным первоисточникам. Запуск: python verify.py"""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parent
SECTIONS = {
    "methods": "Методы", "signals": "Сигналы", "constructors": "Конструкторы",
    "operators": "Операторы", "annotations": "Аннотации", "members": "Свойства",
    "constants": "Константы и перечисления", "theme_items": "Элементы темы",
}


def check(condition, message):
    if not condition:
        raise ValueError(message)


def verify():
    counts = Counter()
    pages = {p.stem[5:]: p.read_text(encoding="utf-8") for p in (ROOT / "api").glob("type-*.md")}
    with zipfile.ZipFile(ROOT / "data/godot-4.7.2-stable.zip") as archive:
        check(archive.comment.decode() == "ed1daf0bf001b61586d9930840f2f1394092c079", "Unexpected revision")
        paths = {p.partition("/")[2] for p in archive.namelist() if not p.endswith("/")}
        manifest = (ROOT / "data/files.tsv").read_text(encoding="utf-8").splitlines()[1:]
        check({row.split("\t")[0] for row in manifest} == paths, "File inventory differs")
        counts["release_files"] = len(paths)
        for path in sorted(paths):
            if not (path.startswith("doc/classes/") or "/doc_classes/" in path) or not path.endswith(".xml"):
                continue
            xml = ET.fromstring(archive.read("godot-4.7.2-stable/" + path))
            page = pages[xml.attrib["name"]]
            counts["class_xml"] += 1
            for key, title in SECTIONS.items():
                expected = Counter()
                for item in xml.findall(key + "/*"):
                    signature = item.attrib["name"]
                    if key in ("methods", "operators", "constructors", "annotations", "signals"):
                        args = []
                        for param in item.findall("param"):
                            value = param.get("name") + ": " + param.get("type")
                            if "default" in param.attrib:
                                value += " = " + param.get("default")
                            args.append(value)
                        signature += "(" + ", ".join(args) + ")"
                        result = item.find("return")
                        if result is not None:
                            signature += " → " + result.get("type")
                    expected[signature] += 1
                if expected:
                    tail = page.split("\n## " + title + "\n", 1)[1]
                    other_titles = list(SECTIONS.values()) + ["Дополнительные методы в дампе Windows", "Реализация в исходниках", "Операции бинарного интерфейса Variant"]
                    boundary = r"^## (?:" + "|".join(map(re.escape, other_titles)) + r")$"
                    section = re.split(boundary, tail, maxsplit=1, flags=re.M)[0]
                    actual = Counter(re.findall(r"^### `(.*)`$", section, flags=re.M))
                    check(expected == actual, f"{path} / {key}: {expected - actual} / {actual - expected}")
                    counts["xml_entries"] += sum(expected.values())

    with zipfile.ZipFile(ROOT / "data/extension_api.zip") as archive:
        dump = json.loads(archive.read("extension_api.json"))
    check(dump["header"]["version_full_name"] == "Godot Engine v4.7.2.stable.official", "Unexpected binary")
    for cls in dump["classes"] + dump["builtin_classes"]:
        page = pages[cls["name"]]
        declared = set(re.findall(r"^### `([^\n(`]+)\(", page, flags=re.M))
        for method in cls.get("methods", []):
            check(method["name"] in declared, cls["name"] + "." + method["name"])
            counts["binary_methods"] += 1
    registry = json.loads((ROOT / "data/gdextension_interface.json").read_text(encoding="utf-8"))
    for key, name in (("interface", "GDExtension.md"), ("types", "GDExtension-types.md")):
        titles = set(re.findall(r"^## `([^`]+)`$", (ROOT / name).read_text(encoding="utf-8"), flags=re.M))
        check(titles == {item["name"] for item in registry[key]}, name)
        counts["abi_" + key] = len(titles)
    expected_ids = set()
    with zipfile.ZipFile(ROOT / "data/dotnet-xml.zip") as archive:
        for path in archive.namelist():
            if path.endswith(".xml"):
                for member in ET.fromstring(archive.read(path)).findall("members/member"):
                    expected_ids.add("m" + hashlib.sha256(member.attrib["name"].encode()).hexdigest()[:14])
    actual_ids = set()
    for path in (ROOT / "dotnet").glob("*.html"):
        actual_ids.update(re.findall(r'<article id="([^"]+)">', path.read_text(encoding="utf-8")))
    check(expected_ids == actual_ids, "Managed API mismatch")
    counts["dotnet_xml_entries"] = len(actual_ids)
    for row in manifest:
        path, qty = row.split("\t")
        if int(qty) == 0:
            continue
        vendor = path.startswith("thirdparty/")
        group = "vendor-" + path.split("/")[1] if vendor else path.split("/")[0] if "/" in path else "build"
        page_id = hashlib.sha256(path.encode()).hexdigest()[:14] + ".html"
        source_html = (ROOT / "source" / group / page_id).read_bytes()
        check(source_html.count(b'<section><h2 id="f') == int(qty), path)
        counts["vendor_records" if vendor else "engine_records"] += int(qty)
    declarations = (ROOT / "reader/declarations.js").read_text(encoding="utf-8")
    index = json.loads("[" + declarations.partition("(")[2].rpartition(");")[0] + "]")[1]
    declared_files = {}
    for _, _, href in index:
        file, anchor = href.split("#")
        declared_files.setdefault(file, set()).add(anchor)
    for file, ids in declared_files.items():
        data = (ROOT / file).read_text(encoding="utf-8")
        check(ids == set(re.findall(r'<article id="([^"]+)">', data)), file)
    counts["cpp_declarations"] = len(index)
    return dict(counts)


if __name__ == "__main__":
    print(json.dumps(verify(), indent=2))

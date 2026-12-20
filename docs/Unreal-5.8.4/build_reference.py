"""Convert Unreal localization manifests and ExtractLocRes output into a browsable reference."""
from collections import defaultdict
import json
from pathlib import Path
import re
import sqlite3
import sys
from urllib.parse import quote

out = Path(__file__).resolve().parent
engine, exported = map(Path, sys.argv[1:3])
db = sqlite3.connect(out/"reference.sqlite")
db.executescript("""DROP TABLE IF EXISTS entry;
CREATE TABLE entry(target TEXT,namespace TEXT,key TEXT COLLATE NOCASE,path TEXT,source TEXT,ru TEXT);
""")
unescape = re.compile(r'\\([nrt"\\])')
def decode(s):
    return unescape.sub(lambda m: {'n':'\n','r':'\r','t':'\t'}.get(m[1],m[1]),s)
def walk(node, namespace=""):
    namespace = ".".join(filter(None,[namespace,node.get("Namespace","")]))
    for child in node.get("Children",[]):
        for k in child.get("Keys",[]):
            yield namespace,k["Key"],k.get("Path",""),child["Source"]["Text"]
    for sub in node.get("Subnamespaces",[]):
        yield from walk(sub,namespace)
def code(s):
    return chr(96)*2+" "+s.replace("\n"," ")+" "+chr(96)*2

funcs = defaultdict(list)
for manifest in sorted((engine/"Content/Localization").glob("*/*.manifest")):
    target = manifest.stem
    with (exported/(target+"_Extracted.csv")).open(encoding="utf-8-sig",newline="") as src:
        fmt = re.compile(r'^"((?:\\.|[^"\\])*)","((?:\\.|[^"\\])*)",0x[0-9a-fA-F]+,"((?:\\.|[^"\\])*)"$')
        next(src)
        ru = {}
        for lineno,line in enumerate(src,2):
            m = fmt.fullmatch(line.rstrip("\n\r"))
            if not m:
                raise ValueError(f"{target}:{lineno}: invalid CSV")
            n,k,t = map(decode,m.groups())
            ru[n,k] = t
    count = 0
    for ns,key,path,en in walk(json.loads(manifest.read_bytes())):
        tr = ru.get((ns,key),"")
        db.execute("insert into entry values(?,?,?,?,?,?)",(target,ns,key,path,en,tr))
        if target=="ToolTips" and "[Function ToolTip meta-data]" in path and path.startswith("/Script/"):
            module = path[8:].split(".",1)[0]
            funcs[module].append((key,path,tr,en))
        count += 1
    print(target,count,flush=True)
db.executescript("CREATE INDEX entry_key ON entry(key); CREATE INDEX entry_target ON entry(target);")
db.close()
folder=out/"functions"
folder.mkdir(exist_ok=True)
index=["# Функции отражения Unreal Engine 5.8.4","","Описания получены из метаданных Function ToolTip. Идентификатор содержит класс и имя функции. Текст на русском взят из ресурсов Epic, при отсутствии перевода приведён английский оригинал. Каждый модуль открывается отдельной страницей.","","| Модуль | Функции с описанием |","| --- | ---: |"]
for module,entries in sorted(funcs.items(),key=lambda x:x[0].lower()):
    index.append(f"| [{module}]({quote(module)}.md) | {len(entries)} |")
    page=[f"# {module}","","[Все модули](README.md)",""]
    for key,path,tr,en in sorted(entries):
        page.extend(["## "+code(key),"",tr or en,"",code(path),""])
    (folder/(module+".md")).write_text("\n".join(page),encoding="utf-8")
(folder/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print("Functions",sum(map(len,funcs.values())),"modules",len(funcs))

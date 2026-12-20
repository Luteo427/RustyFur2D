"""Document the type tree and the fields directly declared by each reflected type."""
from collections import defaultdict, Counter
import json
from pathlib import Path
import sqlite3
import sys
out=Path(__file__).resolve().parent
folder=out/"types"
folder.mkdir(exist_ok=True)
rt=sqlite3.connect(out/"runtime.sqlite",timeout=600)
refs=sqlite3.connect(out/"reference.sqlite")
loc={p.split(" [")[0]:ru for p,ru in refs.execute("select path,ru from entry where target='ToolTips' and path like '/Script/%' and ru!=''")}
rt.executemany("delete from item where section=?",[(s,) for s in ("Типы отражения","Свойства отражения")])
def add(sec,name,desc,value):
    rt.execute("insert into item values(?,?,?,?)",(sec,name,desc,json.dumps(value,ensure_ascii=False,indent=2)))
types={}
modules=defaultdict(list)
children=defaultdict(list)
with Path(sys.argv[1]).open(encoding="utf-8") as file:
    for line in file:
        d=json.loads(line)
        path=d["path"]
        if not path.startswith("/Script/") or path.startswith("/Script/AtlasReflection."):
            continue
        types[path]=d
        modules[path[8:].split(".",1)[0]].append(path)
        if d.get("parent") not in ("None",None):
            children[d["parent"]].append(path)
locations={}
for i,(module,paths) in enumerate(sorted(modules.items()),1):
    for j,path in enumerate(sorted(paths)):
        locations[path]=(f"{i:04d}-{j//75+1:02d}.md",f"type{j%75+1}")
def link(path):
    if path not in locations:
        return path
    page,anchor=locations[path]
    return f"[{path}]({page}#{anchor})"
bt=chr(96)
def ident(text):
    return bt*2+" "+str(text).replace("\n"," ")+" "+bt*2
flags={"editable":"Edit","blueprint_visible":"BlueprintVisible","blueprint_read_only":"BlueprintReadOnly","config":"Config","net":"Net","save_game":"SaveGame"}
pages={}
index=["# Иерархия типов и свойства","","Снимок загруженных типов /Script в контрольном Win64 Editor. Для класса и структуры перечислены непосредственный родитель, прямые потомки из снимка и собственные поля. Унаследованные поля можно проследить по ссылке на родителя. У перечислений сохранены числовые значения, включая внутренние элементы с признаком Hidden.","","| Модуль | Типы | Страницы |","| --- | ---: | --- |"]
stats=Counter()
for module,paths in sorted(modules.items()):
    links=[]
    for path in sorted(paths):
        d=types[path]
        page,anchor=locations[path]
        if page not in pages:
            pages[page]=["# "+module,"","[Все модули](README.md)",""]
            links.append(f"[{len(links)+1}]({page})")
        lines=pages[page]
        desc=loc.get(path) or d["tooltip"]
        kind=d["kind"]
        stats[kind]+=1
        lines.extend([f'<a id="{anchor}"></a>',"",f"## {path.split('.',1)[1]}","",ident(path),"",desc,"","Вид — "+ident(kind)+".",""])
        detail=dict(d)
        detail.pop("properties",None)
        detail["direct_subtypes"]=sorted(children[path])
        if "parent" in d and d["parent"]!="None":
            lines.extend(["Родитель — "+link(d["parent"])+".",""])
        if children[path]:
            lines.extend(["Прямые потомки — "+", ".join(map(link,sorted(children[path])))+".",""])
        for p in d.get("properties",[]):
            ppath=path+":"+p["name"]
            pd=loc.get(ppath) or p["tooltip"]
            pf=[title for flag,title in flags.items() if p[flag]]
            lines.extend(["### "+ident(p["name"]),"",pd,"","Тип — "+ident(p["type"])+". Размер статического массива — "+str(p["array_dim"])+".",""])
            if p["category"]:
                lines.extend(["Категория — "+p["category"]+".",""])
            lines.extend(["Маска флагов — "+ident(p["flags_hex"])+(". Избранные флаги — "+", ".join(pf)+"." if pf else "."),""])
            add("Свойства отражения",ppath,pd,p)
            stats["fields"]+=1
        for v in d.get("values",[]):
            lines.append("- "+ident(v["name"])+" = "+ident(v["value"])+(" (Hidden)" if v["hidden"] else "")+" "+v["tooltip"])
            stats["values"]+=1
        detail["declared_properties"]=[p["name"] for p in d.get("properties",[])]
        add("Типы отражения",path,desc,detail)
        lines.append("")
    index.append(f"| {module} | {len(paths)} | "+", ".join(links)+" |")
rt.commit()
for name,lines in pages.items():
    (folder/name).write_text("\n".join(lines)+"\n",encoding="utf-8")
(folder/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print("types",len(types),"modules",len(modules),dict(stats))

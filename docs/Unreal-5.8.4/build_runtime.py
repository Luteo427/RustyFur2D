"""Import verified editor exports without collapsing duplicate Blueprint action names."""
import ast
import csv
import json
from pathlib import Path
import sqlite3
import sys

project = Path(sys.argv[1])
saved = project/"Saved"
out = Path(__file__).resolve().parent
db = sqlite3.connect(out/"runtime.sqlite")
db.executescript("drop table if exists item; create table item(section text, name text collate nocase, description text, details text);")
def add(section, name, desc, details):
    db.execute("insert into item values(?,?,?,?)",(section,name,desc,json.dumps(details,ensure_ascii=False,indent=2) if not isinstance(details,str) else details))
class Pairs(list):
    pass
def field(obj,key):
    return next(v for k,v in obj if k==key)
def convert(v):
    if isinstance(v,Pairs):
        if len(set(k for k,_ in v)) != len(v):
            return [{k:convert(t)} for k,t in v]
        return {k:convert(t) for k,t in v}
    if isinstance(v,list):
        return list(map(convert,v))
    return v
for palette in [saved/"Commandlets/Actor.json"]:
    doc=json.loads(palette.read_bytes(),object_pairs_hook=Pairs)
    for context,body in doc:
        if not isinstance(body,Pairs):
            continue
        for key,pal in body:
            if key!="Palette":
                continue
            actionset=field(pal,"ActionSet")
            actions=field(actionset,"Actions")
            print(context,"reported",field(actionset,"ActionCount"),"exported",len(actions))
            for name,data in actions:
                d=convert(data)
                add("Blueprint · "+context,name,d.get("Tooltip",""),d)
for name in ["MaterialExpressions","MaterialFunctions"]:
    with (saved/"MaterialEditor"/(name+".csv")).open(encoding="utf-8-sig",errors="replace",newline="") as src:
        for row in csv.DictReader(src):
            add(name,row["NAME"],row.get("DESCRIPTION",""),row)
from build_console import refresh
refresh(db,project)
stub=(project/"Intermediate/PythonStub/unreal.py").read_bytes()
mod=ast.parse(stub)
def visit(body,scope="unreal"):
    for n in body:
        if isinstance(n,ast.ClassDef):
            name=scope+"."+n.name
            add("Python · тип",name,ast.get_docstring(n) or "",[ast.unparse(b) for b in n.bases])
            visit(n.body,name)
        elif isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)):
            name=scope+"."+n.name
            ret=ast.unparse(n.returns) if n.returns else ""
            add("Python · вызов",name,ast.get_docstring(n) or "",name+"("+ast.unparse(n.args)+")"+(" -> "+ret if ret else ""))
visit(mod.body)
reflection=saved/"reflection.jsonl"
if reflection.exists():
    with reflection.open(encoding="utf-8") as file:
        for line in file:
            row=json.loads(line)
            add("UFunction",row["path"],row["tooltip"],row)
db.execute("create index item_section_name on item(section,name)")
db.commit()
for row in db.execute("select section,count(*) from item group by section"):
    print(*row)
db.close()

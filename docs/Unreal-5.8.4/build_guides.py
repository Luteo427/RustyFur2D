"""Assemble module, plugin, editor command and reflected function guides from the three local catalogs."""
from collections import defaultdict, Counter
import json
from pathlib import Path
import re
import sqlite3
from urllib.parse import quote

out=Path(__file__).resolve().parent
native=sqlite3.connect(out/"catalog.sqlite")
refs=sqlite3.connect(out/"reference.sqlite")
runtime=sqlite3.connect(out/"runtime.sqlite")
engine=Path(native.execute("select value from info where key='engine'").fetchone()[0])
tick=chr(96)
def ident(s):
    return tick*2+" "+str(s).replace("\n"," ")+" "+tick*2
def write(name,lines):
    where=out/name
    where.parent.mkdir(exist_ok=True,parents=True)
    where.write_text("\n".join(lines)+"\n",encoding="utf-8")
def filename(s):
    return re.sub(r'[<>:"/\\|?*]','_',s) or "_"
def decode_path(p):
    data=p.read_bytes()
    if data.startswith((b"\xff\xfe",b"\xfe\xff")):
        return data.decode("utf-16")
    return data.decode("utf-8-sig","replace")
def link(s):
    return quote(s+".md")

# Build-rule files can share short module names across different paths.
counts=dict(native.execute("select module,count(*) from symbol join file on file.id=symbol.file_id group by module"))
mods=["# Модули и правила сборки","","Имя берётся из файла Build.cs. Счётчик объединяет записи исходников с одинаковым коротким именем модуля. Ноль означает, что парсеру не удалось связать ни одну запись с этим именем.","","| Модуль | Записи символов | Правила сборки относительно Engine |","| --- | ---: | --- |"]
for name,path in native.execute("select name,path from module order by name collate nocase,path"):
    mods.append(f"| {name} | {counts.get(name,0)} | {ident(path)} |")
write("Модули.md",mods)

plugins=defaultdict(list)
for path,data in native.execute("select path,descriptor from plugin order by path"):
    d=json.loads(data)
    plugins[d.get("Category") or "Без категории"].append((path,d))
index=["# Плагины","","Каждая карточка указывает путь к дескриптору и перечисляет модули, типы хоста и фазы загрузки. Названия категорий взяты из установленной поставки.",""]
for i,(category,records) in enumerate(sorted(plugins.items()),1):
    page=[f"# {category}","","[Все категории](README.md)",""]
    name=f"{i:03d}"
    index.append(f"- [{category}]({link(name)}) — {len(records)}")
    for path,d in records:
        page.extend(["## "+d.get("FriendlyName",Path(path).stem),"",d.get("Description",""),"",ident(path),""])
        fields={"VersionName":"Версия плагина","EnabledByDefault":"Включение по умолчанию","CanContainContent":"Может содержать ресурсы","IsBetaVersion":"Beta","IsExperimentalVersion":"Experimental","SupportedTargetPlatforms":"Целевые платформы"}
        for k,title in fields.items():
            if k in d:
                val=d[k]
                val=("да" if val else "нет") if type(val)==bool else val
                page.append(f"- {title} — {val}")
        if d.get("Modules"):
            page.extend(["","| Модуль | Тип | Фаза | Ограничения из дескриптора |","| --- | --- | --- | --- |"])
            for m in d["Modules"]:
                extra={k:v for k,v in m.items() if k not in ("Name","Type","LoadingPhase")}
                page.append("| "+" | ".join([m["Name"],m.get("Type",""),m.get("LoadingPhase","Default"),json.dumps(extra,ensure_ascii=False) if extra else "—"])+" |")
        if d.get("Plugins"):
            page.extend(["","Зависимости и условия подключения","",ident(json.dumps(d["Plugins"],ensure_ascii=False))])
        page.append("")
    write("plugins/"+name+".md",page)
write("plugins/README.md",index)

cards=defaultdict(dict)
for key,path,en,ru in refs.execute("select key,path,source,ru from entry where target='ToolTips' and path like '/Script/% [Function ToolTip meta-data]'"):
    module=path[8:].split(".",1)[0]
    cards[module][key]=(ru or en,None)
flags=dict((int(value,16),name.removeprefix("FUNC_")) for name,value in re.findall(r'^\s*(FUNC_\w+)\s*=\s*(0x[\dA-Fa-f]+)',decode_path(engine/"Source/Runtime/CoreUObject/Public/UObject/Script.h"),re.M))
for path,detail in runtime.execute("select name,details from item where section='UFunction'"):
    if not path.startswith("/Script/"):
        continue
    module,key=path[8:].split(".",1)
    if module=="AtlasReflection":
        continue
    row=json.loads(detail)
    desc=cards[module].get(key,("",None))[0] or row["tooltip"]
    cards[module][key]=(desc,row)
index=["# Функции отражения","","Объединены метаданные ToolTip из поставки и функции, зарегистрированные в контрольном запуске Win64 Editor. У карточек с выгрузкой редактора указаны аргументы, тип результата, значения по умолчанию из метаданных и флаги UFunction. Русский текст взят из локализации Epic. Некоторые значения в русской локали оставлены на английском.","","| Модуль | Карточки |","| --- | ---: |"]
for module,entries in sorted(cards.items(),key=lambda x:x[0].lower()):
    index.append(f"| [{module}]({link(module)}) | {len(entries)} |")
    page=[f"# {module}","","[Все модули](README.md)",""]
    for key,(desc,row) in sorted(entries.items()):
        page.extend(["## "+ident(key),"",desc or "В метаданных движка назначение этой функции не описано.",""])
        if row:
            args=row["parameters"]
            result=next((p["type"] for p in args if p["return"]),"void")
            page.append("Результат — "+ident(result)+".")
            if row["category"]:
                page.append("\nКатегория — "+row["category"]+".")
            tags=[v for k,v in flags.items() if k and int(row["flags"]) & k]
            page.extend(["","Флаги — "+", ".join(tags)+"." if tags else "Флаги — 0."])
            if any(not p["return"] for p in args):
                page.extend(["","| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |","| --- | --- | --- | --- |"])
                for p in args:
                    if not p["return"]:
                        pflags=", ".join(k for k in ("out","reference","const") if p[k])
                        page.append("| "+" | ".join([ident(p["name"]),ident(p["type"]),pflags or "—",ident(p["default"]) if p["default"] else "—"])+" |")
            page.append("")
        page.extend([ident("/Script/"+module+"."+key),""])
    write("functions/"+module+".md",page)
write("functions/README.md",index)

cmds=defaultdict(dict)
for ns,key,path,en,ru in refs.execute("select namespace,key,path,source,ru from entry where namespace like 'UICommands.%'"):
    cat=cmds[ns[11:]]
    base=key.removesuffix("_ToolTip")
    cat.setdefault(base,{})["tip" if key.endswith("_ToolTip") else "label"]=(ru or en,path)
index=["# Команды редактора","","Команды сгруппированы по контексту привязки UICommands. Название и подсказка соответствуют русской локали, если перевод поставляется с движком. Доступность действия зависит от активной панели и выделенных объектов.",""]
for i,(context,entries) in enumerate(sorted(cmds.items()),1):
    name=f"{i:03d}"
    index.append(f"- [{context}]({link(name)}) — {len(entries)}")
    page=[f"# {context}","","[Все контексты](README.md)",""]
    for key,fields in sorted(entries.items()):
        title,path=fields.get("label",(key,fields.get("tip",("",""))[1]))
        tip=fields.get("tip",("",""))[0]
        page.extend(["## "+title,"",tip,"",ident(context+"."+key),"",ident(path),""])
    write("editor/"+name+".md",page)
write("editor/README.md",index)
print("Modules",len(mods)-6,"plugins",sum(map(len,plugins.values())),"function cards",sum(map(len,cards.values())),"editor actions",sum(map(len,cmds.values())),"contexts",len(cmds))

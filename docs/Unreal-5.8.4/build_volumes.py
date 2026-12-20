"""Write navigable Markdown volumes for source declarations and editor exports."""
from collections import defaultdict
import json
from pathlib import Path
import sqlite3

out=Path(__file__).resolve().parent
db=sqlite3.connect(out/"runtime.sqlite",timeout=120)
loc=sqlite3.connect(out/"reference.sqlite")
ru={p.rsplit(" [",1)[0]:v for p,v in loc.execute("select path,ru from entry where target='ToolTips' and path like '% [Function ToolTip meta-data]' and length(ru)>0")}
bt=chr(96)
def ident(text):
    return bt*2+" "+str(text).replace("\n"," ")+" "+bt*2
def pages(folder,title,about,groups):
    root=out/folder
    root.mkdir(exist_ok=True)
    generated=set()
    index=["# "+title,"",about,"","| Раздел | Записи | Страницы |","| --- | ---: | --- |"]
    for i,(category,records) in enumerate(sorted(groups.items(),key=lambda x:x[0].lower()),1):
        links=[]
        for j,start in enumerate(range(0,len(records),250),1):
            chunk=records[start:start+250]
            name=f"{i:04d}-{j:02d}.md"
            generated.add(name)
            links.append(f"[{j}]({name})")
            page=["# "+category,"",f"[{title}](README.md)","",f"Записи {start+1}–{start+len(chunk)} из {len(records)}.",""]
            for heading,body in chunk:
                page.extend(["## "+ident(heading),"",body,""])
            (root/name).write_text("\n".join(page),encoding="utf-8")
        index.append("| "+category.replace("|"," / ")+f" | {len(records)} | "+", ".join(links)+" |")
    for old in root.glob("[0-9][0-9][0-9][0-9]-[0-9][0-9].md"):
        if old.name not in generated:
            old.unlink()
    (root/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
    print(folder,sum(map(len,groups.values())),len(groups),flush=True)

for section,folder,title,about in [
    ("UFUNCTION · исходник","declarations","Объявления UFUNCTION","Каталог включает исходники модулей независимо от их загрузки в контрольном запуске. Карточка приводит объявление C++, аннотацию, исходный файл и номер строки. Подсказка сопоставляется по пути отражения при совпадении модуля и класса."),
    ("Blueprint · Actor","blueprint","Палитра Blueprint класса Actor","Контекст контрольного проекта — Blueprint с базовым классом Actor. Приведены все строки выгрузки палитры, включая действия с одинаковыми заголовками. При наличии метаданных приведены сведения о контактах. В разделах по 250 записей."),
    ("Python · вызов","python","Python API редактора","Карточки методов и функций из сгенерированного редактором модуля unreal. Названия классов сгруппированы по первой букве. Для поиска полного имени во всех разделах доступен локальный поиск."),
    ("ConsoleVars","console","Переменные и команды консоли","Значения и источник установки получены в процессе Win64 Editor с NullRHI. Команды и устаревшие переменные выделены в отдельные группы. Некоторые зарегистрированные объекты не имеют текста справки."),
    ("MaterialExpressions","materials","Узлы и функции материалов","Выражения получены из реестра редактора материалов. Функции материала дополнительно указывают путь ресурса. Поля N/A и внутренние имена сохранены по выгрузке редактора.")
]:
    groups=defaultdict(list)
    sections=[section]
    if folder=="console":
        sections+=["ConsoleCommands","DeprecatedVars","DeprecatedCommands"]
    if folder=="materials":
        sections+=["MaterialFunctions"]
    for sec in sections:
        for name,desc,raw in db.execute("select name,description,details from item where section=? order by name",(sec,)):
            if folder=="python":
                group=name.removeprefix("unreal.")[:1].upper()
                body=ident(raw)+"\n\n"+desc
            else:
                d=json.loads(raw)
                if folder=="declarations":
                    group=d["модуль"] or "Вне модуля"
                    owner,_,method=name.rpartition("::")
                    key="/Script/"+group+"."+owner[1:]+":"+method if owner.startswith(("U","A")) else ""
                    desc=ru.get(key,desc)
                    body=(desc or "Комментарий к объявлению в каталоге отсутствует.")+"\n\n"+bt*3+"cpp\n"+d["аннотация"]+"\n"+d["объявление"]+"\n"+bt*3+"\n\n"+ident(d["файл"]+":"+str(d["строка"]))
                elif folder=="blueprint":
                    parts=name.split("|")
                    group=parts[1] if len(parts)>2 else parts[0]
                    pins=d.get("Pins",{})
                    body=desc
                    if d.get("NodeType"):
                        body+="\n\nТип узла — "+ident(d["NodeType"])+"."
                    if pins:
                        body+="\n\nКонтакты узла\n"
                        items=pins.items() if isinstance(pins,dict) else ((k,v) for entry in pins for k,v in entry.items())
                        for pin,p in items:
                            body+="\n- "+ident(pin)+" — "+ident(p.get("Direction",""))+" "+ident(p.get("TypeText",p.get("PinCategory","")))+"."
                            for k,v in p.items():
                                if k not in ("Direction","TypeText") and v:
                                    body+=" "+ident(k)+" "+ident(v)+"."
                elif folder=="console":
                    group={"ConsoleVars":"Переменные","ConsoleCommands":"Команды","DeprecatedVars":"Устаревшие переменные","DeprecatedCommands":"Устаревшие команды"}[sec]+" / "+(name.split(".")[0] if "." in name else "без префикса")
                    body=desc
                    if "VALUE" in d:
                        body+="\n\nЗначение в снимке — "+ident(d["VALUE"])+". Источник — "+ident(d["SETBY"])+"."
                else:
                    group={"MaterialExpressions":"Выражения","MaterialFunctions":"Функции"}[sec]
                    body=desc+"\n\n"+"\n".join("- "+k+" — "+str(v) for k,v in d.items() if k not in ("DESCRIPTION","NAME") and v not in (None,"","N/A"))
            groups[group].append((name,body))
    pages(folder,title,about,groups)

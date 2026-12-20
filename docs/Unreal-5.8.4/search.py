"""Офлайн-поиск в документации UE 5.8.4. Без аргументов открывает окно."""
import argparse
from bisect import bisect_left
import json
from functools import lru_cache
import re
from pathlib import Path
import sqlite3
import zlib
from simple_flow import explain

ROOT = Path(__file__).resolve().parent
def connect(name):
    db=sqlite3.connect((ROOT/name).as_uri()+"?mode=ro",uri=True)
    db.row_factory=sqlite3.Row
    return db

SYMBOL_SELECT="select s.rowid symbol_id, s.name title, s.scope, f.module, s.signature, s.result, s.kind, s.comment,s.attributes,b.operation,b.expression,f.path,s.line from symbol s join file f on f.id=s.file_id left join behavior b on b.symbol_id=s.rowid where "

class Catalog:
    def __init__(self):
        self.code=connect("catalog.sqlite")
        self.flow=connect("flow.sqlite") if (ROOT/"flow.sqlite").is_file() else None
        if self.flow is not None:
            token=self.code.execute("select value from info where key='flow_snapshot_id'").fetchone()
            has_info=self.flow.execute("select 1 from sqlite_master where type='table' and name='info'").fetchone()
            flow_token=self.flow.execute("select value from info where key='flow_snapshot_id'").fetchone() if has_info else None
            if token is None or flow_token is None or token[0]!=flow_token[0]:
                self.flow.close()
                self.flow=None
        self.ref=connect("reference.sqlite")
        self.runtime=connect("runtime.sqlite")
        self.palettes=connect("palettes.sqlite")
        self.engine=Path(self.code.execute("select value from info where key='engine'").fetchone()[0])
        self.sections=["Символы","Модули","Плагины","Файлы","Тексты редактора"]+[r[0] for r in self.runtime.execute("select distinct section from item order by section")]

        self.contexts={"Blueprint · "+r[0]:r[0] for r in self.palettes.execute("select distinct context from membership")}
        self.sections.extend(s for s in sorted(self.contexts) if s not in self.sections)

    def by_id(self, ident):
        return self.code.execute(SYMBOL_SELECT+"s.rowid=?",(ident,)).fetchone()

    def search(self, section, term, loose=False, offset=0, limit=100):
        term=term.strip()
        pattern=("%" if loose else "")+term.replace("\\","\\\\").replace("%","\\%").replace("_","\\_")+"%"
        test=" like ? escape '\\'"
        params=[pattern]
        if section=="Символы":
            db=self.code
            where="s.name"+test
            if "::" in term:
                scope,name=term.rsplit("::",1)
                where+=" and s.scope=?"
                params=[("%" if loose else "")+name.replace("_","\\_")+"%",scope]
            sql=SYMBOL_SELECT+where+" order by s.name"
        elif section=="Файлы":
            db=self.code
            sql="select path title,module,language from file where path"+test+" order by path"
        elif section=="Модули":
            db=self.code
            sql="select name title,path from module where name"+test+" order by name"
        elif section=="Плагины":
            db=self.code
            sql="select json_extract(descriptor,'$.FriendlyName') title, path, descriptor from plugin where (json_extract(descriptor,'$.FriendlyName')"+test+" or path"+test+") order by title"
            params.append(pattern)
        elif section=="Тексты редактора":
            db=self.ref
            sql="select key title,target,namespace,path,ru,source from entry where (key"+test+" or ru"+test+") order by key"
            params.append(pattern)
        elif section in self.contexts:
            db=self.palettes
            sql="select c.name title,m.context,m.occurrences,c.description,c.details from card c join membership m on m.card_id=c.id where m.context=? and c.name"+test+" order by c.name,c.id"
            params.insert(0,self.contexts[section])
        elif section in self.sections:
            db=self.runtime
            sql="select name title,section,description,details from item where section=? and name"+test+" order by name"
            params.insert(0,section)
        else:
            raise ValueError(section)
        return list(db.execute(sql+" limit ? offset ?",[*params,limit,offset]))

LABELS={"context":"Контекст Blueprint","occurrences":"Число одинаковых вхождений","operation":"Операция в реализации","expression":"Выражение в исходнике","scope":"Класс или пространство имён","module":"Модуль","signature":"Аргументы","result":"Тип результата","kind":"Вид записи","access":"Доступ","comment":"Комментарий в исходнике","attributes":"Аннотации","path":"Источник","line":"Строка","language":"Парсер","target":"Ресурс","namespace":"Пространство имён","ru":"Русский текст","source":"Оригинал","details":"Данные экспорта","section":"Раздел","description":"Описание","descriptor":"Дескриптор"}
def branch_returns(description):
    """List returns inside explicit branches without guessing the effect of earlier exits."""
    stack={}
    conditions={}
    exits=[]
    for raw in description.splitlines():
        m=re.match(r"^(\d+) ( *)(.*)$",raw)
        if not m:
            continue
        line,indent,step=m.groups()
        level=len(indent)//2
        for depth in list(stack):
            if depth>=level: del stack[depth]
        for depth in list(conditions):
            if depth>level: del conditions[depth]
        if step.startswith(("Если ","Иначе, если ")):
            conditions[level]=step
            stack[level]=step
        elif step=="Иначе":
            stack[level]="Иначе"+(" (к ветви «"+conditions[level]+"»)" if level in conditions else "")
        elif step.startswith(("Ветка ","Цикл ","Перебор ","Выбор ветви","Обработчик исключения")):
            stack[level]=step
        elif stack and step.startswith(("Возвращает ","Завершает вызов без значения","Выбрасывает исключение")):
            exits.append(line+"  "+" → ".join([*stack.values(),step]))
    return "\n".join(exits)

@lru_cache(maxsize=64)
def directive_positions(path):
    if not path.is_file() or path.suffix.lower() in (".py",".cs"):
        return [],[]
    branches=[]
    positions=[]
    states=[]
    pending=""
    with path.open(encoding="utf-8-sig",errors="replace") as stream:
        for index,raw in enumerate(stream,1):
            logical=pending+raw.rstrip()
            if logical.endswith(chr(92)):
                pending=logical[:-1]+" "
                continue
            pending=""
            directive=re.match(r"^\s*#\s*(if|ifdef|ifndef|elif|else|endif)\b(.*)",logical)
            if not directive:
                continue
            kind,expr=directive.groups()
            label="#"+kind+" "+expr.strip()
            if kind in ("if","ifdef","ifndef"):
                branches.append([label.strip()])
            elif branches and kind=="endif":
                branches.pop()
            elif branches:
                branches[-1].append(label.strip())
            positions.append(index)
            states.append("\n".join(" → ".join(group) for group in branches))
    return positions,states

def enclosing_directives(path,line):
    positions,states=directive_positions(path)
    index=bisect_left(positions,line)-1
    return states[index] if index>=0 else ""

@lru_cache(maxsize=1)
def ambiguous_sections():
    path=ROOT/"Неоднозначные-определения.md"
    if not path.is_file():return {}
    pieces=re.split(r'<a id="sym-(\d+)"></a>\n',path.read_text("utf-8"))
    return {int(i):note.strip() for i,note in zip(pieces[1::2],pieces[2::2])}

@lru_cache(maxsize=1)
def manual_sections():
    sections={}
    files=("Ввод-движение-и-виджеты.md","Жизненный-цикл-актора.md","Таймеры-по-коду.md")
    aliases={
        "Получение записи по дескриптору": ["FTimerManager::GetTimer","FTimerManager::FindTimer"],
        "Установка и первый вызов": ["FTimerManager::"+n for n in ("InternalSetTimer","InternalSetTimerForNextTick")],
        "Пауза, возобновление и удаление": ["FTimerManager::"+n for n in ("PauseTimer","UnPauseTimer","InternalClearTimer","InternalClearAllTimers")],
        "Как читать возвращаемое время": ["FTimerManager::"+n for n in ("InternalGetTimerElapsed","InternalGetTimerRemaining","InternalGetTimerRate")],
        "Длинный кадр и несколько срабатываний":["FTimerManager::Tick"],
        "AActor::SetLifeSpan, GetLifeSpan и LifeSpanExpired":["AActor::"+n for n in ("SetLifeSpan","GetLifeSpan","LifeSpanExpired")],
        "AActor::Destroy и UWorld::DestroyActor":["AActor::Destroy","UWorld::DestroyActor","AActor::K2_DestroyActor"],
    }
    for file in files:
        for part in (ROOT/file).read_text("utf-8").split("\n## ")[1:]:
            title,_,body=part.partition("\n")
            for key in aliases.get(title,[title]):
                sections[key]=file,body.strip()
    return sections

def format_row(row,cat):
    fields=[row["title"]]
    if "symbol_id" in row.keys() and row["module"] in ("Engine","UMG"):
        note=manual_sections().get(row["scope"]+"::"+row["title"])
        if note:
            fields.append("Подробный разбор · "+note[0]+"\n"+note[1])
    if "symbol_id" in row.keys() and cat.flow is not None:
        sid=row["symbol_id"]
        link=cat.flow.execute("select target,match from link where symbol_id=?",(sid,)).fetchone()
        target=link["target"] if link else sid
        item=cat.flow.execute("select last,mode,description from flow where symbol_id=?",(target,)).fetchone()
        if item:
            source=cat.code.execute("select f.path,s.line from symbol s join file f on f.id=s.file_id where s.rowid=?",(target,)).fetchone()
            last=item["last"]
            if item["mode"]=="Реализация в макросе":
                origin=cat.flow.execute("select file_id,line,last from origin where symbol_id=?",(target,)).fetchone()
                if origin:
                    source={"path":cat.code.execute("select path from file where id=?",(origin[0],)).fetchone()[0],"line":origin[1]}
                    last=origin[2]
            match_name={"exact":"совпали сигнатура и область видимости","norm":"совпали нормализованные типы параметров","abi":"сопоставлены C++-типы параметров с учётом верхнеуровневых const и volatile","include":"проверены типы и прямое включение однозначно определённого заголовка","method":"единственное совместимое определение метода","namespace":"проверены заголовок и директива using namespace","header":"проверены подключение и имя заголовка"}
            directives=enclosing_directives(cat.engine/source["path"],source["line"])
            if directives:
                fields.append("Внешние ветви препроцессора по исходному тексту\n"+directives)
            if link:
                fields.append("Связь с реализацией — "+match_name.get(link["match"],link["match"]))
            description=zlib.decompress(item["description"]).decode("utf-8")
            if not source["path"].lower().endswith((".py",".cs")) and (summary:=explain(description)):
                fields.append(summary)
            returns=branch_returns(description)
            if returns:
                fields.append("Возвраты и исключения внутри явно записанных ветвей\n"+returns)
            fields.append("Разбор по коду · "+item["mode"]+"\n"+source["path"]+":"+str(source["line"])+"–"+str(last)+"\n"+description)
            handler=cat.flow.execute("select target from native_handler where symbol_id=?",(sid,)).fetchone()
            if handler:
                ident=handler[0]
                loc=cat.code.execute("select f.path,s.line,s.name from symbol s join file f on f.id=s.file_id where s.rowid=?",(ident,)).fetchone()
                body=cat.flow.execute("select last,mode,description from flow where symbol_id=?",(ident,)).fetchone()
                fields.append(f"Нативный обработчик {loc[2]} · {loc[0]}:{loc[1]}–{body[0]}\n"+zlib.decompress(body[2]).decode("utf-8"))
        else:
            macros=cat.flow.execute("select file_id,line,params,replacement from macro where name=? order by file_id,line limit 3",(row["title"],)).fetchall()
            variants=cat.flow.execute("select target from variant where symbol_id=? order by target",(sid,)).fetchall()
            if variants:
                fields.append("Совместимые определения в модуле. Конфигурация и условия компиляции определяют выбор.")
                for (ident,) in variants:
                    loc=cat.code.execute("select f.path,s.line from symbol s join file f on f.id=s.file_id where s.rowid=?",(ident,)).fetchone()
                    body=cat.flow.execute("select last,mode,description from flow where symbol_id=?",(ident,)).fetchone()
                    directives=enclosing_directives(cat.engine/loc[0],loc[1])
                    if directives:
                        fields.append("Внешние ветви препроцессора по исходному тексту\n"+directives)
                    fields.append(f"{loc[0]}:{loc[1]}–{body[0]} · {body[1]}\n"+zlib.decompress(body[2]).decode("utf-8"))
            elif macros:
                for fid,line,params,replacement in macros:
                    path=cat.code.execute("select path from file where id=?",(fid,)).fetchone()[0]
                    fields.append(f"Одноимённое определение макроса · {path}:{line}\n{row['title']}({params}) → {replacement}")
                fields.append("Показано до трёх определений. Активная подстановка зависит от конфигурации препроцессора.")
            else:
                fields.append("Для этой записи отдельное тело пока не сопоставлено.")
            if note:=ambiguous_sections().get(sid):
                fields.append(note)
            for ident,fid in cat.flow.execute("select target,header from copy_evidence where symbol_id=? order by target",(sid,)):
                source=cat.code.execute("select f.path,s.line from symbol s join file f on f.id=s.file_id where s.rowid=?",(ident,)).fetchone()
                header=cat.code.execute("select path from file where id=?",(fid,)).fetchone()[0]
                body=cat.flow.execute("select description from flow where symbol_id=?",(ident,)).fetchone()
                fields.append(f"Побайтово совпадающая копия заголовка · {header}\nОпределение для этой копии · {source[0]}:{source[1]}\n"+zlib.decompress(body[0]).decode("utf-8")+"\nСовпадение заголовка само по себе не устанавливает, с какой библиотекой связан выбранный модуль.")
            for caller,line,step in cat.flow.execute("select caller,line,step from usage where module=? and scope=? and name=? order by caller",(row["module"],row["scope"],row["title"])):
                source=cat.code.execute("select f.path,s.scope,s.name from symbol s join file f on f.id=s.file_id where s.rowid=?",(caller,)).fetchone()
                fields.append(f"Употребление имени · {source[1]}::{source[2]} · {source[0]}:{line}\n{step}\nСовпадают модуль и записанная область. Выбор перегрузки или её наследования требует типов во время компиляции.")
    for k in row.keys():
        if k in ("title","symbol_id") or not row[k]:
            continue
        v=row[k]
        if k=="descriptor":
            v=json.dumps(json.loads(v),ensure_ascii=False,indent=2)
        fields.append(LABELS.get(k,k)+"\n"+str(v))
    if "scope" in row.keys() and "line" in row.keys():
        scope=row["scope"].split("::")[-1]
        if scope.startswith(("U","A")):
            key=scope[1:]+":"+row["title"]
            loc=cat.ref.execute("select ru from entry where key=? and target='ToolTips' and path=? limit 1",(key,"/Script/"+row["module"]+"."+key+" [Function ToolTip meta-data]")).fetchone()
            if loc and loc[0]:
                fields.append("Подсказка движка\n"+loc[0])
        related=cat.code.execute("""select f.path,s.line,s.kind,s.signature from symbol s join file f on f.id=s.file_id
            where s.name=? and s.scope=? and f.module=? and (f.path!=? or s.line!=?)
            order by f.path,s.line limit 25""",(row["title"],row["scope"],row["module"],row["path"],row["line"])).fetchall()
        if related:
            fields.append("Другие записи этого имени и области видимости (до 25)\n"+"\n".join(f"{r[0]}:{r[1]}  {r[2]} {r[3]}" for r in related))
        path=cat.engine/row["path"]
        if path.is_file():
            lines=path.read_bytes().decode("utf-8-sig","replace").splitlines()
            start=max(0,row["line"]-1)
            fields.append("Контекст исходника\n"+"\n".join(f"{i+1:>6}  {lines[i]}" for i in range(start,min(start+18,len(lines)))))
    if "symbol_id" in row.keys():
        from publish_flow import volume
        ident=row["symbol_id"]
        fields.append(f"Запись {ident} · {ROOT/'behavior'/volume(ident)} · якорь sym-{ident}")
    return "\n\n".join(fields)

def gui(cat):
    import tkinter as tk
    from tkinter import ttk
    from tkinter.scrolledtext import ScrolledText
    root=tk.Tk()
    root.title("Справочник Unreal Engine 5.8.4")
    root.geometry("1120x730")
    bar=ttk.Frame(root,padding=8)
    bar.pack(fill="x")
    section=tk.StringVar(value="Символы")
    ttk.Combobox(bar,textvariable=section,values=cat.sections,state="readonly",width=23).pack(side="left")
    term=tk.StringVar(value="GetAllActorsOfClass")
    entry=ttk.Entry(bar,textvariable=term)
    entry.pack(side="left",fill="x",expand=True,padx=6)
    loose=tk.BooleanVar()
    ttk.Checkbutton(bar,text="Любая часть имени",variable=loose).pack(side="left")
    panes=ttk.Panedwindow(root,orient="horizontal")
    panes.pack(fill="both",expand=True)
    listing=tk.Listbox(panes,width=40,exportselection=False)
    panes.add(listing,weight=1)
    detail=ScrolledText(panes,wrap="word",padx=10,pady=8,state="disabled")
    panes.add(detail,weight=3)
    footer=ttk.Frame(root,padding=6)
    footer.pack(fill="x")
    status=tk.StringVar()
    ttk.Label(footer,textvariable=status).pack(side="right")
    rows=[]
    offset=0
    def select(event=None):
        detail.configure(state="normal")
        detail.delete("1.0","end")
        if listing.curselection():
            detail.insert("end",format_row(rows[listing.curselection()[0]],cat))
        detail.configure(state="disabled")
    def show(start=0):
        nonlocal rows,offset
        offset=start
        rows=cat.search(section.get(),term.get(),loose.get(),start,101)
        listing.delete(0,"end")
        for r in rows[:100]:
            label=r["title"]
            if "scope" in r.keys() and r["scope"]:
                label=r["scope"]+"::"+label
            listing.insert("end",label)
        prev.configure(state="normal" if start else "disabled")
        nxt.configure(state="normal" if len(rows)>100 else "disabled")
        status.set(f"{start+1}–{start+min(len(rows),100)}" if rows else "Совпадений нет")
        if rows:
            listing.selection_set(0)
        select()
    prev=ttk.Button(footer,text="Назад",command=lambda:show(max(0,offset-100)))
    nxt=ttk.Button(footer,text="Далее",command=lambda:show(offset+100))
    prev.pack(side="left")
    nxt.pack(side="left")
    ttk.Button(bar,text="Найти",command=show).pack(side="left")
    entry.bind("<Return>",lambda _:show())
    listing.bind("<<ListboxSelect>>",select)
    show()
    root.mainloop()

if __name__=="__main__":
    cat=Catalog()
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("query",nargs="?")
    ap.add_argument("--section",choices=cat.sections,default="Символы")
    ap.add_argument("--id",type=int,help="Открыть запись исходного кода по ID из тома или реестра")
    ap.add_argument("--contains",action="store_true")
    ap.add_argument("--limit",type=int,default=10)
    ap.add_argument("--offset",type=int,default=0)
    args=ap.parse_args()
    if args.id is not None:
        row=cat.by_id(args.id)
        if row is None:ap.error("Такого ID в каталоге нет")
        print(format_row(row,cat))
    elif args.query is None:
        gui(cat)
    else:
        for record in cat.search(args.section,args.query,args.contains,args.offset,args.limit):
            print(format_row(record,cat),end="\n\n")

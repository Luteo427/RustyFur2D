"""Publish the symbol catalog in plain Markdown with stable cross-volume links."""
from collections import defaultdict
from pathlib import Path
import re
import sqlite3
import zlib
from simple_flow import explain

ROOT=Path(__file__).resolve().parent
DEST=ROOT/"behavior"
COUNT=1000
def volume(i):return f"symbols-{(i-1)//COUNT+1:04d}.md"
def target(i):return f"{volume(i)}#sym-{i}"
def block(text):
    fence="`"*max(3,1+max((len(m[0]) for m in re.finditer(r"`+",text)),default=0))
    return fence+"\n"+text.rstrip()+"\n"+fence+"\n\n"
def main():
    from search import manual_sections,enclosing_directives,ambiguous_sections
    manual=manual_sections()
    DEST.mkdir(exist_ok=True)
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma src.mmap_size=1073741824")
    db.execute("pragma main.mmap_size=1073741824")
    db.execute("pragma cache_size=-128000")
    db.execute("pragma src.cache_size=-65536")
    mods=defaultdict(set)
    variants=defaultdict(list)
    for i,t in db.execute("select symbol_id,target from variant"):variants[i].append(t)
    variant_targets={t for matches in variants.values() for t in matches}
    engine_row=db.execute("select value from src.info where key='engine'").fetchone()
    engine=Path(engine_row[0])
    origins={i:(p,n,e) for i,p,n,e in db.execute("select o.symbol_id,f.path,o.line,o.last from origin o join src.file f on f.id=o.file_id")} if db.execute("select 1 from sqlite_master where name='origin'").fetchone() else {}
    handler=dict(db.execute("select symbol_id,target from native_handler"))
    copies=defaultdict(list)
    for i,t in db.execute("select symbol_id,target from copy_evidence"):copies[i].append(t)
    use=defaultdict(list)
    for mod,scope,name,i,n in db.execute("select module,scope,name,caller,line from usage"):
        use[mod,scope,name].append((i,n))
    macros=defaultdict(list)
    for name,p,n,params,replacement in db.execute("select m.name,f.path,m.line,m.params,m.replacement from macro m join src.file f on f.id=m.file_id order by name,f.path,m.line"):
        macros[name].append((p,n,params,replacement))
    macro_ids={name:k for k,name in enumerate(macros,1)}
    with (DEST/"macros.md").open("w",encoding="utf-8",newline="\n") as out:
        out.write("# Определения одноимённых макросов\n\nУсловия препроцессора выбирают активную ветвь в единице трансляции.\n\n")
        for name,defs in macros.items():
            out.write(f'<a id="macro-{macro_ids[name]}"></a>\n\n## {name}\n\n')
            for path,n,params,replacement in defs:
                out.write(f"{path}, строка {n}\n\n"+block(f"{name}({params}) → {replacement}"))
    query="""select s.rowid,f.path,f.module,s.line,s.scope,s.name,s.signature,s.result,s.kind,s.comment,
       h.operation,h.expression,b.mode,b.last,b.description,l.target,l.match from src.symbol s join src.file f on f.id=s.file_id
       left join src.behavior h on h.symbol_id=s.rowid left join flow b on b.symbol_id=s.rowid left join link l on l.symbol_id=s.rowid order by s.rowid"""
    total,max_id=db.execute("select count(*),max(rowid) from src.symbol").fetchone()
    out=None
    current=None
    written=0
    explained=0
    try:
        for i,path,mod,n,scope,name,sig,ret,kind,comment,op,expr,mode,last,blob,link,match in db.execute(query):
            page=volume(i)
            if current!=page:
                if out:out.close()
                out=(DEST/page).open("w",encoding="utf-8",newline="\n")
                current=page
                first=((i-1)//COUNT)*COUNT+1
                nav=["[По модулям](README.md)"]
                if first>COUNT:nav.append(f"[Предыдущий том]({volume(first-COUNT)})")
                if first+COUNT<=max_id:nav.append(f"[Следующий том]({volume(first+COUNT)})")
                out.write(f"# Записи {i}–{min(first+COUNT-1,max_id)}\n\n"+" · ".join(nav)+"\n\n")
            mods[mod or "Без модуля"].add(page)
            title=(scope+"::" if scope else "")+name
            out.write(f'<a id="sym-{i}"></a>\n\n## {title}\n\n{path}, строка {n} · {kind}\n\n'+block((ret+" "+title+sig).strip()))
            if mod in ("Engine","UMG") and title in manual:
                out.write(f"[Подробный разбор функции](../{manual[title][0]})\n\n")
            if i in variant_targets and (directives:=enclosing_directives(engine/path,n)):
                out.write("Внешние ветви препроцессора по исходному тексту\n\n"+block(directives))
            if blob:
                description=zlib.decompress(blob).decode()
                if not path.lower().endswith((".cs",".py")) and (summary:=explain(description)):
                    explained+=1
                    out.write(summary+"\n\n")
                location=f"строки {n}–{last}"
                if i in origins:
                    file,begin,end=origins[i]
                    location=f"{file}, строки {begin}–{end}"
                out.write(f"{mode} · {location}\n\n"+block(description))
            if link:
                out.write(f"[Разбор связанной реализации]({target(link)})\n\n")
            if i in handler:out.write(f"[Нативный обработчик]({target(handler[i])})\n\n")
            if not blob and not link:
                if i in variants:
                    out.write("Определения с совместимой сигнатурой в этом модуле · "+" · ".join(f"[вариант {k}]({target(t)})" for k,t in enumerate(variants[i],1))+"\n\n")
                elif name in macro_ids:
                    out.write(f"[Одноимённые определения макроса](macros.md#macro-{macro_ids[name]})\n\n")
                elif not comment and not op:
                    out.write("Реализация для этой записи пока не установлена.\n\n")
                if i in ambiguous_sections():
                    out.write(f"[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-{i})\n\n")
                if i in copies:
                    out.write("Определения для побайтово совпадающих копий заголовка · "+" · ".join(f"[копия {k}]({target(t)})" for k,t in enumerate(copies[i],1))+"\n\n")
                if calls:=use.get((mod,scope,name)):
                    out.write("Употребления имени в той же области · "+" · ".join(f"[строка {ln}]({target(t)})" for t,ln in calls)+"\n\n")
            if op and not blob:out.write(block(op+" "+(expr or "")))
            if comment and not blob:out.write("Комментарий исходника\n\n"+block(comment))
            written+=1
    finally:
        if out:out.close()
        db.close()
    if written!=total:raise RuntimeError("Неполная выгрузка томов")
    with (DEST/"README.md").open("w",encoding="utf-8",newline="\n") as out:
        out.write(f"# Функции по исходникам Unreal Engine 5.8.4\n\n{written:,} записей. Каждая имеет собственный якорь. Объявление с установленной реализацией ведёт к соответствующему телу. Номера слева в разборе относятся к строкам исходника.\n\n[Как читать разборы](../Поведение-функций.md) · [Покрытие](../Покрытие-разборов.md) · [Локальный поиск](../Открыть%20справочник.cmd)\n\n## Указатель модулей\n\n".replace(f"{written:,}",f"{written:,}".replace(","," ")))
        for mod,pages in sorted(mods.items(),key=lambda entry:entry[0].lower()):
            out.write("**"+mod+"** · "+" · ".join(f"[{int(p[8:12])}]({p})" for p in sorted(pages))+"\n\n")
    checked=0
    code=sqlite3.connect(ROOT/"catalog.sqlite")
    anchor=re.compile(rb'^<a id="sym-(\d+)"></a>$',re.MULTILINE)
    for page in sorted(DEST.glob("symbols-*.md")):
        first=(int(page.stem.split("-")[-1])-1)*COUNT+1
        ids=[int(m[1]) for m in anchor.finditer(page.read_bytes())]
        expected=[r[0] for r in code.execute("select rowid from symbol where rowid between ? and ? order by rowid",(first,first+COUNT-1))]
        if ids!=expected:
            raise RuntimeError(f"Ошибка последовательности записей в {page}")
        checked+=len(ids)
    code.close()
    if checked!=total:raise RuntimeError("Ошибка числа разделов")
    print("Тома",len(list(DEST.glob("symbols-*.md"))),"записи",written,"краткие пояснения",explained)
if __name__=="__main__":
    main()

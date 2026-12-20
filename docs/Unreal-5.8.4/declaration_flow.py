"""Recover explicit C++ contracts and declarations made by engine macros."""
from functools import lru_cache
from pathlib import Path
import re
import sqlite3
import zlib

ROOT=Path(__file__).resolve().parent
def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma src.mmap_size=1073741824")
    db.execute("pragma main.mmap_size=1073741824")
    db.execute("pragma cache_size=-98304")
    db.execute("pragma src.cache_size=-65536")
    db.execute("pragma temp.cache_size=-65536")
    engine=Path(db.execute("select value from src.info where key='engine'").fetchone()[0])
    references={}
    for name,p,line,replacement in db.execute("""select m.name,f.path,m.line,m.replacement from macro m join src.file f on f.id=m.file_id
         where f.path like '%/Delegates/DelegateCombinations.h' or f.path like '%/Logging/LogMacros.h'"""):
        references.setdefault(name,[]).append((p,line,replacement))
    @lru_cache(maxsize=8)
    def source(path):
        raw=(engine/path).read_bytes()
        return raw.decode("utf-16" if raw.startswith((b"\xff\xfe",b"\xfe\xff")) else "utf-8-sig","replace").splitlines()
    def rows():
        for sid,p,line,name,sig,kind in db.execute("""select s.rowid,f.path,s.line,s.name,s.signature,s.kind from src.symbol s join src.file f on f.id=s.file_id
             left join flow b on b.symbol_id=s.rowid left join link l on l.symbol_id=s.rowid
             where f.language='C++' and l.symbol_id is null and b.symbol_id is null order by s.rowid"""):
            lines=source(p)
            if not 0<line<=len(lines):continue
            raw=lines[line-1]
            text=""
            if name in references and name in raw and not raw.lstrip().startswith("#"):
                if name.startswith(("DECLARE_DELEGATE","DECLARE_DYNAMIC_DELEGATE","DECLARE_MULTICAST_DELEGATE","DECLARE_DYNAMIC_MULTICAST_DELEGATE","DECLARE_EVENT")):
                    typ="многоадресный делегат" if "MULTICAST" in name else "событие" if name.startswith("DECLARE_EVENT") else "одноадресный делегат"
                    text=f"Объявляет {typ}. Аргументы объявления — {sig}. Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата."
                elif name=="DECLARE_LOG_CATEGORY_EXTERN":
                    text=f"Объявляет внешнюю категорию журнала. Аргументы задают имя категории, порог по умолчанию и предел подробности при компиляции — {sig}. Для самой записи сообщения требуется отдельный вызов журналирования."
                if text:
                    text+="\n"+"\n".join(f"{fp}:{n}  {r}" for fp,n,r in references[name])
            if not text and name.startswith("operator"):
                op=name[len("operator"):].strip()
                pattern=r"\boperator\s*"+re.escape(op)+r"\s*\("
                if re.search(pattern,raw):
                    tail=" ".join(lines[line-1:line+5]).split(";",1)[0].split("{",1)[0]
                    if (m:=re.search(r"\)\s*(?:(?:const|override|final|noexcept)\s*)*=\s*(delete|default|0)\s*$",tail)):
                        text={"delete":"Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.","default":"Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.","0":"Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта."}[m[1]]
            if not text and kind=="prototype" and name in raw:
                chunk=" ".join(lines[line-1:line+6]).split(";",1)[0].split("{",1)[0]
                if re.search(re.escape(name)+r"\s*\([^;{}]*?\)\s*(?:const\s*)?PURE_VIRTUAL\s*\(",chunk):
                    text="Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103."
            if text:yield sid,line,"Явное объявление",zlib.compress(text.encode(),3)
    # Stage rows so that a cursor scanning flow is never modified mid-iteration.
    db.execute("create temp table found(id integer primary key,last int,mode text,description blob)")
    db.executemany("insert into found values(?,?,?,?)",rows())
    db.execute("insert or ignore into flow select * from found")
    db.commit()
    print("Контракты",db.execute("select count(*) from found").fetchone()[0])
if __name__=="__main__":
    main()

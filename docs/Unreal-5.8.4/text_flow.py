"""Recover difficult named definitions whose exact Ctags ranges contain macros."""
from collections import defaultdict
from functools import lru_cache
from pathlib import Path
import re
import sqlite3
import zlib
from extend_flow_links import ROOT, decl_args, result_type, compatible

def steps(lines,start):
    output=[]
    block_comment=False
    for i,raw in enumerate(lines,start):
        s=raw.strip()
        if block_comment:
            if "*/" not in s:continue
            s=s.partition("*/")[2].strip()
            block_comment=False
        while s.startswith("/*"):
            if "*/" not in s:
                block_comment=True
                s=""
                break
            s=s.partition("*/")[2].strip()
        if not s or s.startswith("//") or s in ("{","}","};"):continue
        prefix={"return":"Возвращает","if":"Условие в исходнике","else":"Альтернативная ветвь","for":"Цикл","while":"Условие цикла","case":"Ветка","switch":"Выбор ветви","throw":"Исключение"}.get(re.split(r"[\s(;]",s,1)[0],"Строка реализации")
        if s.startswith("#"):prefix="Директива препроцессора"
        output.append(f"{i} {prefix} — {s}")
    return "\n".join(output) or f"{start} Тело не содержит отдельных строк операций."

def main(ranges):
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma src.mmap_size=1073741824")
    db.execute("pragma main.mmap_size=1073741824")
    db.execute("attach database ? as bounds",(str(Path(ranges).resolve(strict=True)),))
    engine=Path(db.execute("select value from src.info where key='engine'").fetchone()[0])
    new=[]
    linked=[]
    for fid,path in db.execute("""select distinct f.id,f.path from src.symbol s join src.file f on f.id=s.file_id
          left join flow b on b.symbol_id=s.rowid where s.kind='function' and f.language='C++' and b.symbol_id is null"""):
        spans=defaultdict(set)
        at_line=defaultdict(set)
        for n,name,scope,sig,end in db.execute("select line,name,scope,signature,last from bounds.ranges where path=?",(path,)):
            spans[n,name,scope,sig].add(end)
            at_line[n].add((name,sig))
        data=(engine/path).read_bytes()
        lines=data.decode("utf-16" if data.startswith((b"\xff\xfe",b"\xfe\xff")) else "utf-8-sig","replace").split("\n")
        for i,n,name,scope,sig,ret in db.execute("""select s.rowid,s.line,s.name,s.scope,s.signature,s.result from src.symbol s left join flow b on b.symbol_id=s.rowid
                where s.file_id=? and s.kind='function' and b.symbol_id is null""",(fid,)):
            ends=spans.get((n,name,scope,sig),())
            if len(ends)!=1 or len(at_line[n])!=1:continue
            end=next(iter(ends))
            if not 0<n<=end<=len(lines):continue
            chunk=lines[n-1:end]
            last=re.sub(r"//.*","",chunk[-1]).strip().rstrip(";").strip()
            if not last.endswith("}"):continue
            if name.startswith("__anon"):
                if not sig.strip().startswith("(") or not re.search(r"\[[^]]*\]\s*\(",chunk[0]):continue
                body="\n".join(chunk).partition("{")
                if not body[1] or not body[0].strip():continue
            else:
                if not sig.lstrip().startswith("("):continue
                nm=re.escape(name).replace(r"\ ",r"\s*")
                start=re.search(r"(?<!\w)"+nm+r"\s*\(",chunk[0])
                if not start:continue
                body="\n".join(chunk)[start.end():].partition("{")
                if not body[1] or ";" in body[0] or "}" in body[0] or ")" not in body[0]:continue
            if re.search(r"\)\s*(?:noexcept\s*)?:(?!:)",body[0]):continue
            first=n+body[0].count("\n")
            text=steps(body[2].rsplit("}",1)[0].split("\n"),first)
            new.append((i,end,"Текст тела в диапазоне Ctags",zlib.compress(text.encode(),3)))
            if scope and not name.startswith("__anon"):
                linked.append((i,fid,scope,name,sig,ret))
    db.executemany("insert or ignore into flow values(?,?,?,?)",new)
    # Require unique matching definition in the owner's module, including definitions without a recovered body.
    for target,fid,scope,name,sig,ret in linked:
        owned=db.execute("select module from src.file where id=?",(fid,)).fetchone()[0]
        if not owned:continue
        defs=[]
        decls=[]
        for i,kind,s,r in db.execute("""select s.rowid,s.kind,s.signature,s.result from src.symbol s join src.file f on f.id=s.file_id
              where s.name=? and s.scope=? and f.module=? and f.language='C++'""",(name,scope,owned)):
            if decl_args(s)!=decl_args(sig) or not compatible(result_type(ret),result_type(r)):continue
            if kind=="function":defs.append(i)
            elif kind=="prototype":decls.append(i)
        if defs==[target]:
            db.executemany("insert or ignore into link select ?,?,'method' where not exists(select 1 from flow where symbol_id=?)",((i,target,i) for i in decls))
    db.commit()
    print("Тела с макросами",len(new))
if __name__=="__main__":
    import sys
    main(sys.argv[1])

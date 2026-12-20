"""Recover lambda bodies within enclosing expressions and classify explicit declarations."""
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import re
import sqlite3
import sys
import tempfile
import zlib
import build_flow as base

def init(ranges):
    base.init(ranges)
    global Q, Cursor
    import tree_sitter as ts, tree_sitter_cpp as cpp
    Cursor=ts.QueryCursor
    Q=ts.Query(ts.Language(cpp.language()),"(lambda_expression) @item")
    base.DB.execute("attach database ? as fx",(str(base.ROOT/"flow.sqlite"),))

def decl_contract(raw,name,lang):
    # Refuse to skip an intervening definition, comment or another declaration.
    m=re.search(rb'(?<![\w])'+re.escape(name.encode())+rb'\s*\(',raw)
    if not m:return None
    depth=1
    end=None
    for t in re.finditer(rb'//[^\n]*|/\*[\s\S]*?\*/|"(?:\\.|[^"\\])*"|[()]',raw[m.end():]):
        if t[0]==b"(":depth+=1
        if t[0]==b")":
            depth-=1
            if depth==0:
                end=m.end()+t.end();break
    if end is None:return None
    after=raw[end:]
    if lang=="C++":
        v=re.match(rb'\s*(?:(?:const|override|final|noexcept|volatile|&&|&)\s*)*=\s*(0|default|delete)\s*;',after)
        if v:
            return {b"0":"Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.",b"default":"Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.",b"delete":"Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо."}[v[1]]
    elif lang=="C#" and re.match(rb'\s*;',after):
        prefix=raw[:m.start()]
        if re.search(rb'\bextern\b',prefix):return "Объявлен внешний метод C#. Управляемого тела в этом объявлении нет."
        if re.search(rb'\bdelegate\b',prefix):return "Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик."
        if re.search(rb'\babstract\b',prefix):return "Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип."
    return None

def batch_run(files):
    out=[]
    for fid,path,lang in files:
        unresolved=base.DB.execute("""select s.rowid,s.name,s.line,s.kind,s.signature,s.result from symbol s
           left join fx.flow b on b.symbol_id=s.rowid left join fx.link l on l.symbol_id=s.rowid
           where file_id=? and b.symbol_id is null and l.symbol_id is null""",(fid,)).fetchall()
        if not unresolved:continue
        raw=(base.ENGINE/path).read_bytes().removeprefix(b"\xef\xbb\xbf")
        if raw.startswith((b"\xff\xfe",b"\xfe\xff")):raw=raw.decode("utf-16").encode()
        lines=raw.split(b"\n")
        lambdas=defaultdict(list)
        if lang=="C++" and any(n.startswith("__anon") for _,n,*_ in unresolved):
            tree=base.PARSERS[lang].parse(raw)
            for x in Cursor(Q).captures(tree.root_node).get("item",[]):
                body=base.field(x,"body")
                if body is not None:
                    lambdas[x.start_point.row+1].append((x,body))
                    if body.start_point.row!=x.start_point.row:
                        lambdas[body.start_point.row+1].append((x,body))
        spans=defaultdict(set)
        if lambdas or any(n.startswith("__anon") for _,n,*_ in unresolved):
            for line,name,last in base.RANGES.execute("select line,name,last from ranges where path=?",(path,)):
                spans[line,name].add(last)
        for sid,name,n,kind,sig,ret in unresolved:
            if name.startswith("__anon") and lang=="C++":
                ends=spans.get((n,name),set())
                if len(ends)!=1:continue
                end=next(iter(ends))
                cs=[(x,b) for x,b in lambdas[n] if b.end_point.row+1==end]
                offset=1
                if not cs:
                    chunk=b"\n".join(lines[n-1:end])
                    snippet=base.PARSERS[lang].parse(chunk)
                    cs=[(x,base.field(x,"body")) for x in Cursor(Q).captures(snippet.root_node).get("item",[]) if x.start_point.row==0 and base.field(x,"body") is not None and x.end_point.row+n==end]
                    offset=n
                if not cs:
                    chunk=b"\n".join(lines[n-1:end])
                    if chunk.lstrip().startswith(b"{"):
                        probe=base.PARSERS[lang].parse(b"void __atlas__() "+chunk)
                        pair=base.find_def(probe.root_node,"__atlas__")
                        if pair and pair[1].end_point.row+n==end and pair[1].text.rstrip().endswith(b"}"):
                            body=pair[1]
                            txt=base.render(body,n,lang,ret)
                            out.append((sid,end,"Тело лямбды"+(" с фрагментами" if body.has_error else ""),zlib.compress(txt.encode(),3)))
                            continue
                if len(cs)>1:
                    def normalized(v):return re.sub(rb"\s+",b"",v)
                    cs=[(x,b) for x,b in cs if (d:=base.field(x,"declarator")) is not None and (p:=base.field(d,"parameters")) is not None and normalized(p.text)==normalized(sig.encode())]
                if len(cs)==1:
                    x,b=cs[0]
                    capture=base.field(x,"captures")
                    txt=(f"{offset+x.start_point.row} Захват лямбды — {base.syntax(capture)}\n" if capture else "")+base.render(b,offset,lang,ret)
                    out.append((sid,end,"Лямбда AST"+(" с фрагментами" if b.has_error else ""),zlib.compress(txt.encode(),3)))
                continue
            if kind in ("prototype","method","function"):
                # The first line must identify this particular declaration.
                if name.encode() not in lines[n-1]:continue
                chunk=b"\n".join(lines[n-1:n+24])
                reason=decl_contract(chunk,name,lang)
                if reason:out.append((sid,n,"Явное объявление",zlib.compress(reason.encode(),3)))
    return out

def main():
    ranges=Path(sys.argv[1]).resolve()
    root=base.ROOT
    src=sqlite3.connect(root/"catalog.sqlite")
    files=list(src.execute("select id,path,language from file f where language in ('C++','C#') and exists(select 1 from symbol where file_id=f.id) order by id"))
    if "--lambdas" in sys.argv:
        src.execute("attach database ? as fx",(str(root/"flow.sqlite"),))
        ids={r[0] for r in src.execute("select distinct file_id from symbol s left join fx.flow b on b.symbol_id=s.rowid where s.name glob '__anon*' and s.kind='function' and b.symbol_id is null")}
        files=[f for f in files if f[0] in ids]
    with tempfile.TemporaryDirectory() as tmp:
        target=Path(tmp)/"extra.db"
        dest=sqlite3.connect(target)
        dest.execute("create table extra(id integer primary key,last integer,mode text,description blob)")
        with ProcessPoolExecutor(12,initializer=init,initargs=(ranges,)) as pool:
            jobs=(files[i:i+48] for i in range(0,len(files),48))
            for i,rows in enumerate(pool.map(batch_run,jobs,buffersize=32)):
                dest.executemany("insert into extra values(?,?,?,?)",rows)
                if i%400==0:print("recovery",i*48,len(files),flush=True)
        dest.commit();dest.close()
        db=sqlite3.connect(root/"flow.sqlite")
        db.execute("attach database ? as ext",(str(target),))
        db.execute("insert or ignore into flow select * from ext.extra")
        db.commit()
        print("recovered",db.execute("select count(*) from ext.extra").fetchone()[0])
        db.close()
if __name__=="__main__":
    main()

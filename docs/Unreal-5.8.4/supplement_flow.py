"""Inspect unresolved source rows in whole-file context and inventory matching macros."""
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import re
import sqlite3
import sys
import tempfile
import zlib
import build_flow as base

def init(ranges,names):
    base.init(ranges)
    global Q, Cursor, WANTED
    import tree_sitter as ts
    import tree_sitter_cpp as cpp,tree_sitter_python as py,tree_sitter_c_sharp as cs
    Cursor=ts.QueryCursor
    Q={k:ts.Query(ts.Language(m.language())," ".join("("+kind+") @item" for kind in kinds)) for k,m,kinds in [
        ("C++",cpp,["function_definition","lambda_expression"]),("Python",py,["function_definition","lambda"]),
        ("C#",cs,["method_declaration","operator_declaration","constructor_declaration","destructor_declaration","conversion_operator_declaration","local_function_statement","lambda_expression"])]}
    WANTED=set(names)
    base.DB.execute("attach database ? as fx",(str(base.ROOT/"flow.sqlite"),))

MACRO=re.compile(rb"(?m)^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)\(([^)\n]*)\)[ \t]*([^\n]*)")
def clean(n):return re.sub(r"\s+","",n)
def recover(files):
    records=[]; macros=[]
    for fid,path,lang in files:
        raw=(base.ENGINE/path).read_bytes().removeprefix(b"\xef\xbb\xbf")
        if raw.startswith((b"\xff\xfe",b"\xfe\xff")):raw=raw.decode("utf-16").encode()
        raw=raw.replace(b"\r\n",b"\n")
        if lang=="C++":
            prior=0;line=1
            for m in MACRO.finditer(raw):
                name=m[1].decode()
                if name not in WANTED:continue
                line+=raw.count(b"\n",prior,m.start());prior=m.start()
                end=m.end()
                while end<len(raw) and raw[end-1:end]==b"\\":
                    end=raw.find(b"\n",end+1)
                    if end<0:end=len(raw);break
                macros.append((fid,line,name,m[2].decode(errors="replace"),raw[m.start(3):end].decode(errors="replace")))
        unresolved=base.DB.execute("""select s.rowid,s.name,s.line,s.kind,s.signature,s.result from symbol s
            left join fx.flow b on b.symbol_id=s.rowid left join fx.link l on l.symbol_id=s.rowid
            where s.file_id=? and b.symbol_id is null and l.symbol_id is null""",(fid,)).fetchall()
        if not unresolved:continue
        tree=base.PARSERS[lang].parse(raw)
        byline=defaultdict(list)
        for node in Cursor(Q[lang]).captures(tree.root_node).get("item",[]):
            body=base.field(node,"body")
            if body is None:continue
            if node.type in ("lambda_expression","lambda"):
                byline[node.start_point.row+1,"$lambda"].append((node,body))
            else:
                d=base.field(node,"name") or base.field(node,"declarator")
                while d is not None and (inner:=base.field(d,"declarator")) is not None:d=inner
                if d is not None and (inner:=base.field(d,"name")) is not None:d=inner
                if d is not None:byline[d.start_point.row+1,clean(base.syntax(d))].append((node,body))
        for sid,name,n,kind,sig,ret in unresolved:
            candidates=byline.get((n,"$lambda" if name.startswith("__anon") else clean(name)),[])
            if len(candidates)!=1:continue
            node,body=candidates[0]
            text=base.render(body,1,lang,ret)
            capture=base.field(node,"captures")
            if capture:text=f"{n} Захват лямбды — {base.syntax(capture)}\n"+text
            ctor=next((x for x in node.named_children if x.type in ("field_initializer_list","constructor_initializer")),None)
            if ctor:text=f"{ctor.start_point.row+1} Инициализирует — {base.syntax(ctor)}\n"+text
            records.append((sid,body.end_point.row+1,"AST файла"+(" с фрагментами" if body.has_error else ""),zlib.compress(text.encode(),3)))
    return records,macros

def main():
    ranges=Path(sys.argv[1]).resolve()
    src=sqlite3.connect(base.ROOT/"catalog.sqlite");src.execute("attach database ? as fx",(str(base.ROOT/"flow.sqlite"),))
    # Restrict the macro inventory to symbol names the catalog still cannot explain.
    names={n for n, in src.execute("select distinct s.name from symbol s left join fx.flow b on b.symbol_id=s.rowid left join fx.link l on l.symbol_id=s.rowid where b.symbol_id is null and l.symbol_id is null") if n.isidentifier()}
    files=list(src.execute("select id,path,language from file where language!='' order by id"));src.close()
    with tempfile.TemporaryDirectory() as work:
        staging=Path(work)/"stage.db";stage=sqlite3.connect(staging)
        stage.executescript("create table extra(id integer primary key,last int,mode text,description blob);create table macros(file_id int,line int,name text,params text,replacement text);")
        with ProcessPoolExecutor(12,initializer=init,initargs=(ranges,names)) as pool:
            jobs=(files[i:i+48] for i in range(0,len(files),48))
            for i,(rows,macros) in enumerate(pool.map(recover,jobs,buffersize=32)):
                stage.executemany("insert into extra values(?,?,?,?)",rows)
                stage.executemany("insert into macros values(?,?,?,?,?)",macros)
                if i%500==0:print("whole files",i*48,len(files),flush=True)
        stage.commit();stage.close()
        db=sqlite3.connect(base.ROOT/"flow.sqlite")
        db.execute("attach database ? as ext",(str(staging),))
        db.executescript("insert or ignore into flow select * from ext.extra;drop table if exists macro;create table macro as select * from ext.macros;create index macro_name on macro(name);")
        print("extra",db.execute("select count(*) from ext.extra").fetchone()[0],"macros",db.execute("select count(*) from macro").fetchone()[0])
        db.close()
if __name__=="__main__":main()

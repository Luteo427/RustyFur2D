"""Match definitions that directly include the declaration's header."""
from collections import defaultdict
from functools import lru_cache
from pathlib import Path
import re
import sqlite3
from extend_flow_links import ROOT, decl_args, result_type, compatible

def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma cache_size=-98304")
    db.execute("pragma src.cache_size=-65536")
    db.execute("pragma temp.cache_size=-65536")
    engine=Path(db.execute("select value from src.info where key='engine'").fetchone()[0])
    @lru_cache(maxsize=256)
    def includes(p):
        return {s.decode(errors="replace").replace("\\","/") for s in re.findall(rb'(?m)^[ \t]*#[ \t]*include[ \t]+["<]([^"\n>]+)[">]',(engine/p).read_bytes())}
    total=0
    for mod, in db.execute("select distinct module from src.file where language='C++'"):
        defs=defaultdict(list)
        unresolved=[]
        basenames=defaultdict(set)
        for (p,) in db.execute("select path from src.file where module=? and language='C++'",(mod,)):
            basenames[p.rsplit("/",1)[-1]].add(p)
        for i,p,scope,name,sig,ret,kind,mode,target in db.execute("""select s.rowid,f.path,s.scope,s.name,s.signature,s.result,s.kind,b.mode,l.target
            from src.file f join src.symbol s on s.file_id=f.id left join flow b on b.symbol_id=s.rowid
            left join link l on l.symbol_id=s.rowid where f.language='C++' and f.module=? and s.kind in ('function','prototype')""",(mod,)):
            if kind=="function" and mode and mode!="Явное объявление" and p.lower().endswith((".cpp",".cc",".c",".cxx",".mm",".inl")):
                defs[scope,name,decl_args(sig)].append((i,p,result_type(ret)))
            elif kind=="prototype" and not mode and not target and p.lower().endswith((".h",".hpp",".hxx",".hh")):
                unresolved.append((i,p,scope,name,sig,ret))
        linked=[]
        for i,p,scope,name,sig,ret in unresolved:
            candidates=[]
            for j,dp,dr in defs.get((scope,name,decl_args(sig)),()):
                if not compatible(result_type(ret),dr):continue
                for header in includes(dp):
                    if header.rsplit("/",1)[-1]!=p.rsplit("/",1)[-1]:continue
                    paths=[f for f in basenames[p.rsplit("/",1)[-1]] if f==header or f.endswith("/"+header)]
                    if paths==[p]:
                        candidates.append(j)
                        break
            if len(candidates)==1:linked.append((i,candidates[0],"include"))
        db.executemany("insert into link values(?,?,?)",linked)
        total+=len(linked)
    db.commit()
    print("По прямому включению",total)
if __name__=="__main__":
    main()

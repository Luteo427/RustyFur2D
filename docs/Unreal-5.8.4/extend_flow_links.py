"""Resolve additional declarations using include files and explicit namespace imports."""
from collections import defaultdict
from functools import lru_cache
from pathlib import Path
import re
import sqlite3
from link_flow import ROOT,signature

def decl_args(s):
    return signature(re.sub(r"\b(?:class|struct|enum)\s+(?=[\w:])","",s))
def result_type(s):
    return re.sub(r"\s+","",re.sub(r"\b(?:[A-Z_0-9]+_API|static|inline|virtual|FORCEINLINE|constexpr|struct|class|enum|typename)\b:?\s*","",s))
def compatible(a,b):
    if a==b:return True
    # A qualified nested return type often appears only on the definition.
    return bool(a and b and (a.endswith("::"+b) or b.endswith("::"+a)))

def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma cache_size=-98304")
    db.execute("pragma src.cache_size=-65536")
    db.execute("pragma temp.cache_size=-65536")
    engine=Path(db.execute("select value from src.info where key='engine'").fetchone()[0])
    @lru_cache(maxsize=256)
    def includes(p):
        raw=(engine/p).read_bytes()
        uses={s.decode() for s in re.findall(rb'(?m)^[ \t]*using[ \t]+namespace[ \t]+([\w:]+)[ \t]*;',raw)}
        headers={s.decode(errors="replace").replace("\\","/") for s in re.findall(rb'(?m)^[ \t]*#[ \t]*include[ \t]*["<]([^"\n>]+)[">]',raw)}
        return uses,headers
    def included(p,headers):
        return any(p==h or p.endswith("/"+h) for h in headers)
    sql="""select s.rowid,f.path,f.module,s.scope,s.name,s.signature,s.result,s.kind,b.symbol_id is not null,l.target
         from src.symbol s join src.file f on f.id=s.file_id left join flow b on b.symbol_id=s.rowid
         left join link l on l.symbol_id=s.rowid where f.language='C++' and f.module=? and s.kind in ('function','prototype')"""
    names=[r[0] for r in db.execute("select distinct module from src.file where language='C++'")]
    for mod in names:
        if not mod:continue
        defs=defaultdict(list);protos=[]
        for i,p,m,scope,name,sig,ret,kind,has,target in db.execute(sql,(mod,)):
            if kind=="prototype":
                if not target and not has:protos.append((i,p,scope,name,sig,ret))
                continue
            key=(scope.rsplit("::",1)[-1],name,decl_args(sig))
            defs[key].append((i,p,scope,result_type(ret),has))
        new=[]
        for i,p,scope,name,sig,ret in protos:
            candidates=defs.get((scope.rsplit("::",1)[-1],name,decl_args(sig)),[])
            if len(candidates)!=1:continue
            target,dp,ds,dr,has=candidates[0]
            if not has or not compatible(result_type(ret),dr):continue
            if ds==scope and scope:
                why="method"
            elif ds and scope.endswith("::"+ds):
                prefix=scope[:-(len(ds)+2)]
                uses,headers=includes(dp)
                if prefix not in uses or not included(p,headers):continue
                why="namespace"
            elif not ds and not scope and Path(p).stem==Path(dp).stem and included(p,includes(dp)[1]):
                why="header"
            else:continue
            new.append((i,target,why))
        db.executemany("insert or ignore into link values(?,?,?)",new)
    db.commit()
    print(list(db.execute("select match,count(*) from link group by match")))
if __name__=="__main__":
    main()

"""Locate available implementation evidence through byte-identical copies of headers."""
from collections import defaultdict
from pathlib import Path
import hashlib
import sqlite3

ROOT=Path(__file__).resolve().parent
def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma src.mmap_size=1073741824")
    db.execute("pragma main.mmap_size=1073741824")
    db.execute("pragma cache_size=-98304")
    engine=Path(db.execute("select value from src.info where key='engine'").fetchone()[0])
    names=defaultdict(list)
    for i,p in db.execute("select id,path from src.file where language='C++'"):
        if p.lower().endswith((".h",".hpp",".hh",".hxx",".inl")):
            names[p.rsplit("/",1)[-1]].append((i,p))
    db.execute("drop table if exists copy_evidence")
    db.execute("create table copy_evidence(symbol_id integer,target integer,header integer,primary key(symbol_id,target)) without rowid")
    for candidates in names.values():
        if len(candidates)<2:continue
        sizes=defaultdict(list)
        for i,p in candidates:sizes[(engine/p).stat().st_size].append((i,p))
        for same_size in sizes.values():
            if len(same_size)<2:continue
            groups=defaultdict(list)
            for i,p in same_size:groups[hashlib.sha256((engine/p).read_bytes()).digest()].append(i)
            for ids in groups.values():
                if len(ids)<2:continue
                concrete=defaultdict(list)
                missing=[]
                for fid in ids:
                    for sid,line,scope,name,sig,ret,link,mode in db.execute("""select s.rowid,s.line,s.scope,s.name,s.signature,s.result,l.target,b.mode
                        from src.symbol s left join link l on l.symbol_id=s.rowid left join flow b on b.symbol_id=s.rowid where file_id=? and kind='prototype'""",(fid,)):
                        key=line,scope,name,sig,ret
                        if link:concrete[key].append((link,fid))
                        elif not mode:missing.append((sid,key))
                for sid,key in missing:
                    db.executemany("insert or ignore into copy_evidence values(?,?,?)",((sid,target,fid) for target,fid in concrete[key]))
    db.commit()
    print("Копии заголовков",db.execute("select count(distinct symbol_id),count(*) from copy_evidence").fetchone())
if __name__=="__main__":
    main()

"""Preserve checked same-scope uses when no implementation can be selected."""
from collections import defaultdict
from pathlib import Path
import re
import sqlite3
import zlib

ROOT=Path(__file__).resolve().parent
# Limit this evidence to simple calls that are the expression of one AST step.
CALL=re.compile(r"^(\d+)\s+(Вызывает|Возвращает)\s+(?P<this>this\s*->\s*)?(?P<scope>(?:[A-Za-z_]\w*::)*)(?P<name>[A-Za-z_]\w*)\s*\(")
def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma src.mmap_size=1073741824")
    db.execute("pragma main.mmap_size=1073741824")
    db.execute("pragma cache_size=-98304")
    db.execute("pragma src.cache_size=-65536")
    db.executescript("drop table if exists usage;create table usage(module text,scope text,name text,caller integer,line integer,step text);")
    gaps=defaultdict(set)
    for mod,scope,name in db.execute("""select f.module,s.scope,s.name from src.symbol s join src.file f on f.id=s.file_id
          left join flow b on b.symbol_id=s.rowid left join link l on l.symbol_id=s.rowid
          left join src.behavior h on h.symbol_id=s.rowid where f.language='C++' and f.module!='' and b.symbol_id is null and l.symbol_id is null
          and h.symbol_id is null and trim(s.comment)=''"""):
        if name.isidentifier():
            gaps[mod,name].add(scope)
    used=defaultdict(set)
    items=[]
    for sid,mod,scope,owner,body in db.execute("""select b.symbol_id,f.module,s.scope,s.name,b.description from flow b
          join src.symbol s on s.rowid=b.symbol_id join src.file f on f.id=s.file_id where f.language='C++' and b.mode!='Явное объявление'"""):
        for step in zlib.decompress(body).decode().splitlines():
            match=CALL.match(step)
            if not match:continue
            name=match["name"]
            scopes=gaps.get((mod,name))
            if not scopes:continue
            qual=match["scope"].removesuffix("::") or scope
            if qual not in scopes or (owner==name and scope==qual):continue
            key=(mod,qual,name)
            if sid in used[key] or len(used[key])>=4:continue
            used[key].add(sid)
            items.append((*key,sid,int(match[1]),step))
        if len(items)>=2048:
            db.executemany("insert into usage values(?,?,?,?,?,?)",items)
            items.clear()
    db.executemany("insert into usage values(?,?,?,?,?,?)",items)
    db.execute("create index usage_key on usage(module,scope,name)")
    db.commit()
    print("Контексты вызова",db.execute("select count(*) from usage").fetchone()[0])
if __name__=="__main__":
    import sys
    import tempfile
    from text_flow import main as recover_macro_bodies
    ranges=Path(sys.argv[1]) if len(sys.argv)>1 else Path(tempfile.gettempdir())/"ue584-behavior"/"ranges.sqlite"
    if ranges.is_file():
        recover_macro_bodies(ranges)
    main()

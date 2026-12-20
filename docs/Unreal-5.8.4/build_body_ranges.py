"""Collect verified Ctags end lines for the symbols in the existing snapshot."""
import collections
import concurrent.futures
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
from build_catalog import MACROS, OUT

def run(job):
    files,lang,folder,i,exe,engine=job
    listing=folder/f"{i}.list"
    listing.write_text("\n".join(files)+"\n",encoding="utf-8")
    args=[exe,"--options=NONE","--sort=no","--output-format=json","--fields=+neS-P","--kinds-C++=fp","--kinds-C#=m","--kinds-Python=fm","--language-force="+lang,"--options="+str(folder/"ue.ctags"),"-f","-","-L",str(listing)]
    raw=subprocess.run(args,cwd=engine,capture_output=True,check=True)
    records=[]
    for line in raw.stdout.splitlines():
        t=json.loads(line.decode("utf-8","replace"))
        if t.get("_type")=="tag" and t.get("end") and t["kind"] not in ("prototype","macro"):
            records.append((t["path"].replace("\\","/"),t["line"],t["name"],t.get("scope",""),t.get("signature",""),t["end"]))
    return records

def main():
    db=sqlite3.connect(OUT/"catalog.sqlite")
    engine=db.execute("select value from info where key='engine'").fetchone()[0]
    modules={r[0].upper()+"_API" for r in db.execute("select name from module")}
    grouped=collections.defaultdict(list)
    for path,lang in db.execute("select path,language from file f where exists(select 1 from symbol where file_id=f.id and kind not in ('prototype','macro')) order by f.id"):
        grouped[lang].append(path)
    target=Path(sys.argv[2])
    dest=sqlite3.connect(target)
    dest.execute("create table ranges(path text,line integer,name text,scope text,signature text,last integer)")
    with tempfile.TemporaryDirectory() as work,concurrent.futures.ThreadPoolExecutor(10) as pool:
        folder=Path(work)
        (folder/"ue.ctags").write_text("\n".join("-I "+x for x in MACROS.split(",")+sorted(modules)),encoding="utf-8")
        batches=[(paths[i:i+200],lang) for lang,paths in grouped.items() for i in range(0,len(paths),200)]
        jobs=((paths,lang,folder,i,sys.argv[1],engine) for i,(paths,lang) in enumerate(batches))
        for i,rows in enumerate(pool.map(run,jobs,buffersize=24)):
            dest.executemany("insert into ranges values(?,?,?,?,?,?)",rows)
            if i%50==0:
                dest.commit()
                print(i,len(batches),flush=True)
    dest.execute("create index range_path on ranges(path)")
    dest.commit()
    print("ranges",dest.execute("select count(*) from ranges").fetchone()[0])
if __name__=="__main__":
    main()

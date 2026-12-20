"""Rebuild the local source index with Universal Ctags 6.1 and ripgrep."""
import argparse
import collections
import concurrent.futures
import json
from pathlib import Path
import re
import sqlite3
import subprocess
import tempfile

OUT = Path(__file__).resolve().parent
EXT = {s: "C++" for s in ".h .hh .hpp .hxx .cpp .cc .cxx .c .inl .ipp .usf .ush .hlsl".split()}
EXT.update({".cs": "C#", ".py": "Python"})
ROOTS = ["Source", "Shaders", "Plugins", "Platforms", "Programs", "Build", "Config"]
MACROS = "UFUNCTION+,UPROPERTY+,USTRUCT+,UCLASS+,UENUM+,UMETA+,UPARAM+,UINTERFACE+,GENERATED_BODY+,GENERATED_UCLASS_BODY+,UE_DEPRECATED+,UE_NODISCARD,FORCEINLINE,FORCEINLINE_DEBUGGABLE,UE_INLINE"
SKIP = re.compile(r"^(?:UFUNCTION|UE_DEPRECATED|UE_NODISCARD|template\s*<|\[\[)")
def doc(lines, n):
    i = n - 2
    attrs = []
    while i >= 0 and SKIP.match(lines[i].strip()):
        attrs.append(lines[i].strip())
        i -= 1
    end = i
    if i >= 0 and lines[i].rstrip().endswith("*/"):
        while i >= 0 and "/*" not in lines[i] and end-i < 180:
            i -= 1
        if i >= 0 and lines[i].lstrip().startswith("/*"):
            block = "\n".join(lines[i:end+1]).strip()[2:-2]
            return "\n".join(re.sub(r"^\s*\*?\s?", "", t) for t in block.splitlines()).strip(), "\n".join(reversed(attrs))
    while i >= 0 and lines[i].lstrip().startswith("//"):
        i -= 1
    return "\n".join(t.strip().lstrip("/").strip() for t in lines[i+1:end+1]), "\n".join(reversed(attrs))

def parse(job):
    language, paths, tmp, macros, exe, engine = job
    cmd = [exe, "--options=NONE", "--sort=no", "--output-format=json", "--fields=+nSa-P", "--kinds-C++=fp", "--kinds-C#=m", "--kinds-Python=fm", "--language-force="+language, "--options="+str(tmp.parent/"ue.ctags"), "-f", "-", "-L", str(tmp)]
    tmp.write_text("\n".join(paths)+"\n", encoding="utf-8")
    run = subprocess.run(cmd, cwd=engine, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if run.returncode:
        raise RuntimeError(run.stderr.decode(errors="replace")[-2000:])
    result = []
    previous = None
    for raw in run.stdout.splitlines():
        t = json.loads(raw.decode("utf-8","replace"))
        if t.get("_type") != "tag" or "line" not in t:
            continue
        path = t["path"].replace("\\","/")
        if path != previous:
            lines = (engine/path).read_bytes().decode("utf-8-sig","replace").splitlines()
            previous = path
        n = t["line"]
        comment, attr = doc(lines, n)
        result.append((path,n,t.get("scope",""),t["name"],t.get("signature",""),t.get("typeref","").removeprefix("typename:"),t["kind"],t.get("access",""),comment,attr))
    return result, run.stderr.decode(errors="replace")

def descriptor(path):
    data = path.read_text(encoding="utf-8-sig")
    # Keep quoted strings intact while removing JSON comments and trailing commas.
    pattern = r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/|,(?=\s*[}\]])'
    return json.loads(re.sub(pattern, lambda m: m[0] if m[0][0]=='"' else "", data, flags=re.S))

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("engine", type=Path)
    ap.add_argument("ctags")
    a = ap.parse_args()
    engine = a.engine.resolve()
    version = json.loads((engine/"Build/Build.version").read_text())
    if (version["MajorVersion"],version["MinorVersion"],version["PatchVersion"]) != (5,8,4):
        raise SystemExit("Expected Unreal Engine 5.8.4")
    files = subprocess.check_output(["rg","--files","--hidden","--no-ignore","-g","!Intermediate/","-g","!Binaries/","-g","!Saved/","-g","!obj/","-g","!bin/",*ROOTS],cwd=engine).decode("utf-8").replace("\\","/").splitlines()
    files.sort()
    rules = [(p.rsplit("/",1)[-1][:-9],p) for p in files if p.lower().endswith(".build.cs")]
    candidates = collections.defaultdict(list)
    for name,path in rules:
        candidates[path.rsplit("/",1)[0]].append(name)
    modules = {parent: " / ".join(sorted(names)) for parent,names in candidates.items()}
    mods = sorted({name for name,path in rules})
    macros = MACROS + "," + ",".join(sorted(set(x.upper()+"_API" for x in mods)))
    dst = OUT/"catalog.building.sqlite"
    if dst.exists():
        raise SystemExit("Temporary database already exists: "+str(dst))
    db = sqlite3.connect(dst)
    db.executescript("""
    PRAGMA journal_mode=OFF;
    PRAGMA synchronous=OFF;
    CREATE TABLE file(id INTEGER PRIMARY KEY,path TEXT UNIQUE,module TEXT,language TEXT);
    CREATE TABLE symbol(file_id INTEGER,line INTEGER,scope TEXT,name TEXT COLLATE NOCASE,signature TEXT,result TEXT,kind TEXT,access TEXT,comment TEXT,attributes TEXT);
    CREATE TABLE module(name TEXT,path TEXT);
    CREATE TABLE plugin(path TEXT PRIMARY KEY,descriptor TEXT);
    CREATE TABLE info(key TEXT PRIMARY KEY,value TEXT);
    CREATE TABLE warning(message TEXT);
    """)
    db.executemany("insert into module values(?,?)",rules)
    db.executemany("insert into info values(?,?)",[("engine",str(engine)),("version",json.dumps(version))])
    paths = collections.defaultdict(list)
    ids = {}
    for p in files:
        if p.lower().endswith(".uplugin"):
            db.execute("insert into plugin values(?,?)",(p,json.dumps(descriptor(engine/p),ensure_ascii=False)))
        lang = EXT.get(Path(p).suffix.lower(),"")
        parent = p.rpartition("/")[0]
        while parent and parent not in modules:
            parent = parent.rpartition("/")[0]
        m = p.rsplit("/",1)[-1][:-9] if p.lower().endswith(".build.cs") else modules.get(parent,"")
        ids[p] = db.execute("insert into file(path,module,language) values(?,?,?)",(p,m,lang)).lastrowid
        if lang:
            paths[lang].append(p)
    db.commit()
    print("Source files",sum(map(len,paths.values())),"rules",len(rules),flush=True)
    with tempfile.TemporaryDirectory() as work, concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        (Path(work)/"ue.ctags").write_text("\n".join("-I "+x for x in macros.split(",")), encoding="utf-8")
        jobs = ((lang,ps[i:i+100],Path(work)/f"{k}-{i}.lst",macros,a.ctags,engine) for k,(lang,ps) in enumerate(paths.items()) for i in range(0,len(ps),100))
        for index,(rows,warnings) in enumerate(pool.map(parse,jobs,buffersize=12)):
            db.executemany("insert into symbol values(?,?,?,?,?,?,?,?,?,?)",((ids[r[0]],*r[1:]) for r in rows))
            for w in set(warnings.splitlines()):
                if "Notice: No options" not in w:
                    db.execute("insert into warning values(?)",(w,))
            if index%100==0:
                db.commit()
                print("Batches",index,flush=True)
    db.executescript("CREATE INDEX symbol_name ON symbol(name); CREATE INDEX symbol_file ON symbol(file_id); CREATE INDEX file_module ON file(module);")
    print("Symbols",db.execute("select count(*) from symbol").fetchone()[0],flush=True)
    db.close()
    dst.replace(OUT/"catalog.sqlite")

if __name__=="__main__":
    main()

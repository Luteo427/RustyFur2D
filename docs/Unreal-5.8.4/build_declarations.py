"""Index literal Unreal reflection declarations and shipped configuration assignments."""
from bisect import bisect_right
from collections import defaultdict, Counter
import json
from pathlib import Path
import re
import sqlite3
import subprocess
from build_catalog import doc

out=Path(__file__).resolve().parent
native=sqlite3.connect(out/"catalog.sqlite")
rt=sqlite3.connect(out/"runtime.sqlite")
engine=Path(native.execute("select value from info where key='engine'").fetchone()[0])
sections=["UFUNCTION · исходник","UPROPERTY · исходник","UCLASS · исходник","USTRUCT · исходник","UENUM · исходник","UINTERFACE · исходник","Конфигурация","Аннотации без разбора"]
rt.executemany("delete from item where section=?",[(s,) for s in sections])
headers=subprocess.check_output(["rg","-l","--no-ignore","-g","*.h","-g","*.hpp","-g","!Intermediate/","-g","!Binaries/",r"^\s*U(FUNCTION|PROPERTY|CLASS|STRUCT|ENUM|INTERFACE)\s*\(","Source","Plugins","Platforms"],cwd=engine).decode().replace("\\","/").splitlines()
start=re.compile(r"^[ \t]*(U(?:FUNCTION|PROPERTY|CLASS|STRUCT|ENUM|INTERFACE))[ \t]*\(",re.M)
tokens=re.compile(r'''//[^\n]*|/\*[\s\S]*?\*/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[(){};]''')
def delimit(text,begin,annotation):
    depth=1 if annotation else 0
    for m in tokens.finditer(text,begin,min(len(text),begin+32768)):
        token=m[0]
        if token=="(":
            depth+=1
        elif token==")":
            depth-=1
            if annotation and depth==0:
                return m.end()
        elif not annotation and depth==0 and token in (";","{"):
            return m.start()
    return None

def add(sec,name,desc,detail):
    rt.execute("insert into item values(?,?,?,?)",(sec,name,desc,json.dumps(detail,ensure_ascii=False,indent=2)))
summary=Counter()
for file in headers:
    f=native.execute("select id,module from file where path=?",(file,)).fetchone()
    if not f:
        continue
    text=(engine/file).read_bytes().decode("utf-8-sig","replace")
    lines=text.splitlines()
    offsets=[m.start() for m in re.finditer("\n",text)]
    symbols=defaultdict(list)
    for n,scope,name in native.execute("select line,scope,name from symbol where file_id=?",(f[0],)):
        symbols[n].append((scope,name))
    for m in start.finditer(text):
        line=bisect_right(offsets,m.start())+1
        def unresolved(reason):
            summary[reason]+=1
            add("Аннотации без разбора",m[1],reason,{"файл":file,"строка":line,"контекст":"\n".join(lines[line-1:line+5])})
        end=delimit(text,m.end(),True)
        if end is None:
            unresolved("незамкнутая аннотация")
            continue
        declaration_start=end
        terminator=re.match(r"[ \t]*;",text[end:end+40])
        if terminator:
            declaration_start+=terminator.end()
        declend=delimit(text,declaration_start,False)
        if declend is None:
            unresolved("без конца объявления")
            continue
        macro=m[1]
        attr=text[m.start():end].strip()
        decl=text[declaration_start:declend].strip()
        line=bisect_right(offsets,m.start())+1
        endline=bisect_right(offsets,declend)+1
        if not decl or endline-line>100:
            unresolved("пустое или многострочное >100")
            continue
        desc,_=doc(lines,line)
        name=""
        if macro=="UFUNCTION":
            for n in range(line,endline+1):
                for scope,sym in symbols[n]:
                    if re.search(r"\b"+re.escape(sym)+r"\s*\(",decl):
                        name=scope+"::"+sym if scope else sym
                        break
                if name:
                    break
            if not name:
                names=re.findall(r"\b([A-Za-z_]\w*)\s*\(",re.sub(r"//[^\n]*|/\*[\s\S]*?\*/","",decl))
                name=next((x for x in names if not x.isupper()),"")
        elif macro=="UPROPERTY":
            before=re.split(r"(?<![=<>!])=|(?<!:):(?!:)",decl)[0]
            before=re.sub(r"\[[^\]]*\]\s*$","",before.strip())
            names=re.findall(r"[A-Za-z_]\w*",before)
            name=names[-1] if names else ""
        else:
            names=re.search(r"(?:class|struct|enum(?:\s+class)?)\s+(?:\w+_API\s+)?([A-Za-z_]\w*)",decl)
            name=names[1] if names else ""
        detail={"модуль":f[1],"файл":file,"строка":line,"аннотация":attr,"объявление":decl}
        add(macro+" · исходник",name or file+":"+str(line),desc,detail)
        summary[macro]+=1
for path, in native.execute("select path from file where path like '%.ini'"):
    if not (path.startswith("Config/") or "/Config/" in path):
        continue
    raw=(engine/path).read_bytes()
    text=raw.decode("utf-16" if raw.startswith((b"\xff\xfe",b"\xfe\xff")) else "utf-8-sig","replace")
    section=""
    comments=[]
    for n,line in enumerate(text.splitlines(),1):
        line=line.strip()
        if line.startswith((";","#")):
            comments.append(line[1:].strip())
            continue
        if line.startswith("[") and line.endswith("]"):
            section=line[1:-1]
        elif section and "=" in line:
            key,value=line.split("=",1)
            key=key.strip()
            if key:
                add("Конфигурация",key,"\n".join(comments),{"секция":section,"файл":path,"строка":n,"значение в файле":value})
                summary["назначения INI"]+=1
        comments=[]
rt.commit()
print(summary)

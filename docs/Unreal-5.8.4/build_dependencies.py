"""Index literal and computed build-rule operations with their source locations."""
from collections import defaultdict
from pathlib import Path
import re
import subprocess
import sys

engine=Path(sys.argv[1])
out=Path(__file__).resolve().parent/"dependencies"
out.mkdir(exist_ok=True)
paths=sorted(subprocess.check_output(["rg","--files","--hidden","--no-ignore","--iglob","*.build.cs","-g","!Intermediate/","-g","!Binaries/","Source","Shaders","Plugins","Platforms","Programs","Build","Config"],cwd=engine).decode().replace("\\","/").splitlines(),key=lambda p:(p.rsplit("/",1)[-1].lower(),p))
# Preserve line positions when stripping comments.
def uncomment(m):
    if m[0].startswith('"'):
        return m[0]
    return re.sub(r"[^\n]"," ",m[0])
strings=r'"(?:\\.|[^"\\])*"'
stripper=re.compile(strings+r'|//[^\n]*|/\*[\s\S]*?\*/')
operation=re.compile(r"\b(PublicDependencyModuleNames|PrivateDependencyModuleNames|DynamicallyLoadedModuleNames|PublicIncludePathModuleNames|PrivateIncludePathModuleNames|CircularlyReferencedDependentModules)\s*\.\s*(AddRange|Add|Remove)\s*\(")
tokens=re.compile(strings+r"|[()]")
quoted=re.compile(r'"([A-Za-z0-9_]+)"')
anchors=defaultdict(list)
records=[]
for i,p in enumerate(paths):
    name=p.rsplit("/",1)[-1][:-9]
    page=f"{i//32+1:03}.md"
    anchor=f"m{i+1}"
    anchors[name].append((page,anchor))
    raw=(engine/p).read_bytes()
    text=stripper.sub(uncomment,raw.decode("utf-16" if raw.startswith((b"\xff\xfe",b"\xfe\xff")) else "utf-8-sig","replace"))
    ops=[]
    for m in operation.finditer(text):
        depth=1
        for t in tokens.finditer(text,m.end()):
            if t[0]=="(":
                depth+=1
            if t[0]==")":
                depth-=1
            if not depth:
                expr=text[m.end():t.start()].strip()
                names=quoted.findall(expr)
                remainder=quoted.sub("",expr)
                simple=not re.sub(r"\b(?:new|string)\b|[\[\]{},\s]","",remainder)
                ops.append((m[1]+"."+m[2],text.count("\n",0,m.start())+1,names if simple else [],expr))
                break
    records.append((name,p,page,anchor,ops))
index=["# Зависимости модулей","","Операции добавления и удаления имён модулей извлечены из Build.cs. Публичные зависимости доступны интерфейсу модуля, приватные используются его реализацией. IncludePathModuleNames открывает пути включения. DynamicallyLoadedModuleNames перечисляет модули для динамической загрузки. Условные ветки правил могут относиться к разным платформам и конфигурациям. Для проверки условия указана строка операции в файле.","","| Модуль | Файл правил | Операции |","| --- | --- | ---: |"]
pages={}
rev=defaultdict(set)
for name,p,page,anchor,ops in records:
    for op,n,names,expr in ops:
        if not op.endswith(".Remove"):
            for target in names:
                rev[target].add((name,page,anchor))
def mdname(name):
    targets=anchors.get(name,[])
    if len(targets)==1:
        page,anchor=targets[0]
        return f"[{name}]({page}#{anchor})"
    return name
for name,p,page,anchor,ops in records:
    lines=pages.setdefault(page,["# Правила модулей","","[Указатель](README.md)",""])
    index.append(f"| [{name}]({page}#{anchor}) | {p} | {len(ops)} |")
    lines.extend([f'<a id="{anchor}"></a>',"",f"## {name}","",p,""])
    for op,n,names,expr in ops:
        data=", ".join(mdname(target) for target in names) if names else chr(96)*2+" "+" ".join(expr.split())+" "+chr(96)*2
        lines.append(f"- Строка {n}, {op} — {data}")
    if not ops:
        lines.append("Прямые операции над проверенными списками в этом файле не найдены.")
    if name in rev:
        lines.extend(["","На это имя ссылаются правила других модулей","",", ".join(f"[{other}]({page2}#{anchor2})" for other,page2,anchor2 in sorted(rev[name]))])
    lines.append("")
for page,lines in pages.items():
    (out/page).write_text("\n".join(lines)+"\n",encoding="utf-8")
(out/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print("Rules",len(paths),"operations",sum(len(r[-1]) for r in records))

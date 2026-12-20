"""Index literal Slate command registrations, including their declared keyboard chords."""
from collections import defaultdict
from pathlib import Path
import re
import sqlite3
import subprocess
import sys

out=Path(__file__).resolve().parent
engine=Path(sys.argv[1])
db=sqlite3.connect(out/"reference.sqlite")
localized={}
for path,key,ru in db.execute("select path,key,ru from entry where namespace like 'UICommands.%'"):
    localized[path.replace("\\","/"),key]=ru
regex=r"^[ \t]*UI_COMMAND(?:_EXT)?\s*\("
files=subprocess.check_output(["rg","-l","--no-ignore","-g","*.cpp","-g","*.h","-g","!Intermediate/",regex,"Source","Plugins","Platforms"],cwd=engine).decode().replace("\\","/").splitlines()
start=re.compile(regex,re.M)
token=re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*[\s\S]*?\*/|[(),]')
bt=chr(96)
def ident(txt):
    return bt*2+" "+" ".join(txt.split())+" "+bt*2
folder=out/"bindings"
folder.mkdir(exist_ok=True)
index=["# Регистрация команд Slate","","По одному разделу на исходный файл. Приведены имя команды, текст действия, подсказка, тип действия и выражение сочетания клавиш. Пустой FInputChord означает, что в этом месте регистрация не задаёт клавишу. Пользовательские привязки и условия доступности проверяются отдельно.",""]
count=0
for i,file in enumerate(sorted(files),1):
    raw=(engine/file).read_bytes().decode("utf-8-sig","replace")
    page=[f"# {Path(file).name}","","[Все файлы](README.md)","",ident(file),""]
    entries=0
    for m in start.finditer(raw):
        fields=[]
        last=m.end()
        depth=0
        for t in token.finditer(raw,last):
            if t[0]=="(":
                depth+=1
            if t[0]==")":
                if not depth:
                    fields.append(raw[last:t.start()].strip())
                    break
                depth-=1
            elif t[0]=="," and depth==0:
                fields.append(raw[last:t.start()].strip())
                last=t.end()
        if "_EXT" in m[0]:
            fields=fields[2:]
        if len(fields)<5:
            continue
        key,label,tip,action,*chord=fields
        key=key.strip('"')
        if key=="ToolCommandInfo" and label=="ToolName":
            continue
        line=raw.count("\n",0,m.start())+1
        context=file+"("+str(line)+")"
        desc=localized.get((context,key+"_ToolTip")) or tip.strip('"')
        title=localized.get((context,key)) or label.strip('"')
        page.extend(["## "+ident(key),"",title,"",desc,"","Тип — "+ident(action)+". Привязка — "+ident(", ".join(chord))+".","",ident(file+":"+str(line)),""])
        entries+=1
    if entries:
        name=f"{i:04d}.md"
        (folder/name).write_text("\n".join(page),encoding="utf-8")
        index.append(f"- [{file}]({name}) — {entries}")
        count+=entries
(folder/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print("Registrations",count)

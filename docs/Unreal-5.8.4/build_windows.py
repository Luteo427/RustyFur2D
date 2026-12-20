"""Document direct registrations of tabs and settings sections in the editor sources."""
from collections import defaultdict
from pathlib import Path
import re
import subprocess
import sys
engine=Path(sys.argv[1])
folder=Path(__file__).resolve().parent/"windows"
folder.mkdir(exist_ok=True)
keys="RegisterNomadTabSpawner|RegisterTabSpawner|RegisterSettings"
files=subprocess.check_output(["rg","-l","--no-ignore","-g","*.cpp","-g","*.h","-g","!Intermediate/",r"(->|\.)\s*("+keys+r")\s*\(","Source","Plugins","Platforms"],cwd=engine).decode().replace("\\","/").splitlines()
lex=re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*[\s\S]*?\*/|[(),;]')
start=re.compile(r"(?:->|\.)\s*("+keys+r")\s*\(")
def args(text,begin):
    depth=0
    vals=[]
    last=begin
    for t in lex.finditer(text,begin,min(len(text),begin+16000)):
        if t[0]=="(":
            depth+=1
        elif t[0]==")":
            if depth==0:
                vals.append(text[last:t.start()].strip())
                return vals,t.end()
            depth-=1
        elif t[0]=="," and depth==0:
            vals.append(text[last:t.start()].strip())
            last=t.end()
    return [],begin
bt=chr(96)
def ident(text):
    return bt*2+" "+" ".join(text.split())+" "+bt*2
names={"RegisterNomadTabSpawner":"Свободно размещаемая вкладка","RegisterTabSpawner":"Вкладка менеджера раскладки","RegisterSettings":"Раздел настроек"}
data=defaultdict(list)
for path in sorted(files):
    text=(engine/path).read_bytes().decode("utf-8-sig","replace")
    for m in start.finditer(text):
        op=m[1]
        fields,end=args(text,m.end())
        if len(fields)<(5 if op=="RegisterSettings" else 2):
            continue
        line=text.count("\n",0,m.start())+1
        details=[]
        if op=="RegisterSettings":
            head=" / ".join(fields[:3])
            labels=["Контейнер","Категория","Раздел","Отображаемое название","Описание","Объект или представление"]
        else:
            head=fields[0]
            labels=["Идентификатор вкладки","Обработчик создания","Условие открытия"]
            # Chain setters belong to this spawner only while they immediately follow the call.
            cursor=end
            while (setter:=re.match(r"\s*\.\s*(Set[A-Za-z_]+)\s*\(",text[cursor:cursor+180])):
                arguments,after=args(text,cursor+setter.end())
                if after<=cursor+setter.end():
                    break
                details.append((setter[1],", ".join(arguments)))
                cursor=after
        if not head:
            continue
        props=list(zip(labels,fields))+details
        data[op,path].append((head,line,props))
index=["# Окна и настройки редактора","","Справочник прямых вызовов регистрации в исходниках. У вкладки показаны идентификатор, обработчик создания и распознанные параметры. У настроек — контейнер, категория, раздел и объект или виджет. Символьные выражения оставлены в исходном виде. Возможность открыть вкладку зависит от загрузки модуля и условий редактора.",""]
counts=defaultdict(int)
for i,((op,path),rows) in enumerate(sorted(data.items()),1):
    page=["# "+names[op],"","[Все регистрации](README.md)","",ident(path),""]
    index.append(f"- [{names[op]} · {path}]({i:04d}.md) — {len(rows)}")
    for head,line,props in rows:
        page.extend(["## "+ident(head),"",ident(path+":"+str(line)),""])
        page.extend("- "+label+" — "+ident(value) for label,value in props)
        page.append("")
    counts[op]+=len(rows)
    (folder/f"{i:04d}.md").write_text("\n".join(page),encoding="utf-8")
(folder/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print(dict(counts))

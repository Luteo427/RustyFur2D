"""Compare UnrealBuildTool JsonExport results for Editor and Game."""
import json
from pathlib import Path
import sys
root=Path(__file__).resolve().parent/"targets"
root.mkdir(exist_ok=True)
project=Path(sys.argv[1])
targets={n:json.loads((project/(n+".json")).read_bytes()) for n in ("UnrealEditor","UnrealGame")}
names=sorted({m for t in targets.values() for m in t["Modules"] if m!="AtlasReflection"},key=str.lower)
page_for={m:(f"{i//32+1:03}.md",f"m{i+1}") for i,m in enumerate(names)}
def link(n):
    if n not in page_for:
        return n
    page,anchor=page_for[n]
    return f"[{n}]({page}#{anchor})"
props={"PublicDependencyModules":"Публичные зависимости","PrivateDependencyModules":"Приватные зависимости","DynamicallyLoadedModules":"Динамически загружаемые модули","PublicIncludePathModules":"Публичные пути включения модулей","PrivateIncludePathModules":"Приватные пути включения модулей","CircularlyReferencedModules":"Объявленные циклические ссылки","ForceIncludeModules":"Принудительно включённые модули"}
index=["# Графы сборки UnrealEditor и UnrealGame","","UnrealBuildTool вычислил правила для Win64 Development в одном контрольном проекте. Слева в таблицах — общая часть, справа — зависимости конкретной цели. Отсутствие модуля у цели отмечено в указателе. Наличие модуля в графе сборки само по себе не подтверждает его загрузку при старте. Вспомогательный модуль экспортёра исключён.","","| Модуль | UnrealEditor | UnrealGame |","| --- | --- | --- |"]
pages={}
for m in names:
    page,anchor=page_for[m]
    lines=pages.setdefault(page,["# Сравнение целей","","[Указатель](README.md)",""])
    editor=targets["UnrealEditor"]["Modules"].get(m,{})
    game=targets["UnrealGame"]["Modules"].get(m,{})
    index.append("| "+link(m)+" | "+("да" if editor else "—")+" | "+("да" if game else "—")+" |")
    lines.extend([f'<a id="{anchor}"></a>',"",f"## {m}","",(editor or game)["Rules"],"","| Вид связи | В обеих целях | Только UnrealEditor | Только UnrealGame |","| --- | --- | --- | --- |"])
    for k,label in props.items():
        a=set(editor.get(k,[])); b=set(game.get(k,[]))
        if a or b:
            lines.append("| "+label+" | "+" | ".join(", ".join(link(x) for x in sorted(v) if x!="AtlasReflection") or "—" for v in (a&b,a-b,b-a))+" |")
    lines.append("")
for page,lines in pages.items():
    (root/page).write_text("\n".join(lines)+"\n",encoding="utf-8")
(root/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print("Engine modules",len(names),[(k,len(set(t['Modules'])-{'AtlasReflection'})) for k,t in targets.items()])

"""Write a linked map of the official versioned documentation."""
import json
from pathlib import Path
import sys
from urllib.parse import quote

out=Path(__file__).resolve().parent/"topics"
out.mkdir(exist_ok=True)
toc=json.loads(Path(sys.argv[1]).read_bytes())
assert toc["application"]["version"]=="5.8"
labels=["Новые возможности и изменения версий","Начало работы","Основные понятия","Ресурсы и импорт","Построение миров","Графика, освещение и рендеринг","Инструменты искусственного интеллекта","Визуальные эффекты","Практика игрового программирования","Визуальное программирование Blueprint","Программирование на C++","Игровые системы","Мобильная разработка","Анимация персонажей и объектов","Моушн-дизайн","Пользовательские интерфейсы","Звук","Медиа","Производственный процесс","Тестирование и оптимизация","Упаковка и выпуск","Примеры и учебные проекты","Материалы команды Epic","Python API","Blueprint API","C++ API","Справочник узлов"]
def nodes(node,depth=0):
    title=node["title"].replace("[",r"\[").replace("]",r"\]")
    url="https://dev.epicgames.com/documentation/unreal-engine/"+quote(node["slug"],safe="/-_.")+"?application_version=5.8"
    yield "  "*depth+"- ["+title+"]("+url+")"
    for sub in node.get("sub_entries",[]):
        yield from nodes(sub,depth+1)
sections=toc["entries"][0]["sub_entries"]
assert len(sections)==len(labels)
index=["# Официальные руководства по областям движка","","Навигация по дереву Epic Developer Community с выбранной версией 5.8. Ссылки открывают оригинальные руководства, примеры и справочники. Внутренние разделы отдельных API могут иметь собственную навигацию.",""]
total=0
for i,(section,title) in enumerate(zip(sections,labels),1):
    page=list(nodes(section))
    total+=len(page)
    index.append(f"- [{title}]({i:02}.md) — {len(page)}")
    (out/f"{i:02}.md").write_text("\n".join(["# "+title,"","[Все разделы](README.md)","",*page,""]),encoding="utf-8")
(out/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")
print("Entries",total)

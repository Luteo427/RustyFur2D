"""Index Blueprint palette membership, preserving repeated names and each context's own metadata."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sqlite3
import sys
out=Path(__file__).resolve().parent
saved=Path(sys.argv[1])/"Saved"
docs=out/"contexts"
docs.mkdir(exist_ok=True)
db=sqlite3.connect(out/"palettes.sqlite")
db.executescript("""drop table if exists card; drop table if exists membership;
create table card(id integer primary key,name text collate nocase,description text,details text);
create table membership(context text,card_id integer,occurrences integer,primary key(context,card_id));
""")
cache={}
base=Counter()
index=["# Контексты палитры Blueprint","","Все полученные действия доступны в поиске по разделам Blueprint с названием класса. Для Actor, Pawn и LevelScriptActor сохранён штатный экспорт с метаданными контактов, где они присутствуют. Для ActorComponent, UserWidget и AnimInstance сохранены названия, категории и подсказки из меню соответствующего Blueprint. Это меню действий, анимационные машины состояний и контекстные предложения при протягивании провода имеют собственные правила.","","| Контекст | Действия | Различные пути меню | Вхождения сверх Actor по имени |","| --- | ---: | ---: | ---: |"]
class Pairs(list):
    pass
def get(obj,key):
    return next(v for k,v in obj if k==key)
def convert(v):
    if isinstance(v,Pairs):
        if len(set(k for k,_ in v))!=len(v):
            return [{k:convert(t)} for k,t in v]
        return {k:convert(t) for k,t in v}
    if isinstance(v,list):
        return list(map(convert,v))
    return v
def entries(context):
    if context in ("Actor","Pawn","LevelScriptActor"):
        obj=json.loads((saved/"Commandlets"/(context+".json")).read_bytes(),object_pairs_hook=Pairs)
        actions=get(get(get(obj,context),"Palette"),"ActionSet")
        rows=get(actions,"Actions")
        assert len(rows)==get(actions,"ActionCount")
        for name,val in rows:
            yield name,convert(val)
    else:
        with (saved/("palette-"+context+".jsonl")).open(encoding="utf-8") as file:
            for line in file:
                x=json.loads(line)
                name="|".join(s for s in (x["category"],x["name"]) if s)
                yield name,{"Tooltip":x["tooltip"]}
for context in ("Actor","Pawn","LevelScriptActor","ActorComponent","UserWidget","AnimInstance"):
    histogram=Counter()
    ids=Counter()
    for name,obj in entries(context):
        details=json.dumps(obj,ensure_ascii=False,indent=2)
        digest=hashlib.sha256((name+"\0"+details).encode()).digest()
        if digest not in cache:
            cache[digest]=db.execute("insert into card(name,description,details) values(?,?,?)",(name,obj.get("Tooltip",""),details)).lastrowid
        ids[cache[digest]]+=1
        histogram[name]+=1
    assert histogram,context
    if context=="Actor":
        base=histogram
    extras=histogram-base
    missing=base-histogram
    db.executemany("insert into membership values(?,?,?)",[(context,i,count) for i,count in ids.items()])
    index.append(f"| [{context}]({context}.md) | {sum(histogram.values())} | {len(histogram)} | {sum(extras.values())} |")
    page=["# Палитра "+context,"","[Все контексты](README.md)","",f"Получено {sum(histogram.values())} действий по {len(histogram)} различным путям меню. Повторы сохранены в числе вхождений. Для сравнения с Actor использована пара из пути категории и имени действия. Совпадение имени само по себе не подтверждает совпадение контактов.","","## Состав по категориям","","| Категория | Действия |","| --- | ---: |"]
    cats=Counter()
    for name,count in histogram.items():
        parts=name.split("|")
        cat=parts[1] if len(parts)>2 else parts[0]
        cats[cat]+=count
    page.extend(f"| {k} | {n} |" for k,n in sorted(cats.items()))
    if context!="Actor":
        for title,rows in [("Дополнительные вхождения относительно Actor",extras),("Вхождения, присутствующие только в Actor или чаще встречающиеся в Actor",missing)]:
            page.extend(["","## "+title,""])
            if not rows:
                page.append("Нет.")
            else:
                page.extend("- "+chr(96)*2+" "+n+" "+chr(96)*2+" × "+str(count) for n,count in sorted(rows.items()))
    (docs/(context+".md")).write_text("\n".join(page)+"\n",encoding="utf-8")
    print(context,sum(histogram.values()),len(histogram),sum(extras.values()),flush=True)
db.executescript("create index card_name on card(name); create index membership_card on membership(card_id,context);")
db.commit()
db.close()
(docs/"README.md").write_text("\n".join(index)+"\n",encoding="utf-8")

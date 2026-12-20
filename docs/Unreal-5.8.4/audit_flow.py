"""Publish coverage for the native catalog and check the symbol-to-body mapping."""
from collections import Counter, defaultdict
import csv
import gzip
from pathlib import Path
import sqlite3
import uuid

ROOT = Path(__file__).resolve().parent
LABELS = ["Собственное тело", "Связь с телом", "Семантика объявления", "Краткий разбор", "Комментарий", "Одноимённый макрос", "Открыто", "Несколько тел", "Место вызова"]
def main():
    db = sqlite3.connect(ROOT / "flow.sqlite")
    db.execute("attach database ? as src", (str(ROOT / "catalog.sqlite"),))
    db.execute("pragma src.mmap_size=1073741824")
    db.execute("pragma main.mmap_size=1073741824")
    db.execute("pragma cache_size=-128000")
    if db.execute("pragma main.integrity_check").fetchone()[0] != "ok":
        raise RuntimeError("Нарушена целостность базы разборов")
    dangling = db.execute("""select count(*) from link l left join flow b on b.symbol_id=l.target
        left join src.symbol s on s.rowid=l.symbol_id where s.rowid is null or b.symbol_id is null""").fetchone()[0]
    if dangling:
        raise RuntimeError(f"Связей без целевой записи: {dangling}")
    for table in ("variant","native_handler","copy_evidence"):
        if db.execute(f"""select count(*) from {table} l left join flow b on b.symbol_id=l.target left join src.symbol s on s.rowid=l.symbol_id
            where s.rowid is null or b.symbol_id is null""").fetchone()[0]:
            raise RuntimeError(f"Недействительная связь в {table}")
    macro_names = {n for n, in db.execute("select distinct name from macro")}
    variants = {i for i, in db.execute("select distinct symbol_id from variant")}
    counts = [Counter(), Counter()]
    open_groups=Counter()
    usage_keys=set(db.execute('select distinct module,scope,name from usage'))
    observed_calls=0
    copied={i for i, in db.execute("select distinct symbol_id from copy_evidence")}
    open_copies=0
    modules = defaultdict(Counter)
    query = """select s.rowid,f.module,f.path,s.line,s.scope,s.name,s.signature,s.kind,
       b.mode,l.target,t.mode,h.symbol_id,length(trim(coalesce(s.comment,'')))
       from src.symbol s join src.file f on f.id=s.file_id
       left join flow b on b.symbol_id=s.rowid left join link l on l.symbol_id=s.rowid
       left join flow t on t.symbol_id=l.target left join src.behavior h on h.symbol_id=s.rowid
       order by s.rowid"""
    with gzip.open(ROOT / "Открытые-записи.tsv.gz","wt",encoding="utf-8",newline="") as stream:
        writer=csv.writer(stream,delimiter="\t")
        writer.writerow(["ID","Статус","Модуль","Файл","Строка","Область","Имя","Сигнатура","Тип"])
        for sid,mod,path,line,scope,name,sig,kind,mode,target,tmode,short,comment in db.execute(query):
            if (tmode or mode)=="Вхождение вызова":
                k=8
            elif (tmode or mode) == "Явное объявление":
                k=2
            elif target:
                k=1
            elif mode:
                k=0
            elif sid in variants:
                k=7
            elif short is not None:
                k=3
            elif comment:
                k=4
            elif name in macro_names:
                k=5
            else:
                k=6
            counts[0][k]+=1
            if short is None and not comment:
                counts[1][k]+=1
                modules[mod or "Без модуля"][k]+=1
                if k==6:
                    if sid in copied:
                        open_copies+=1
                    open_groups["Сторонние зависимости" if "/thirdparty/" in ("/"+path).lower() else "Другие каталоги",kind]+=1
                    if (mod,scope,name) in usage_keys:
                        observed_calls+=1
                if k in (5,6,7):
                    writer.writerow([sid,LABELS[k],mod,path,line,scope,name,sig,kind])
    def num(x): return f"{x:,}".replace(","," ")
    lines=["# Проверка покрытия записей исходного кода","",
        "Единица учёта — строка индекса символов. Объявление, определение и перегрузки могут иметь отдельные строки. Вторая колонка чисел ограничена записями без исходного комментария и без ранее сохранённого краткого разбора.","",
        "| Результат | Весь индекс | Первоначально только сигнатура или координаты |","| --- | ---: | ---: |"]
    for k,label in enumerate(LABELS):
        lines.append(f"| {label} | {num(counts[0][k])} | {num(counts[1][k])} |")
    lines.extend([f"| **Всего** | **{num(sum(counts[0].values()))}** | **{num(sum(counts[1].values()))}** |","",
        "Одноимённый макрос означает совпадение имени с определением в поставке. Какое определение выберет препроцессор, зависит от единицы трансляции и флагов сборки. «Открыто» означает, что использованные способы разбора и связывания пока не установили реализацию. Для строк «Несколько тел» поиск выдаёт определения с совместимыми сигнатурами в том же модуле и области видимости. Эти строки тоже включены в реестр. Все три группы доступны построчно в [реестре TSV в gzip](Открытые-записи.tsv.gz).","","## Первоначальные пробелы по модулям","",
        "| Модуль | Собственное тело | Связь с телом | Семантика объявления | Одноимённый макрос | Открыто | Несколько тел | Место вызова |","| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"])
    position=lines.index("## Первоначальные пробелы по модулям")
    lines[position:position]=["## Что известно об открытых записях","","Для "+num(observed_calls)+" строк категории «Открыто» в карточке также показан фактический вызов одноимённой функции из той же области или с явным квалификатором. Выбор конкретной перегрузки остаётся открытым. Для "+num(open_copies)+" строк открытой группы найдено связанное определение в другой части поставки через побайтово идентичную копию заголовка.","","| Расположение | Вид записи индексатора | Количество |","| --- | --- | ---: |"]+[f"| {group} | {kind} | {num(n)} |" for (group,kind),n in sorted(open_groups.items())]+[""]
    appendix=ROOT/"Неоднозначные-определения.md"
    if appendix.is_file():
        pos=lines.index("## Что известно об открытых записях")+1
        lines[pos:pos]=["","[Разбор открытых строк с меткой function или method по координатам исходника](Неоднозначные-определения.md)"]
    for mod,c in sorted(modules.items(),key=lambda m:m[0].casefold()):
        lines.append("| "+mod+" | "+" | ".join(num(c[k]) for k in (0,1,2,5,6,7,8))+" |")
    (ROOT/"Покрытие-разборов.md").write_text("\n".join(lines)+"\n",encoding="utf-8")
    token=uuid.uuid4().hex
    db.execute("create table if not exists info(key text primary key,value text)")
    for schema in ("main","src"):
        db.execute(f"insert or replace into {schema}.info values('flow_snapshot_id',?)",(token,))
    db.commit()
    print("\n".join(lines[:14]))
if __name__=="__main__":
    from duplicate_flow import main as find_copies
    find_copies()
    main()

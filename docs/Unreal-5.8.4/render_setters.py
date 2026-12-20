"""Expand the member lists used to define atmosphere, cloud and fog setters."""
from pathlib import Path
import re
import sqlite3
import zlib
ROOT=Path(__file__).resolve().parent
def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("create table if not exists origin(symbol_id integer primary key,file_id integer,line integer,last integer)")
    engine=Path(db.execute("select value from src.info where key='engine'").fetchone()[0])
    for component,macro in [("SkyAtmosphereComponent","USKYATMOSPHERE"),("ExponentialHeightFogComponent","UEXPONENTIALHEIGHTFOG"),("VolumetricCloudComponent","CLOUD")]:
        p="Source/Runtime/Engine/Private/Components/"+component+".cpp"
        fid=db.execute("select id from src.file where path=?",(p,)).fetchone()[0]
        lines=(engine/p).read_text("utf-8-sig").splitlines()
        owner="U"+component
        if macro=="CLOUD":
            definition=next(i for i,s in enumerate(lines) if s.startswith("#define CLOUD_DECLARE_BLUEPRINT_SETFUNCTION"))
            start=definition+1
            while start<len(lines) and not lines[start].startswith("CLOUD_DECLARE_BLUEPRINT_SETFUNCTION("):start+=1
        else:
            definition=next(i for i,s in enumerate(lines) if s.startswith("#define "+macro+"_VARIABLE(") and i+1<len(lines) and "::Set##Name" in lines[i+1])
            start=next(i+1 for i,s in enumerate(lines) if s.startswith("#define "+macro+"_VARIABLES_WITH_SETFUNCTION "))
        end=definition
        while end+1<len(lines) and lines[end].rstrip().endswith(chr(92)):end+=1
        for ix in range(start,len(lines)):
            match=re.match(r"\s*"+macro+r"(?:_DECLARE_BLUEPRINT_SETFUNCTION|_VARIABLE)\(([^)]*)\)",lines[ix])
            if not match:break
            args=[v.strip() for v in match[1].split(",")]
            field=args[-1];name="Set"+field
            rows=list(db.execute("""select s.rowid,s.line from src.symbol s join src.file f on f.id=s.file_id
                   left join flow b on b.symbol_id=s.rowid left join link l on l.symbol_id=s.rowid where s.name=? and s.scope=? and f.module='Engine'
                   and s.kind='prototype' and b.symbol_id is null and l.symbol_id is null""",(name,owner)))
            if len(rows)!=1:continue
            if macro=="CLOUD":
                desc=f"Проверяет AreDynamicDataChangesAllowed() и отличие {field} от NewValue. Если оба условия выполнены, записывает NewValue в {field} и вызывает MarkRenderStateDirty(). В остальных случаях оставляет поле и состояние рендеринга без изменений."
            else:
                guard=f"Проверяет, отличается ли новое значение от {field}."
                if macro=="USKYATMOSPHERE":
                    guard+=" Изменение требует AreDynamicDataChangesAllowed()."
                    change="Для FLinearColor вызывает GetClamped(0.0f, 1e38f). Для прочих типов шаблон SkyAtmosphereGetClamped возвращает переданное значение." if args[0]=="FLinearColor" else "Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение."
                    stream="UseSkyAtmosphereStateStream"
                else:
                    change="Записывает переданное значение напрямую."
                    stream="UseExponentialHeightFogStateStream"
                desc=f"{guard} При выполнении проверки обновляет поле. {change} В сборке WITH_STATE_STREAM_ACTOR при включённом {stream} передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty()."
            sid,lin=rows[0]
            text=f"{p}:{ix+1} Элемент списка — {lines[ix].strip().rstrip(chr(92)).strip()}\n{p}:{definition+1}–{end+1} {desc}"
            db.execute("insert into flow values(?,?,?,?)",(sid,lin,"Реализация в макросе",zlib.compress(text.encode(),3)))
            db.execute("insert into origin values(?,?,?,?)",(sid,fid,definition+1,end+1))
    db.commit()
    print("Сеттеры",db.execute("select count(*) from origin").fetchone()[0])
if __name__=="__main__":
    main()

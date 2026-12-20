"""Identify source variants for declarations and contracts for reflected events."""
from collections import defaultdict
from pathlib import Path
import re
import sqlite3
import zlib
from extend_flow_links import ROOT, decl_args, result_type, compatible

def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma cache_size=-98304")
    db.execute("pragma src.cache_size=-65536")
    db.execute("pragma temp.cache_size=-65536")
    db.execute("drop table if exists native_handler")
    db.execute("create table native_handler(symbol_id integer primary key,target integer)")
    db.execute("drop table if exists variant")
    db.execute("create table variant(symbol_id integer,target integer,primary key(symbol_id,target)) without rowid")
    db.execute("create table if not exists info(key text primary key,value text)")
    db.execute("delete from info where key='flow_snapshot_id'")
    sql="""select s.rowid,f.path,s.scope,s.name,s.signature,s.result,s.kind,b.mode,l.target,s.attributes,s.line
        from src.file f join src.symbol s on s.file_id=f.id left join flow b on b.symbol_id=s.rowid
        left join link l on l.symbol_id=s.rowid where f.language='C++' and f.module=? and s.scope!=''"""
    for mod, in db.execute("select distinct module from src.file where module!=''"):
        defs=defaultdict(list)
        unresolved=[]
        contracts=[]
        events=[]
        for i,path,scope,name,sig,ret,kind,mode,target,attr,line in db.execute(sql,(mod,)):
            if kind=="function" and mode and mode!="Явное объявление":
                defs[scope,name,decl_args(sig)].append((i,result_type(ret),path))
            elif kind=="prototype" and not target and (not mode or (mode=="Явное объявление" and attr)):
                if not mode:
                    unresolved.append((i,scope,name,sig,ret))
                if re.search(r"\bBlueprintImplementableEvent\b", attr):
                    text=f"{line} Объявляет событие {scope}::{name} для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса."
                elif re.search(r"\bBlueprintNativeEvent\b",attr):
                    text=f"{line} Событие {scope}::{name} допускает переопределение в Blueprint. Нативная точка реализации — {name}_Implementation. Переопределение в графе может явно вызвать родительское поведение."
                    events.append((i,scope,name,sig,ret))
                elif (rpc:=re.search(r"(?:\(|,)\s*(Server|Client|NetMulticast)\s*(?=,|\))",attr)):
                    dest={"Server":"на сервере","Client":"на клиенте-владельце","NetMulticast":"локально на сервере и на соответствующих клиентах при вызове сервером"}[rpc[1]]
                    text=f"{line} Сетевой вызов {rpc[1]}. Целевая сторона исполнения — {dest}. Нативный обработчик называется {name}_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015."
                    events.append((i,scope,name,sig,ret))
                else:
                    continue
                contracts.append((i,line,"Явное объявление",zlib.compress(text.encode(),3)))
        for i,scope,name,sig,ret in events:
            handlers=[ident for ident,r,_ in defs.get((scope,name+"_Implementation",decl_args(sig)),()) if compatible(result_type(ret),r)]
            if len(handlers)==1:
                db.execute("insert into native_handler values(?,?)",(i,handlers[0]))
        variants=[]
        for i,scope,name,sig,ret in unresolved:
            candidates=[ident for ident,r,path in defs.get((scope,name,decl_args(sig)),()) if compatible(result_type(ret),r)]
            if len(candidates)>1:
                variants.extend((i,t) for t in candidates)
        db.executemany("insert into variant values(?,?)",variants)
        db.executemany("insert or ignore into flow values(?,?,?,?)",contracts)
    db.commit()
    print("Варианты",db.execute("select count(distinct symbol_id),count(*) from variant").fetchone())
if __name__=="__main__":
    main()

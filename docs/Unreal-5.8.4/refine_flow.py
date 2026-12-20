"""Identify calls mistaken for prototypes, interface slots, expression bodies and qualified contracts."""
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import ast
import csv
import gzip
import re
import sqlite3
import sys
import zlib
import build_flow as base
from extend_flow_links import ROOT, decl_args, result_type, compatible

def init(ranges):
    base.init(ranges)
    global CQ,CSQ,Cursor
    import tree_sitter as ts, tree_sitter_cpp as cpp, tree_sitter_c_sharp as cs
    Cursor=ts.QueryCursor
    CQ=ts.Query(ts.Language(cpp.language()),"(call_expression) @item")
    CSQ=ts.Query(ts.Language(cs.language())," ".join("("+k+") @item" for k in ("method_declaration","operator_declaration","record_declaration","invocation_expression","local_function_statement","class_declaration","constructor_declaration")))
def surname(node):
    if node is None:return ""
    n=node
    while (inner:=base.field(n,"name") or base.field(n,"field")) is not None:n=inner
    return base.syntax(n)
def analyze(batch):
    out=[]
    def add(i,end,mode,text):
        out.append((i,end,mode,zlib.compress(text.encode(),3)))
    for p,items in batch:
        data=(base.ENGINE/p).read_bytes()
        data=data.decode("utf-16" if data.startswith((b"\xff\xfe",b"\xfe\xff")) else "utf-8-sig","replace").replace("\r\n","\n")
        lines=data.split("\n");raw=data.encode()
        if p.lower().endswith(".py"):
            try:module=ast.parse(data)
            except (ValueError,SyntaxError):continue
            entries={(n.lineno,t.id):n.value for n in ast.walk(module) if isinstance(n,ast.Assign) and isinstance(n.value,ast.Lambda) for t in n.targets if isinstance(t,ast.Name)}
            for i,n,name,k in items:
                if expr:=entries.get((n,name)):
                    add(i,expr.end_lineno,"Лямбда Python",f"{n} При вызове возвращает результат выражения {ast.unparse(expr.body)}")
            continue
        if p.lower().endswith(".cs"):
            nodes=defaultdict(list)
            for x in Cursor(CSQ).captures(base.PARSERS["C#"].parse(raw).root_node).get("item",[]):
                nodes[x.start_point.row+1].append(x)
                if (f:=base.field(x,"name")) and f.start_point.row!=x.start_point.row:nodes[f.start_point.row+1].append(x)
            for i,n,name,k in items:
                for x in nodes[n]:
                    src=base.syntax(x);nm=surname(base.field(x,"name"))
                    if x.type=="operator_declaration":
                        if not re.search(r"\boperator\s*"+re.escape(name.removeprefix("operator").strip())+r"\s*\(",src):continue
                    elif x.type=="invocation_expression":
                        if base.syntax(base.field(x,"function"))!=name:continue
                        add(i,x.end_point.row+1,"Вхождение вызова",f"{n} В содержащем коде вызывается {src}. Эта запись индексатора указывает на место использования имени.")
                        break
                    elif nm!=name.split(".")[-1]:continue
                    if x.type in ("record_declaration","class_declaration"):
                        args=next((c for c in x.named_children if c.type=="parameter_list"),None)
                        if args:
                            add(i,n,"Явное объявление",f"{n} Первичный конструктор типа {name}. При создании экземпляра передаются параметры {base.syntax(args)}. Вид объявления — {x.type}.")
                        break
                    b=base.field(x,"body")
                    if b:
                        add(i,b.end_point.row+1,"AST C#",base.render(b,1,"C#",""));break
                    parent=x.parent
                    while parent is not None and parent.type not in ("interface_declaration","class_declaration","record_declaration","struct_declaration"):
                        parent=parent.parent
                    if parent and parent.type=="interface_declaration" and src.endswith(";"):
                        add(i,x.end_point.row+1,"Явное объявление",f"{n} Объявляет член интерфейса {base.syntax(base.field(parent,'name'))}. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.")
                        break
            continue
        # Avoid parsing large SDK files when no row even resembles a call statement.
        wanted=defaultdict(list)
        for i,n,name,k in items:
            if not 0<n<=len(lines):continue
            line=lines[n-1]
            slot=re.search(r"\b"+re.escape(name)+r"\s*\(\s*(?:STDMETHODCALLTYPE|STDMETHODCALLTYPEV|WINAPI|APIENTRY|CALLBACK)\s*\*\s*(\w+)\s*\)\s*\(",line)
            if slot:
                add(i,n,"Явное объявление",f"{n} Объявляет указатель на функцию в поле {slot[1]}. Тип результата — {name}. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.")
            elif name.isidentifier() and re.search(r"(?:^|[;{}])\s*"+re.escape(name)+r"\s*\(",line):
                wanted[n,name].append(i)
        if not wanted:continue
        tree=base.PARSERS["C++"].parse(raw)
        found=defaultdict(list)
        for x in Cursor(CQ).captures(tree.root_node).get("item",[]):
            callee=base.field(x,"function")
            if callee is None:continue
            key=(callee.start_point.row+1,base.syntax(callee))
            if key not in wanted:continue
            parent=x.parent
            while parent and parent.type not in ("function_definition","lambda_expression","class_specifier","struct_specifier","translation_unit"):parent=parent.parent
            if parent and parent.type in ("function_definition","lambda_expression"):found[key].append(x)
        for key,xs in found.items():
            if len(xs)==len(wanted[key])==1:
                x=xs[0];add(wanted[key][0],x.end_point.row+1,"Вхождение вызова",f"{key[0]} В теле другой функции вызывается {base.syntax(x)}. Эта запись индексатора указывает на место использования имени.")
    return out

def abi_args(sig):
    s=decl_args(sig)
    # Top-level cv on a by-value argument is not part of a C++ function type.
    if not s.startswith("("):return s
    parts=[]
    depth=[]
    start=1
    for i,c in enumerate(s[1:],1):
        if not depth and c in ",)":
            part=s[start:i]
            if not any(x in part for x in "*&[]()"):
                part=re.sub(r"^(?:(?:const|volatile) )+","",part)
            parts.append(part)
            if c==")":return "("+",".join(parts)+s[i:]
            start=i+1
        elif c in "(<[":depth.append({"(":")","<":">","[":"]"}[c])
        elif depth and c==depth[-1]:depth.pop()
    return s
def return_type(s):
    return result_type(re.sub(r"\bPRAGMA_(?:ENABLE|DISABLE)_DEPRECATION_WARNINGS\b","",s))
def links(db):
    for mod, in db.execute("select distinct module from src.file where module!=''"):
        defs=defaultdict(list);missing=[]
        for i,scope,name,sig,ret,kind,p,mode,has in db.execute("""select s.rowid,s.scope,s.name,s.signature,s.result,s.kind,f.path,b.mode,l.target
            from src.file f join src.symbol s on s.file_id=f.id left join flow b on b.symbol_id=s.rowid left join link l on l.symbol_id=s.rowid
            where f.module=? and f.language='C++' and s.scope!=''""",(mod,)):
            if kind=="function" or (mode=="Явное объявление" and p.lower().endswith((".cpp",".cc",".cxx")) and (name.startswith(("~","operator")) or scope.split("::")[-1]==name)):
                defs[scope,name,abi_args(sig)].append((i,return_type(ret),mode))
            elif kind=="prototype" and not has and not mode:missing.append((i,scope,name,sig,ret))
        pairs=[]
        for i,scope,name,sig,ret in missing:
            matches=[(j,m) for j,r,m in defs.get((scope,name,abi_args(sig)),()) if compatible(return_type(ret),r)]
            if len(matches)==1 and matches[0][1] and matches[0][1]!="Вхождение вызова":pairs.append((i,matches[0][0],"abi"))
        db.executemany("insert or ignore into link values(?,?,?)",pairs)
    db.commit()

def main(ranges):
    groups=defaultdict(list)
    with gzip.open(ROOT/"Открытые-записи.tsv.gz","rt",encoding="utf-8",newline="") as stream:
        for r in csv.DictReader(stream,delimiter="\t"):
            if r["Статус"]=="Открыто":
                groups[r["Файл"]].append((int(r["ID"]),int(r["Строка"]),r["Имя"],r["Тип"]))
    files=list(groups.items())
    db=sqlite3.connect(ROOT/"flow.sqlite",timeout=120)
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma main.mmap_size=1073741824");db.execute("pragma src.mmap_size=1073741824")
    db.execute("create temp table found(id integer primary key,last int,mode text,description blob)")
    with ProcessPoolExecutor(10,initializer=init,initargs=(ranges,)) as pool:
        for rows in pool.map(analyze,(files[i:i+40] for i in range(0,len(files),40)),buffersize=24):
            db.executemany("insert or ignore into found values(?,?,?,?)",rows)
    db.execute("insert or ignore into flow select * from found");db.commit()
    print("Уточнено",list(db.execute("select mode,count(*) from found group by mode")),flush=True)
    links(db)
if __name__=="__main__":
    main(Path(sys.argv[1]).resolve())

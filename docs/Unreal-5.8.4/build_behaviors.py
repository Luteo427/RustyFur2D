"""Record mechanically verifiable operations from single-statement native function bodies."""
from pathlib import Path
import re
import sqlite3

out=Path(__file__).resolve().parent
db=sqlite3.connect(out/"catalog.sqlite")
engine=Path(db.execute("select value from info where key='engine'").fetchone()[0])
db.execute("create table if not exists behavior(symbol_id integer primary key, operation text, expression text)")
db.execute("delete from behavior")
# A second matched brace, semicolon, macro directive, comment, or initializer list
# rules out this deliberately narrow form. Signatures can span several lines.
body=re.compile(r"\)\s*(?:(?:const|override|final|noexcept|volatile|UE_LIFETIMEBOUND)\s*)*\{\s*([^{};#]*?)\s*;\s*\}",re.S)
assign=re.compile(r"((?:(?:this->)?[A-Za-z_]\w*)(?:\.\w+|->\w+|\[[^\[\]]+\])*)\s*=(?!=)\s*(.+)",re.S)
call=re.compile(r"(?:\w+(?:::\w+|->\w+|\.\w+)*(?:<[^;{}()]+>)?)\s*\(.*\)",re.S)
previous=None
pending=[]
for sid,path,line,name in db.execute("""select s.rowid,f.path,s.line,s.name from file f join symbol s on s.file_id=f.id
    where f.language='C++' and s.kind='function' order by f.id"""):
    if previous!=path:
        lines=(engine/path).read_bytes().decode("utf-8-sig","replace").splitlines()
        previous=path
    first=lines[line-1] if 0<line<=len(lines) else ""
    if name not in first or name.startswith("operator") or not name.isidentifier():
        continue
    text="\n".join(lines[line-1:line+11])
    pos=first.find(name)
    if pos<0 or (pos and (first[pos-1].isalnum() or first[pos-1]=="_")):
        continue
    decl=text[pos+len(name):].lstrip()
    if not decl.startswith("("):
        continue
    firstbrace=decl.find("{")
    if firstbrace<0 or ";" in decl[:firstbrace] or "#" in decl[:firstbrace] or "//" in decl[:firstbrace]:
        continue
    m=body.search(decl)
    if not m or decl.find("{",m.start())!=firstbrace:
        continue
    expr=m[1].strip()
    if not expr or "/*" in expr or "//" in expr:
        continue
    # Keep whitespace inside strings intact when displaying expressions.
    if expr.startswith("return ") or expr.startswith("return\n") or expr.startswith("return\t"):
        operation="Возвращает значение выражения"
        expr=expr[6:].strip()
    elif assign.fullmatch(expr):
        operation="Выполняет присваивание"
    elif call.fullmatch(expr) and not re.match(r"(if|for|while|switch|catch|do)\b",expr):
        operation="Вызывает"
    else:
        continue
    pending.append((sid,operation,expr))
    if len(pending)>=5000:
        db.executemany("insert into behavior values(?,?,?)",pending)
        pending=[]
db.executemany("insert into behavior values(?,?,?)",pending)
db.commit()
print(list(db.execute("select operation,count(*) from behavior group by operation")))

"""Build source-grounded flow descriptions for the Unreal symbol catalog.

Dependencies: tree-sitter and tree-sitter-{cpp,c-sharp,python}. First run
build_body_ranges.py with Universal Ctags and a temporary SQLite destination.
"""
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import re
import sqlite3
import sys
import zlib

ROOT=Path(__file__).resolve().parent
LEX=re.compile(rb'//[^\n]*|/\*[\s\S]*?\*/|R"([^ ()\\\t\n]{0,16})\([\s\S]*?\)\1"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|[{}]')
LITERAL=re.compile(r'''R"([^ ()\\\t\n]{0,16})\([\s\S]*?\)\1"|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\s+''')
def brief(data):
    # Preserve the contents of quoted strings when compacting whitespace.
    return LITERAL.sub(lambda m:" " if m[0].isspace() else m[0],data.decode("utf8","replace")).strip()

def field(n,key):
    return n.child_by_field_name(key)

def syntax(n):
    return brief(n.text) if n is not None else ""

def render(root,offset,lang,ret):
    lines=[]
    def say(n,level,text):
        lines.append(f"{n.start_point.row+offset} {'  '*level}{text}")
    def walk(n,level=0):
        k=n.type
        stmt=n.named_children
        if k in ("comment","line_comment","block_comment"):
            return
        if k in ("compound_statement","block","declaration_list","switch_block","else_clause","finally_clause","finally"):
            for c in stmt: walk(c,level)
        elif k=="if_statement":
            cond=field(n,"condition")
            cons=field(n,"consequence") or field(n,"body")
            say(n,level,"Если "+syntax(cond))
            if cons: walk(cons,level+1)
            for child in stmt:
                if child.type in ("elif_clause","else_clause") or child==field(n,"alternative"):
                    if child.type=="elif_clause":
                        walk(child,level)
                    else:
                        say(child,level,"Иначе")
                        walk(child,level+1)
        elif k=="elif_clause":
            say(n,level,"Иначе, если "+syntax(field(n,"condition")))
            if (body:=field(n,"consequence")): walk(body,level+1)
        elif k in ("for_statement","foreach_statement","for_range_loop","while_statement","do_statement","switch_statement","with_statement","using_statement","lock_statement","catch_clause","except_clause","try_statement","try_block"):
            body=field(n,"body") or next((x for x in stmt if x.type in ("block","compound_statement","switch_block")),None)
            if body is None:
                say(n,level,"Конструкция в исходнике: "+syntax(n))
                return
            heading=brief(n.text[:body.start_byte-n.start_byte]).rstrip(": ")
            say(n,level,{"for_statement":"Цикл","foreach_statement":"Перебор","for_range_loop":"Перебор","while_statement":"Цикл с условием","do_statement":"Тело цикла","switch_statement":"Выбор ветви","with_statement":"В контексте","using_statement":"Область использования","lock_statement":"Под блокировкой","catch_clause":"Обработчик исключения","except_clause":"Обработчик исключения","try_statement":"Защищённый блок","try_block":"Защищённый блок"}[k]+" — "+heading)
            walk(body,level+1)
            if k=="do_statement": say(n,level,"Условие продолжения — "+syntax(field(n,"condition")))
            for c in stmt:
                if c.type in ("catch_clause","except_clause","finally_clause","else_clause") and c!=body:
                    if c.type in ("finally_clause","else_clause"): say(c,level,c.type.split("_")[0])
                    walk(c,level+1)
        elif k in ("case_statement","switch_section"):
            if k=="case_statement":
                val=field(n,"value")
                say(n,level,"Ветка "+(syntax(val) if val else "default"))
                for c in stmt:
                    if c!=val: walk(c,level+1)
            else:
                for c in stmt: walk(c,level+1)
        elif k=="return_statement":
            value=n.text[len(b"return"):].strip().removesuffix(b";")
            say(n,level,"Возвращает "+brief(value) if value else "Завершает вызов без значения")
        elif k in ("throw_statement","throw_expression","raise_statement","yield_statement","yield","break_statement","continue_statement","goto_statement","co_return_statement"):
            say(n,level,{"throw_statement":"Выбрасывает исключение","throw_expression":"Выбрасывает исключение","raise_statement":"Выбрасывает исключение","yield_statement":"Передаёт управление итератору","yield":"Передаёт управление итератору","break_statement":"Выходит из ближайшего цикла или switch","continue_statement":"Переходит к следующей итерации","goto_statement":"Переходит к метке","co_return_statement":"Завершает корутину"}[k]+" — "+syntax(n))
        elif k in ("expression_statement","arrow_expression_clause") and stmt:
            if k=="arrow_expression_clause":
                say(n,level,("Выполняет " if ret.strip()=="void" else "Результат выражения — ")+syntax(stmt[-1]))
            else: walk(stmt[0],level)
        elif k in ("assignment_expression","assignment","augmented_assignment"):
            left,right=field(n,"left"),field(n,"right")
            if left and right:
                op=brief(n.text[left.end_byte-n.start_byte:right.start_byte-n.start_byte])
                text=("Записывает в "+syntax(left)+" значение "+syntax(right)) if op=="=" else ("Обновляет "+syntax(left)+" операцией "+op+" с "+syntax(right))
                say(n,level,text)
            else: say(n,level,"Присваивание — "+syntax(n))
        elif k in ("call_expression","invocation_expression","call"):
            say(n,level,"Вызывает "+syntax(n))
        elif k in ("declaration","local_declaration_statement","using_declaration","field_initializer_list"):
            say(n,level,("Инициализация базовых классов и полей — " if k=="field_initializer_list" else "Объявляет — ")+syntax(n))
        elif k in ("preproc_if","preproc_ifdef","preproc_else","preproc_elif"):
            say(n,level,"Ветка препроцессора — "+brief(n.text.split(b"\n",1)[0]))
            for c in stmt:
                if c.start_point.row>n.start_point.row: walk(c,level+1)
        elif k in ("function_definition","class_definition","local_function_statement","lambda_expression"):
            say(n,level,"Вложенное определение — "+brief(n.text.split(b"\n",1)[0]))
        elif k=="ERROR":
            say(n,level,"Фрагмент с неоднозначным синтаксисом — "+syntax(n))
        else:
            say(n,level,"Операция — "+syntax(n))
    walk(root)
    if not lines:
        return f"{root.start_point.row+offset} Пустое тело функции."
    return "\n".join(lines)

def init(ranges):
    global DB,RANGES,ENGINE,PARSERS
    import tree_sitter as ts
    import tree_sitter_cpp,tree_sitter_python,tree_sitter_c_sharp
    PARSERS={k:ts.Parser(ts.Language(m.language())) for k,m in (("C++",tree_sitter_cpp),("C#",tree_sitter_c_sharp),("Python",tree_sitter_python))}
    DB=sqlite3.connect(ROOT/"catalog.sqlite")
    RANGES=sqlite3.connect(ranges)
    ENGINE=Path(DB.execute("select value from info where key='engine'").fetchone()[0])

KINDS={"function_definition","method_declaration","constructor_declaration","destructor_declaration","operator_declaration","conversion_operator_declaration","local_function_statement"}
def find_def(node,name):
    pending=[node]
    while pending:
        n=pending.pop()
        if n.type in KINDS:
            body=field(n,"body")
            if body is not None:
                d=field(n,"name") or field(n,"declarator")
                while d is not None and (inner:=field(d,"declarator")) is not None:
                    d=inner
                if d is not None and (inner:=field(d,"name")) is not None: d=inner
                if d is not None and re.sub(r"\s+","",syntax(d))==re.sub(r"\s+","",name):
                    return n,body
            continue
        if n.type not in ("compound_statement","block","parameter_list","lambda_expression"):
            pending.extend(reversed(n.named_children))
    return None

def analyze(data,name,lang,line,ret):
    parser=PARSERS[lang]
    if lang=="Python":
        import textwrap
        data=textwrap.dedent(data.decode("utf8","replace")).encode()
    tree=parser.parse(data)
    pair=find_def(tree.root_node,name)
    if pair:
        n,body=pair
        outline=render(body,line,lang,ret)
        ctor=next((x for x in n.named_children if x.type in ("field_initializer_list","constructor_initializer")),None)
        if ctor: outline=f"{line+ctor.start_point.row} Инициализирует — {syntax(ctor)}\n"+outline
        return ("AST с фрагментами" if body.has_error else "AST"),outline
    if lang=="C++" and re.search(rb"=\s*(default|delete)\s*;",data):
        if re.search(rb"=\s*default\s*;\s*$",data.strip()):
            return "Спецметод","Компилятор формирует реализацию по правилам = default."
        if re.search(rb"=\s*delete\s*;\s*$",data.strip()):
            return "Спецметод","Функция явно удалена. Компилятор отклоняет её использование."
    if lang=="Python": return None
    # Fallback only for a complete brace pair ending the Ctags span. A second
    # definition on the same line cannot safely be assigned this way.
    stack=[]
    closing=None
    for m in LEX.finditer(data):
        if m[0]==b"{": stack.append(m.start())
        elif m[0]==b"}" and stack:
            a=stack.pop()
            if not stack: closing=(a,m.end())
    if not closing: return None
    a,b=closing
    prefix=data[:a]
    if not re.search(rb"\b"+re.escape(name.encode().lstrip(b"~").split(b" ")[0])+rb"\b",prefix) and not name.startswith("operator"): return None
    if re.search(rb"}\s*;?\s*(?:\w+[ \t:*&]+)+\w+\s*\(",prefix) or re.sub(rb"//[^\n]*|/\*[\s\S]*?\*/","".encode(),data[b:]).strip(b" \r\n\t;\\"): return None
    wrap=b"void __atlas__()" if lang=="C++" else b"class X{void __atlas__()"
    fragment=parser.parse(wrap+data[a:b]+(b"}" if lang=="C#" else b""))
    pair=find_def(fragment.root_node,"__atlas__")
    if not pair: return None
    offset=line+data[:a].count(b"\n")
    return "Границы Ctags"+(" с фрагментами" if pair[1].has_error else ""),render(pair[1],offset,lang,ret)

def process(batch):
    result=[]
    for fid,path,lang in batch:
        raw=(ENGINE/path).read_bytes()
        if raw.startswith((b"\xff\xfe",b"\xfe\xff")):raw=raw.decode("utf-16").encode()
        raw=raw.removeprefix(b"\xef\xbb\xbf")
        lines=raw.split(b"\n")
        spans=defaultdict(set)
        for n,name,scope,sig,end in RANGES.execute("select line,name,scope,signature,last from ranges where path=?",(path,)):
            spans[n,name,scope,sig].add(end)
        for sid,n,name,scope,sig,ret in DB.execute("select rowid,line,name,scope,signature,result from symbol where file_id=? and kind not in ('prototype','macro')",(fid,)):
            ends=spans.get((n,name,scope,sig),set())
            if len(ends)!=1: continue
            end=next(iter(ends))
            if not 0<n<=end<=len(lines):continue
            chunk=b"\n".join(lines[n-1:end])
            found=analyze(chunk,name,lang,n,ret)
            if found:
                mode,desc=found
                result.append((sid,end,mode,zlib.compress(desc.encode(),3)))
    return result

def main():
    ranges=Path(sys.argv[1]).resolve()
    db=sqlite3.connect(ROOT/"catalog.sqlite")
    files=list(db.execute("select id,path,language from file f where exists(select 1 from symbol where file_id=f.id and kind not in ('prototype','macro')) order by id"))
    tmp=ROOT/"flow.building.sqlite"
    if tmp.exists(): raise FileExistsError(tmp)
    dst=sqlite3.connect(tmp)
    dst.executescript("pragma journal_mode=off; pragma synchronous=off; create table flow(symbol_id integer primary key,last integer,mode text,description blob);")
    batches=(files[i:i+40] for i in range(0,len(files),40))
    with ProcessPoolExecutor(12,initializer=init,initargs=(ranges,)) as pool:
        for i,rows in enumerate(pool.map(process,batches,buffersize=32)):
            dst.executemany("insert into flow values(?,?,?,?)",rows)
            if i%150==0:
                dst.commit()
                print(i*40,len(files),flush=True)
    dst.commit()
    print("Bodies",dst.execute("select count(*) from flow").fetchone()[0])
    dst.close()
    tmp.replace(ROOT/"flow.sqlite")
if __name__=="__main__":
    main()

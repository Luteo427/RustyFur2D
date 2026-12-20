"""Describe the remaining rows tagged as definitions, with source columns for ambiguous lambdas."""
import csv
from collections import defaultdict
import gzip
from pathlib import Path
import re
import sys
import tree_sitter as ts
import tree_sitter_cpp as cpp
import build_flow as base
from residual_notes import NOTES,LOCATIONS

def main(ranges):
    base.init(ranges)
    rows=defaultdict(list)
    with gzip.open(base.ROOT/"Открытые-записи.tsv.gz","rt",encoding="utf-8",newline="") as stream:
        for r in csv.DictReader(stream,delimiter="\t"):
            if r["Статус"]=="Открыто" and r["Тип"] in ("method","function"):
                rows[r["Файл"]].append(r)
    query=ts.Query(ts.Language(cpp.language()),"(lambda_expression) @lam (initializer_list) @init")
    sections=[]
    for path,items in rows.items():
        raw=(base.ENGINE/path).read_bytes().removeprefix(b"\xef\xbb\xbf").replace(b"\r\n",b"\n")
        lines=raw.split(b"\n")
        cppfile=not path.lower().endswith(".cs")
        nodes=defaultdict(list)
        if cppfile:
            tree=base.PARSERS["C++"].parse(raw)
            for tag,group in ts.QueryCursor(query).captures(tree.root_node).items():
                for x in group:
                    nodes[x.start_point.row+1,tag].append(x)
                    if tag=="lam" and (b:=base.field(x,"body")) is not None and b.start_point.row!=x.start_point.row:
                        nodes[b.start_point.row+1,tag].append(x)
        for r in items:
            sid=int(r["ID"]);n=int(r["Строка"]);name=r["Имя"];scope=r["Область"]
            span=base.RANGES.execute("select distinct last from ranges where path=? and line=? and name=?",(path,n,name)).fetchall()
            end=span[0][0] if len(span)==1 and n<=span[0][0]<=len(lines) else n
            snippet=b"\n".join(lines[n-1:end]).decode("utf-8","replace")
            info=[]
            if name.startswith("__anon"):
                ls=sorted(set(nodes[n,"lam"]),key=lambda x:x.start_byte)
                if ls:
                    info.append("На строке найдены следующие лямбда-выражения. Позиции различают обработчики с одинаковой сигнатурой. Колонка указана в байтах UTF-8 от начала строки. Привязка синтетического имени Ctags к конкретному выражению требует отдельного подтверждения.")
                    for x in ls:
                        b=base.field(x,"body")
                        if not b:continue
                        info.append(f"**Строка {x.start_point.row+1}, колонка {x.start_point.column+1}**")
                        capture=base.field(x,"captures")
                        if capture:info.append("Захват — "+base.syntax(capture))
                        info.append("~~~text\n"+base.render(b,1,"C++","")+"\n~~~")
                elif initial:=nodes[n,"init"]:
                    info.append("На указанной строке синтаксическое дерево содержит списки инициализации. Ниже приведены их значения. Само наличие фигурных скобок в таком выражении не устанавливает отдельный вызов функции.")
                    for x in sorted(set(initial),key=lambda x:x.start_byte):
                        info.append(f"Колонка {x.start_point.column+1} · "+base.syntax(x))
            elif cppfile and end>n and snippet.rstrip().endswith("}"):
                data=snippet.encode()
                stack=[];last=None
                for m in base.LEX.finditer(data):
                    if m[0]==b"{":stack.append(m.start())
                    elif m[0]==b"}" and stack:
                        left=stack.pop()
                        if not stack:last=(left,m.end())
                if last and not data[last[1]:].strip():
                    left,right=last
                    body=base.PARSERS["C++"].parse(b"void __atlas__() "+data[left:right])
                    pair=base.find_def(body.root_node,"__atlas__")
                    if pair:
                        info.append("Запись диапазона заканчивается этим блоком. Перед ним в исходнике записаны объявление и, для соответствующих конструкторов, инициализаторы.")
                        info.append("~~~cpp\n"+data[:left].decode().strip()+"\n~~~")
                        info.append("~~~text\n"+base.render(pair[1],n+data[:left].count(b"\n"),"C++",r["Сигнатура"])+"\n~~~")
            elif not cppfile:
                src=snippet.strip()
                if "=>" in src and name.startswith("~"):
                    info.append("Финализатор выполняет выражение "+src.partition("=>")[2].strip().rstrip(";")+". Вызов инициирует механизм финализации среды выполнения.")
                elif re.search(r"\bpartial\b",src) and src.endswith(";"):
                    info.append("Объявлена частичная реализация C#. В этой части типа задана сигнатура. Проверяйте вторую часть типа и результат работы генератора исходного кода.")
                elif re.search(r"\bstruct\s+"+re.escape(name)+r"\s*\(",src):
                    info.append("Первичный конструктор структуры принимает параметры из заголовка типа. Их использование определяется инициализаторами полей и кодом членов структуры.")
            if LOCATIONS.get(sid)==(path,n,name):
                info.insert(0,NOTES[sid])
            if not info:
                info.append("Сохранён полный доступный диапазон индексатора. Выбор команды или возвращаемого значения по этому диапазону остаётся неоднозначным.")
            excerpt=snippet if len(snippet)<=6000 else snippet[:6000]+"\n…"
            sections.append((sid,f'<a id="sym-{sid}"></a>\n\n## {scope+"::" if scope else ""}{name}\n\n{path}, строки {n}–{end}\n\n'+"\n\n".join(info)+"\n\nИсходный фрагмент\n\n~~~text\n"+excerpt+"\n~~~\n"))
    with (base.ROOT/"Неоднозначные-определения.md").open("w",encoding="utf-8",newline="\n") as out:
        out.write("# Записи, которые индексатор пометил как определения\n\nЭто часть открытого реестра. Две лямбды на одной строке могут иметь одинаковые параметры. Здесь можно прочитать оба тела с колонками исходника и проверить, какой обработчик передан в какую позицию вызова. В других случаях фигурные скобки обозначают список инициализации.\n\n")
        for _,s in sorted(sections):out.write(s+"\n")
    print("Описания неоднозначных записей",len(sections))
if __name__=="__main__":
    main(Path(sys.argv[1]).resolve())

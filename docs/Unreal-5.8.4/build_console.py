"""Read the CSV dialect emitted by FConsoleManager, including embedded CR characters."""
import json
from pathlib import Path
import re
import sqlite3
import sys

def refresh(db,project):
    for stem in ["ConsoleVars","ConsoleCommands","DeprecatedVars","DeprecatedCommands"]:
        db.execute("delete from item where section=?",(stem,))
        path=(project if stem.startswith("Deprecated") else project/"Saved/Logs")/(stem+".csv")
        variable=stem.endswith("Vars")
        fmt=re.compile(r'^([^,]+),(.*?),([^,]+),"(.*)"$' if variable else r'^([^,]+),"(.*)"$',re.S)
        lines=path.read_bytes().decode("utf-8-sig","replace").split("\n")
        for i,line in enumerate(lines[1:],2):
            line=line.rstrip("\r")
            if not line:
                continue
            m=fmt.fullmatch(line)
            if not m:
                raise ValueError(f"{path}:{i}")
            name=m[1]
            detail={"NAME":name}
            if variable:
                detail.update(VALUE=m[2],SETBY=m[3])
            helptext=m.groups()[-1].replace("\r\\n","\n").replace("\\n","\n")
            db.execute("insert into item values(?,?,?,?)",(stem,name,helptext,json.dumps(detail,ensure_ascii=False,indent=2)))

if __name__=="__main__":
    with sqlite3.connect(Path(__file__).with_name("runtime.sqlite")) as db:
        refresh(db,Path(sys.argv[1]))

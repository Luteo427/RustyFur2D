"""Link declarations to a single compatible definition in the indexed module."""
from pathlib import Path
import hashlib
import re
import sqlite3

ROOT=Path(__file__).resolve().parent
LEX=re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|::|&&|\.\.\.|\w+|[^\s]')
QUAL={"const","volatile","class","struct","enum","typename","signed","unsigned","long","short"}
RESERVED=QUAL|{"int","char","double","float","bool","void","wchar_t","auto","size_t"}
def signature(sig):
    parts=[]; current=[]; depth=[]; default=False; tail=[]
    tok=LEX.findall(sig)
    if not tok or tok[0]!="(": return sig
    for i,t in enumerate(tok[1:],1):
        if not depth and t in (",",")"):
            a=current
            if len(a)>1 and a[-1].isidentifier() and a[-1] not in RESERVED and a[-2]!="::" and not all(x in QUAL for x in a[:-1]):
                a=a[:-1]
            parts.append(" ".join(a))
            current=[];default=False
            if t==")":
                tail=tok[i+1:];break
        else:
            if t in ("(","[","{","<"):depth.append({"(":")","[":"]","{":"}","<":">"}[t])
            elif depth and t==depth[-1]:depth.pop()
            if not depth and t=="=":default=True
            if not default:current.append(t)
    else:return sig
    return "("+",".join(parts)+")"+" ".join(tail)

def digest(parts):
    return hashlib.blake2b("\0".join(parts).encode(),digest_size=20).digest()

def main():
    db=sqlite3.connect(ROOT/"flow.sqlite")
    db.execute("attach database ? as src",(str(ROOT/"catalog.sqlite"),))
    db.execute("pragma cache_size=-98304")
    db.execute("pragma src.cache_size=-65536")
    db.execute("pragma temp.cache_size=-65536")
    db.execute("pragma temp_store=file")
    db.executescript("drop table if exists link; create table link(symbol_id integer primary key,target integer,match text); create temp table keys(id integer primary key,proto int,exact blob,norm blob);")
    data=db.execute("""select s.rowid,f.path,f.module,s.scope,s.name,s.signature,s.result,s.kind
                       from src.symbol s join src.file f on f.id=s.file_id where f.language='C++'""")
    def keys():
        for sid,p,mod,scope,name,sig,ret,kind in data:
            # Empty global scope can contain independent static functions with
            # identical names in different translation units.
            owner=mod if mod and scope else p
            r=re.sub(r"\b(?:[A-Z_0-9]+_API|static|inline|virtual|FORCEINLINE|constexpr|struct|class|enum|typename)\b:?\s*","",ret)
            parts=[owner,scope,name," ".join(LEX.findall(r))]
            yield sid,kind=="prototype",digest([*parts,sig]),digest([*parts,signature(sig)])
    db.executemany("insert into keys values(?,?,?,?)",keys())
    for col in ("exact","norm"):
        db.execute(f"create index temp.k_{col} on keys(proto,{col})")
        db.execute(f"""insert into link
            select p.id,u.id,? from keys p join
            (select {col},min(id) id from keys where proto=0 group by {col} having count(*)=1) u on u.{col}=p.{col}
            join flow b on b.symbol_id=u.id where p.proto=1 and not exists(select 1 from link where symbol_id=p.id)""",(col,))
    db.commit()
    print(list(db.execute("select match,count(*) from link group by match")))
if __name__=="__main__":
    main()

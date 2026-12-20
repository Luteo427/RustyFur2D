"use strict";
const profiles = {
    editor:"Windows x64 · editor · single · tests",
    debug:"Windows x64 · template_debug · double",
    release:"Windows x64 · template_release · single · без 3D и compatibility",
    android:"Android arm64 · template_release · single"
};
const commit = "ed1daf0bf001b61586d9930840f2f1394092c079";
const sourceBase = "https://github.com/godotengine/godot/blob/"+commit+"/";
const el = id => document.getElementById(id);
function tag(name, text) {
    const node=document.createElement(name);
    if(text!==undefined) node.textContent=text;
    return node;
}
function link(text,href) { const a=tag("a",text);a.href=href;return a; }
function source(text,path,line) {return link(text,sourceBase+path.split("/").map(encodeURIComponent).join("/")+(line?"#L"+line:""));}
async function unpack(payload) {
    const bytes=Uint8Array.from(atob(payload),c=>c.charCodeAt(0));
    const stream=new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
    return JSON.parse(await new Response(stream).text());
}
let config;
window.godotBuildConditions=function(payload){config=unpack(payload);};
function buildDetails(path,profile,idx){
    const block=tag("details");
    block.append(tag("summary",profile?"Флаги препроцессора для этой единицы":"Где выбирается исходный файл"));
    block.ontoggle=async()=>{
        if(!block.open||block.dataset.loaded)return;
        block.dataset.loaded="1";const data=await config;
        if(profile){
            const object=unitObjects[profile][idx];
            const group=data.outputs[profile][object];
            block.append(tag("small",object));
            block.append(tag("pre",(data.defines[group]||[]).join("\n")));return;
        }
        let dir=path.split("/").slice(0,-1).join("/");
        while(dir&&!Object.hasOwn(data.builds,dir))dir=dir.split("/").slice(0,-1).join("/");
        if(Object.hasOwn(data.builds,dir)){
            const script=(dir?dir+"/":"")+"SCsub";
            block.append(source(script,script));
            const local=dir?path.slice(dir.length+1):path;
            for(const [mask,line,tests] of data.builds[dir]){
                const pattern=mask.split("*").map(piece=>Array.from(piece).map(c=>"\\x"+c.charCodeAt(0).toString(16).padStart(2,"0")).join("")).join("[^/]*");
                if(new RegExp("^"+pattern+"$").test(local)){
                    const row=tag("p");row.append(source("Строка "+line,script,line),tag("pre",mask+(tests.length?" · "+tests.join(" && "):"")));block.append(row);
                }
            }
        }
        const module=path.split("/")[1];
        if(path.startsWith("modules/")&&data.modules.includes(module)){const file="modules/"+module+"/config.py";block.append(tag("p"),source(file,file));}
    };
    return block;
}
const pending=new Map();
window.godotGeneratedShard=async function(id,data) {
    const task=pending.get(id);
    try {task.resolve(await unpack(data));} catch(error){task.reject(error);}
};
function shard(id) {
    if(pending.has(id))return pending.get(id).promise;
    let resolve,reject;
    const promise=new Promise((ok,fail)=>{resolve=ok;reject=fail;});
    pending.set(id,{promise,resolve,reject});
    const script=tag("script");
    script.src="shards/"+id+".js";
    script.onerror=()=>{pending.delete(id);reject(Error("Не удалось открыть часть справочника "+id));};
    document.head.append(script);
    return promise;
}
let testTitles={},catalog=[],byId=new Map(),pathNames={},unitObjects={},active=null,shown=60,shownFamilies=60,request=0;
function list() {
    const q=el("family").value.trim().toLowerCase();
    const words=q.split(/\s+/).filter(Boolean);
    const selection=el("selection").value;
    const matches=catalog.filter(r=>{
        if(selection==="new"&&!r[5]||selection==="both"&&!(r[3]&&r[4])||selection==="source"&&r[4]||selection==="binary"&&r[3])return false;
        const search=(r[0]+" "+(testTitles[r[0]]||[]).join(" ")).toLowerCase();
        return words.every(w=>search.includes(w));
    });
    const ul=el("families");ul.replaceChildren();
    for(const [name,id,,forms,variants] of matches.slice(0,shownFamilies)) {
        const li=tag("li");li.append(link(name,"#"+id),tag("small","Исходные формы · "+forms+"; сигнатуры компилятора · "+variants));if(testTitles[name])li.append(tag("small",testTitles[name].join(" · ")));
        ul.append(li);
    }
    el("status").textContent="Имен в выборке · "+matches.length;
    el("nextFamily").hidden=matches.length<=shownFamilies;
}
function formCard(form) {
    const [kind,sig,path,line,cond,macro,invocation,definition,macroLine,body,description]=form;
    const box=tag("article");box.append(tag("strong",kind),tag("pre",sig),tag("p",description));
    box.append(tag("p",cond));
    if(!path.includes(".gen."))box.append(source(path+", строка "+line,path,line));
    else box.append(tag("small","Выход SCons · "+path+", строка "+line));
    box.append(buildDetails(path));
    if(invocation)box.append(tag("pre",invocation));
    if(definition)box.append(source((macro||"Генератор")+" · "+definition,definition,macroLine));
    if(body){const d=tag("details");d.append(tag("summary","Тело функции"),tag("pre",body));box.append(d);}
    return box;
}
function signatureDetails(signature) {
    // Split only top-level commas. Nested types and callbacks remain intact.
    const ending=/\)\s*((?:(?:const|volatile|noexcept|__ptr64|__restrict|&&|&)\s*)*)$/.exec(signature);
    if(!ending)return null;
    const end=ending.index;
    let start=end,depth=1;
    while(start>0&&depth){
        const c=signature[--start];
        if(c===")")depth++;
        if(c==="(")depth--;
    }
    if(depth)return null;
    const inside=signature.slice(start+1,end).trim(),items=[];
    let from=0,parens=0,angles=0,brackets=0;
    for(let i=0;i<inside.length;i++){
        const c=inside[i];
        if(c==="(")parens++;else if(c===")")parens--;
        if(c==="<")angles++;else if(c===">")angles=Math.max(0,angles-1);
        if(c==="[")brackets++;else if(c==="]")brackets--;
        if(c===","&&!parens&&!angles&&!brackets){items.push(inside.slice(from,i).trim());from=i+1;}
    }
    if(inside&&inside!=="void")items.push(inside.slice(from).trim());
    const details=tag("details");details.append(tag("summary","Параметры этой подстановки"));
    details.append(tag("pre",signature.slice(0,start)));
    if(items.length){const args=tag("ol");for(const item of items)args.append(tag("li",item));details.append(args);}
    else details.append(tag("p","В списке параметров нет аргументов."));
    if(ending[1].trim())details.append(tag("small","Квалификаторы · "+ending[1].trim()));
    return details;
}
function showVariants() {
    const q=el("concrete").value.toLowerCase(),profile=el("profile").value;
    const rows=(active?.variants||[]).filter(r=>r[0].toLowerCase().includes(q)&&(!profile||r[1].some(v=>v[0]===profile)));
    el("counter").textContent="Сигнатур в выборке · "+rows.length;
    const holder=el("rows");holder.replaceChildren();
    for(const [signature,obs] of rows.slice(0,shown)) {
        const article=tag("article");article.append(tag("code",signature));
        const details=signatureDetails(signature);if(details)article.append(details);
        const ul=tag("ul");
        for(const [key,idx,n] of obs){
            if(profile&&key!==profile)continue;
            const filename=pathNames[key][idx],li=tag("li");
            li.append(document.createTextNode(profiles[key]+" · единиц компиляции "+n+" · "));
            if(filename.includes(".gen."))li.append(tag("code",filename));else li.append(source(filename,filename));
            li.append(buildDetails(filename,key,idx));
            ul.append(li);
        }
        article.append(ul);holder.append(article);
    }
    el("more").hidden=rows.length<=shown;
}
let formLimit=30;
function showForms() {
    const phrase=el("formQuery").value.trim().toLowerCase();
    const rows=(active?.forms||[]).filter(f=>!phrase||f.some(x=>typeof x==="string"&&x.toLowerCase().includes(phrase)));
    const holder=el("forms");holder.replaceChildren();
    el("formCount").textContent=active?.forms.length?"Объявлений в выборке · "+rows.length:"Для этой группы найдены сигнатуры компилятора. Связь с исходным определением требует сверки.";
    for(const f of rows.slice(0,formLimit))holder.append(formCard(f));
    el("moreForms").hidden=rows.length<=formLimit;
}
el("formQuery").oninput=()=>{formLimit=30;showForms();};
el("moreForms").onclick=()=>{formLimit+=30;showForms();};
async function openFamily() {
    const rec=byId.get(location.hash.slice(1)),token=++request;
    if(!rec){el("detail").hidden=true;return;}
    el("detail").hidden=false;el("heading").textContent=rec[0];el("about").textContent="Открываю записи…";el("forms").replaceChildren();el("prior").replaceChildren();active=null;showVariants();
    try {
        const data=(await shard(rec[2]))[rec[1]];if(token!==request)return;
        active=data;el("about").textContent=[data.note,data.context].filter(Boolean).join(" ");
        for(const [label,href] of data.prior){el("prior").append(link(label,"../"+href),document.createTextNode(" "));}
        el("formQuery").value="";formLimit=30;showForms();
        el("concrete").value="";el("profile").value="";shown=60;showVariants();
        el("heading").scrollIntoView();
    }catch(error){el("about").textContent=String(error);}
}
window.godotGeneratedCatalog=async function(payload) {
    try {
        const data=await unpack(payload);catalog=data.families;pathNames=data.units;unitObjects=data.unit_outputs;testTitles=data.test_titles||{};
        byId=new Map(catalog.map(r=>[r[1],r]));
        for(const [key,title] of Object.entries(profiles)){const option=tag("option",title);option.value=key;el("profile").append(option);}
        const params=new URLSearchParams(location.search);
        el("family").value=params.get("q")||"";
        if([...el("selection").options].some(o=>o.value===params.get("selection")))el("selection").value=params.get("selection");
        list();openFamily();
    }catch(error){el("status").textContent=String(error);}
};
el("selection").onchange=el("family").oninput=()=>{shownFamilies=60;list();};
el("nextFamily").onclick=()=>{shownFamilies+=60;list();};
el("concrete").oninput=el("profile").onchange=()=>{shown=60;showVariants();};
el("more").onclick=()=>{shown+=60;showVariants();};
window.addEventListener("hashchange",openFamily);

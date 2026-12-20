"use strict";
const query = document.getElementById("query");
const scope = document.getElementById("scope");
const statusLine = document.getElementById("status");
const results = document.getElementById("results");
const more = document.getElementById("more");
const indexes = new Map();
const pending = new Set();
const params = new URLSearchParams(location.search);
if ([...scope.options].some(option => option.value === params.get("scope"))) scope.value = params.get("scope");
query.value = params.get("q") || "";
let limit = 50;
let timer;
function render() {
    const key = scope.value;
    const phrase = query.value.trim().toLowerCase();
    results.replaceChildren();
    more.hidden = true;
    if (!phrase) {
        statusLine.textContent = "Введите имя или часть сигнатуры.";
        return;
    }
    if (!indexes.has(key)) {
        statusLine.textContent = "Открываю указатель…";
        if (!pending.has(key)) {
            pending.add(key);
            const script = document.createElement("script");
            script.src = "reader/" + key + ".js";
            script.onerror = () => {
                pending.delete(key);
                statusLine.textContent = "Не удалось открыть локальный указатель. Проверьте наличие файлов в папке reader.";
            };
            document.head.append(script);
        }
        return;
    }
    const words = phrase.split(/\s+/);
    const matches = [];
    for (const row of indexes.get(key)) {
        if (words.every(word => row[3].includes(word))) matches.push(row);
    }
    matches.sort((a,b) => a[0].length-b[0].length);
    const fragment = document.createDocumentFragment();
    for (const [name, detail, href] of matches.slice(0,limit)) {
        const item = document.createElement("li");
        const link = document.createElement("a");
        link.href = href;
        link.textContent = name;
        const description = document.createElement("small");
        description.textContent = detail;
        item.append(link, description);
        fragment.append(item);
    }
    results.append(fragment);
    statusLine.textContent = "Найдено " + matches.length + ". Показано " + Math.min(limit,matches.length) + ".";
    more.hidden = matches.length <= limit;
}
window.loadGodotIndex = (key, rows) => {
    for (const row of rows) row.push((row[0]+" "+row[1]).toLowerCase());
    indexes.set(key, rows);
    pending.delete(key);
    if (scope.value === key) render();
};
document.querySelector("form").addEventListener("submit", event => {event.preventDefault();render();});
query.addEventListener("input", () => {limit=50;clearTimeout(timer);timer=setTimeout(render,100);});
scope.addEventListener("change", () => {limit=50;render();});
more.addEventListener("click", () => {limit+=50;render();});
render();

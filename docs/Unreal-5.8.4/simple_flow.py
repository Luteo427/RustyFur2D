"""Explain direct returns and assignments without inferring callee-side effects."""
import re
IDENT=r"[A-Za-z_]\w*"
MEMBER=rf"{IDENT}(?:(?:\.|->|::){IDENT})*"
VALUE=rf"(?:{MEMBER}|-?\d+(?:\.\d+)?[fFuUlL]*|true|false|nullptr|null|None)"
def explain(description):
    if "\n" in description:
        return ""
    m=re.fullmatch(r"\d+ (Возвращает|Записывает в|Вызывает) (.+)",description.strip())
    if not m:return ""
    operation,value=m.groups()
    if operation=="Записывает в":
        if pair:=re.fullmatch(rf"({MEMBER}) значение ({VALUE})",value):
            return f"Выполняет присваивание {pair[1]} из {pair[2]}. Для класса действие присваивания определяется выбранным оператором =."
        return ""
    if operation=="Вызывает":
        if call:=re.fullmatch(rf"({MEMBER})\(([^()]*)\)",value):
            return f"Передаёт управление {call[1]}"+(f" с аргументами {call[2]}." if call[2] else " без аргументов.")+" Сам вызов записан как отдельная инструкция."
        return ""
    if value in ("nullptr","null","None","true","false","this","*this"):
        return {"nullptr":"Возвращает пустой указатель при каждом вызове этой реализации.","null":"Возвращаемое значение этой реализации — null.","None":"Эта реализация явно возвращает None.","true":"Каждый обычный вызов этой реализации возвращает true.","false":"Каждый обычный вызов этой реализации возвращает false.","this":"Возвращает указатель на текущий экземпляр (this).","*this":"Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением."}[value]
    if cond:=re.fullmatch(rf"({MEMBER})\s*\?\s*({VALUE})\s*:\s*({VALUE})",value):
        return f"Выбирает возвращаемое выражение по условию {cond[1]}. При истинном условии вычисляется {cond[2]}, при ложном — {cond[3]}."
    if pair:=re.fullmatch(rf"({VALUE})\s*(==|!=|>=|<=|>|<)\s*({VALUE})",value):
        return f"Результат определяет оператор {pair[2]} для левого операнда {pair[1]} и правого операнда {pair[3]}."
    if neg:=re.fullmatch(rf"!\s*({MEMBER})",value):
        return f"Возвращает результат применения оператора ! к {neg[1]}."
    if idx:=re.fullmatch(rf"({MEMBER})\[({VALUE})\]",value):
        return f"Возвращает результат индексирования {idx[1]} значением {idx[2]}. Проверка допустимости индекса внутри оператора [] зависит от типа {idx[1]}."
    if addr:=re.fullmatch(rf"&\s*({MEMBER})",value):
        return f"Применяет унарный оператор & к {addr[1]} и возвращает результат."
    if call:=re.fullmatch(rf"({MEMBER})\(([^()]*)\)",value):
        return f"Возвращает результат {call[1]}"+(f" с аргументами {call[2]}." if call[2] else " без аргументов.")+" Возвращаемый тип обёртки определяет возможное преобразование результата."
    return ""

# GDScriptWorkspace

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/doc_classes/GDScriptWorkspace.xml)

Функциональность языкового сервера, связанная с рабочим пространством.

Предоставляет функциональность языкового сервера, связанную с рабочим пространством.

**experimental** 

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-bd0e741d01e12b"></a>

### `apply_new_signal(obj: Object, function: String, args: PackedStringArray) → void`

[gdscript_workspace.cpp, строка 61](../source/modules/75fb1cb13a5c91.html#f1)

Обрабатывает запрос редактора на добавление функции для подключения сигнала к GDScript. Получает объект, имя функции и список аргументов.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

<a id="entry-5039b5cd7500b0"></a>

### `didDeleteFiles(params: Dictionary) → void`

[gdscript_workspace.h, строка 44](../source/modules/ec07411e669aec.html#f0)

Сохранённый для совместимости обработчик с пустым телом.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-4195030b313593"></a>

### `generate_script_api(path: String) → Dictionary`

[gdscript_workspace.cpp, строка 744](../source/modules/75fb1cb13a5c91.html#f22)

Возвращает интерфейс скрипта в машиночитаемом формате.

<a id="entry-f5cd6f817e8403"></a>

### `get_file_path(uri: String) → String`

[gdscript_workspace.cpp, строка 502](../source/modules/75fb1cb13a5c91.html#f15)

Преобразует URI в путь к файлу.

<a id="entry-f95723660b5123"></a>

### `get_file_uri(path: String) → String`

[gdscript_workspace.cpp, строка 580](../source/modules/75fb1cb13a5c91.html#f16)

Модификаторы `const`

Преобразует путь к файлу в URI.

<a id="entry-fb038776de0773"></a>

### `parse_local_script(path: String) → int`

[gdscript_workspace.h, строка 49](../source/modules/ec07411e669aec.html#f2)

Перечисление результата `Error`

Устаревший вызов. В 4.7.2 выдаёт предупреждение и сразу возвращает FAILED.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

<a id="entry-803fcead3a39db"></a>

### `parse_script(path: String, content: String) → int`

[gdscript_workspace.h, строка 45](../source/modules/ec07411e669aec.html#f1)

Перечисление результата `Error`

Устаревший вызов. В 4.7.2 выдаёт предупреждение и сразу возвращает FAILED.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

<a id="entry-021d67e03a6633"></a>

### `publish_diagnostics(path: String) → void`

[gdscript_workspace.cpp, строка 591](../source/modules/75fb1cb13a5c91.html#f17)

Публикует для клиента диагностические сообщения, относящиеся к указанному пути скрипта.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

## Реализация в исходниках

- [modules/gdscript/language_server/gdscript_workspace.cpp](../source/modules/75fb1cb13a5c91.html)
- [modules/gdscript/language_server/gdscript_workspace.h](../source/modules/ec07411e669aec.html)

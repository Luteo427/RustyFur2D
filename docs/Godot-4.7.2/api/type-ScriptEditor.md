# ScriptEditor

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PanelContainer](type-PanelContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScriptEditor.xml)

Редактор скриптов редактора Godot.

Редактор скриптов редактора Godot.
**Примечание:** Этот класс не следует инстанцировать напрямую. Вместо этого получите доступ к синглтону с помощью `EditorInterface.get_script_editor`.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-481f7634db9099"></a>

### `clear_docs_from_script(script: Script) → void`

[script_editor_plugin.cpp, строка 3439](../source/editor/a1f550db4d7841.html#f125)

Удаляет документацию для указанного `script`.
**Примечание:** Этот вызов следует выполнять при каждом изменении скрипта, чтобы поддерживать состояние открытой документации в актуальном состоянии.

<a id="entry-1f171bcfd9ff1b"></a>

### `close_file(path: String) → int`

[script_editor_plugin.cpp, строка 2649](../source/editor/a1f550db4d7841.html#f99)

Перечисление результата `Error`

Закрывает файл по заданному `path`, отбрасывая все несохранённые изменения.
Возвращает `OK` в случае успеха или `ERR_FILE_NOT_FOUND`, если файл не найден.

<a id="entry-997c43e8d381c1"></a>

### `get_breakpoints() → PackedStringArray`

[script_editor_plugin.cpp, строка 1609](../source/editor/a1f550db4d7841.html#f65)

Возвращает массив точек останова.

<a id="entry-26c21cd0a2d4f2"></a>

### `get_current_editor() → ScriptEditorBase`

[script_editor_plugin.h, строка 437](../source/editor/4cec39cc03cf4a.html#f4)

Модификаторы `const`

Возвращает объект [ScriptEditorBase](type-ScriptEditorBase.md), который пользователь в данный момент редактирует.

<a id="entry-b05c4c1c991922"></a>

### `get_current_script() → Script`

Возвращает [Script](type-Script.md), который в данный момент активен в редакторе.

<a id="entry-420ea34e7821f0"></a>

### `get_open_script_editors() → ScriptEditorBase[]`

Модификаторы `const`

Возвращает массив со всеми объектами [ScriptEditorBase](type-ScriptEditorBase.md), которые в данный момент открыты в редакторе.

<a id="entry-8a1c068587cde7"></a>

### `get_open_scripts() → Script[]`

[script_editor_plugin.cpp, строка 3549](../source/editor/a1f550db4d7841.html#f132)

Модификаторы `const`

Возвращает массив со всеми объектами [Script](type-Script.md), которые в данный момент открыты в редакторе.

<a id="entry-4bb4bb3930ede2"></a>

### `get_unsaved_files() → PackedStringArray`

[script_editor_plugin.cpp, строка 2408](../source/editor/a1f550db4d7841.html#f87)

Модификаторы `const`

Возвращает массив путей к файлам скриптов с несохранёнными изменениями, открытых в редакторе.

<a id="entry-022d4cda51025a"></a>

### `goto_help(topic: String) → void`

[script_editor_plugin.h, строка 446](../source/editor/4cec39cc03cf4a.html#f5)

Открывает справку по заданной теме. `topic` — это закодированная строка, которая управляет тем, какой класс, метод, константа, сигнал, аннотация, свойство или элемент темы должны быть в фокусе.
Поддерживаемые форматы `topic` включают `class_name:class`, `class_method:class:method`, `class_constant:class:constant`, `class_signal:class:signal`, `class_annotation:class:@annotation`, `class_property:class:property` и `class_theme_item:class:item`, где `class` — имя класса, `method` — имя метода, `constant` — имя константы, `signal` — имя сигнала, `annotation` — имя аннотации, `property` — имя свойства, а `item` — элемент темы.


```
# Показывает справку по классу Node.
class_name:Node
# Показывает справку по глобальной функции min.
# Глобальные объекты доступны в пространстве имен `@GlobalScope`, показанном здесь.
class_method:@GlobalScope:min
# Показывает справку по get_viewport в классе Node.
class_method:Node:get_viewport
# Показывает справку по константе ввода MOUSE_BUTTON_MIDDLE.
class_constant:Input:MOUSE_BUTTON_MIDDLE
# Показывает справку по нажатому сигналу BaseButton.
class_signal:BaseButton:pressed
# Показывает справку по свойству CanvasItem visible.
class_property:CanvasItem:visible
# Показывает справку по экспорту аннотаций GDScript.
# Аннотации должны начинаться с символа `@` в дескрипторе, как показано здесь.
class_annotation:@GDScript:@export
# Показывает справку по элементу темы GraphNode с именем panel_selected.
class_theme_item:GraphNode:panel_selected
```

<a id="entry-896e345ba6c5a7"></a>

### `goto_line(line_number: int) → void`

Переход к указанной строке текущего скрипта.

<a id="entry-54a8a85129707b"></a>

### `open_script_create_dialog(base_name: String, base_path: String) → void`

[script_editor_plugin.cpp, строка 2612](../source/editor/a1f550db4d7841.html#f96)

Открывает диалог создания скрипта. Скрипт будет расширять `base_name`. Расширение файла может быть опущено в `base_path`. Оно будет добавлено на основе выбранного языка скрипта.

<a id="entry-9002481e40f7d9"></a>

### `register_syntax_highlighter(syntax_highlighter: EditorSyntaxHighlighter) → void`

[script_editor_plugin.cpp, строка 3638](../source/editor/a1f550db4d7841.html#f140)

Регистрирует [EditorSyntaxHighlighter](type-EditorSyntaxHighlighter.md) в редакторе, [EditorSyntaxHighlighter](type-EditorSyntaxHighlighter.md) будет доступен во всех открытых скриптах.
**Примечание:** Не применяется к уже открытым скриптам.

<a id="entry-0db60b874eaeda"></a>

### `reload_open_files() → void`

[script_editor_plugin.cpp, строка 2391](../source/editor/a1f550db4d7841.html#f85)

Перезагружает все файлы, которые открыты на данный момент. Это должно быть использовано когда открытые файлы изменились снаружи редактора скриптов. Пользователю может быть предложено решить конфликты с файлами, см. `EditorSettings.text_editor/behavior/files/auto_reload_scripts_on_external_change`.

<a id="entry-cb5ab9283c8b0a"></a>

### `save_all_scripts() → void`

[script_editor_plugin.cpp, строка 2449](../source/editor/a1f550db4d7841.html#f89)

Сохраняет все открытые скрипты.

<a id="entry-289abb711772d1"></a>

### `unregister_syntax_highlighter(syntax_highlighter: EditorSyntaxHighlighter) → void`

[script_editor_plugin.cpp, строка 3646](../source/editor/a1f550db4d7841.html#f141)

Отменяет регистрацию [EditorSyntaxHighlighter](type-EditorSyntaxHighlighter.md) в редакторе.
**Примечание:** [EditorSyntaxHighlighter](type-EditorSyntaxHighlighter.md) по-прежнему будет применяться к скриптам, которые уже открыты.

<a id="entry-5403a7d1ff52e0"></a>

### `update_docs_from_script(script: Script) → void`

[script_editor_plugin.cpp, строка 3449](../source/editor/a1f550db4d7841.html#f126)

Обновляет документацию для указанного `script`.
**Примечание:** Этот вызов следует выполнять при каждом изменении скрипта, чтобы поддерживать открытую документацию в актуальном состоянии.

## Сигналы

<a id="entry-6607a9d9c26332"></a>

### `editor_script_changed(script: Script)`

Выдается, когда пользователь изменил активный скрипт. Аргумент — недавно активированный [Script](type-Script.md).

<a id="entry-10f31f639c16b1"></a>

### `script_close(script: Script)`

Выдается, когда редактор собирается закрыть активный скрипт. Аргумент — [Script](type-Script.md), который будет закрыт.

## Реализация в исходниках

- [editor/script/script_editor_plugin.cpp](../source/editor/a1f550db4d7841.html)
- [editor/script/script_editor_plugin.h](../source/editor/4cec39cc03cf4a.html)
- [editor/script/script_text_editor.cpp](../source/editor/fce0c7ed4e5676.html)

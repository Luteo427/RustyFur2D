# ScriptEditorBase

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VBoxContainer](type-VBoxContainer.md) → [BoxContainer](type-BoxContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScriptEditorBase.xml)

Базовый редактор для редактирования скриптов в [ScriptEditor](type-ScriptEditor.md).

Базовый редактор для редактирования скриптов в [ScriptEditor](type-ScriptEditor.md). Сюда не входят элементы документации.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-c7f762d4f81eb2"></a>

### `add_syntax_highlighter(highlighter: EditorSyntaxHighlighter) → void`

[script_editor_base.h, строка 70](../source/editor/1a3631fb89e452.html#f2)

Добавляет [EditorSyntaxHighlighter](type-EditorSyntaxHighlighter.md) к открытому скрипту.

<a id="entry-d8cd4962a293a7"></a>

### `get_base_editor() → Control`

[script_editor_base.h, строка 71](../source/editor/1a3631fb89e452.html#f3)

Модификаторы `const`

Возвращает базовый [Control](type-Control.md), используемый для редактирования скриптов. Для текстовых скриптов это [CodeEdit](type-CodeEdit.md).

## Сигналы

<a id="entry-57faf32a6d49d3"></a>

### `edited_script_changed()`

Выдается после проверки скрипта.

<a id="entry-d07dd7c32bed9f"></a>

### `go_to_help(what: String)`

Генерируется, когда пользователь запрашивает определенную страницу документации.

<a id="entry-4cd04176bf08f2"></a>

### `go_to_method(script: Object, method: String)`

Генерируется, когда пользователь запрашивает просмотр определенного метода скрипта, аналогично `request_open_script_at_line`.

<a id="entry-2dca3cda9d1123"></a>

### `name_changed()`

Выдается после проверки скрипта или при изменении редактируемого ресурса.

<a id="entry-2ca3816aa1fea9"></a>

### `replace_in_files_requested(text: String)`

Генерируется, когда пользователь запрашивает поиск и замену текста в файловой системе.

<a id="entry-d0c200fbac9d81"></a>

### `request_help(topic: String)`

Генерируется, когда пользователь запрашивает контекстную помощь.

<a id="entry-cd701682354b55"></a>

### `request_open_script_at_line(script: Object, line: int)`

Генерируется, когда пользователь запрашивает просмотр определенной строки скрипта, аналогично `go_to_method`.

<a id="entry-6bca0ec2509671"></a>

### `request_save_history()`

Вызывается, когда контекстный переход (goto) пользователя и элемент находятся в одном и том же скрипте.

<a id="entry-25aaa9b4701236"></a>

### `request_save_previous_state(state: Dictionary)`

Вызывается, когда пользователь изменяет текущий скрипт или перемещает курсор на 10 или более столбцов в пределах одного скрипта.

<a id="entry-0e8a8e2fe5ef0e"></a>

### `search_in_files_requested(text: String)`

Генерируется, когда пользователь запрашивает поиск текста в файловой системе.

## Реализация в исходниках

- [editor/script/script_editor_base.cpp](../source/editor/05b2212709ab30.html)
- [editor/script/script_editor_base.h](../source/editor/1a3631fb89e452.html)

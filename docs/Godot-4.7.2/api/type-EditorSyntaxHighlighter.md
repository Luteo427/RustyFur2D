# EditorSyntaxHighlighter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SyntaxHighlighter](type-SyntaxHighlighter.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorSyntaxHighlighter.xml)

Базовый класс для [SyntaxHighlighter](type-SyntaxHighlighter.md), используемый [ScriptEditor](type-ScriptEditor.md).

Базовый класс, от которого расширяются все [SyntaxHighlighter](type-SyntaxHighlighter.md), используемые [ScriptEditor](type-ScriptEditor.md).
Добавьте подсветку синтаксиса в отдельный скрипт, вызвав `ScriptEditorBase.add_syntax_highlighter`. Чтобы применить ко всем скриптам при открытии, вызовите `ScriptEditor.register_syntax_highlighter`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5107081817a466"></a>

### `_create() → EditorSyntaxHighlighter`

[syntax_highlighters.cpp, строка 50](../source/editor/46732195718248.html#f2)

Модификаторы `virtual const`

Виртуальный метод, который создает новый экземпляр подсветки синтаксиса.

<a id="entry-29fa2402099301"></a>

### `_get_name() → String`

[syntax_highlighters.cpp, строка 38](../source/editor/46732195718248.html#f0)

Модификаторы `virtual const`

Виртуальный метод, который можно переопределить для возврата имени подсветки синтаксиса.

<a id="entry-93f95f3c139221"></a>

### `_get_supported_languages() → PackedStringArray`

[syntax_highlighters.cpp, строка 44](../source/editor/46732195718248.html#f1)

Модификаторы `virtual const`

Виртуальный метод, который можно переопределить для возврата имен поддерживаемых языков.

## Реализация в исходниках

- [editor/script/syntax_highlighters.cpp](../source/editor/46732195718248.html)
- [editor/script/syntax_highlighters.h](../source/editor/55c10e85690ba4.html)

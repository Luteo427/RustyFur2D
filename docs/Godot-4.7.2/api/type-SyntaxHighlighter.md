# SyntaxHighlighter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SyntaxHighlighter.xml)

Базовый класс для подсветки синтаксиса. Предоставляет данные подсветки синтаксиса в [TextEdit](type-TextEdit.md).

Базовый класс для подсветки синтаксиса. Предоставляет данные подсветки синтаксиса для [TextEdit](type-TextEdit.md). Связанный [TextEdit](type-TextEdit.md) будет вызывать [SyntaxHighlighter](type-SyntaxHighlighter.md) по мере необходимости.
**Примечание:** Экземпляр [SyntaxHighlighter](type-SyntaxHighlighter.md) не следует использовать в нескольких узлах [TextEdit](type-TextEdit.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ff21ed7f6b8590"></a>

### `_clear_highlighting_cache() → void`

[syntax_highlighter.h, строка 60](../source/scene/a3db2a0ad71e77.html#f1)

Модификаторы `virtual`

Виртуальный метод, который можно переопределить для очистки любых локальных кэшей.

<a id="entry-4b3c78a792ea84"></a>

### `_get_line_syntax_highlighting(line: int) → Dictionary`

Модификаторы `virtual const`

Виртуальный метод, который можно переопределить для возврата данных подсветки синтаксиса.
Подробнее см. `get_line_syntax_highlighting`.

<a id="entry-7593eea8dff64c"></a>

### `_update_cache() → void`

[syntax_highlighter.h, строка 63](../source/scene/a3db2a0ad71e77.html#f2)

Модификаторы `virtual`

Виртуальный метод, который можно переопределить для обновления любых локальных кэшей.

<a id="entry-8a97451adbb016"></a>

### `clear_highlighting_cache() → void`

[syntax_highlighter.cpp, строка 68](../source/scene/0e00fa940d299d.html#f2)

Очищает все кэшированные данные подсветки синтаксиса.
Затем вызывает переопределяемый метод `_clear_highlighting_cache`.

<a id="entry-bd6bcaf3a92946"></a>

### `get_line_syntax_highlighting(line: int) → Dictionary`

[syntax_highlighter.cpp, строка 37](../source/scene/0e00fa940d299d.html#f0)

Возвращает данные подсветки синтаксиса для строки с индексом `line`. Если строка не кэширована, сначала вызывает `_get_line_syntax_highlighting` для вычисления данных.
Каждая запись — это номер столбца, содержащий вложенный [Dictionary](type-Dictionary.md). Номер столбца обозначает начало региона, регион закончится, если будет найден другой регион, или конец строки. Вложенный [Dictionary](type-Dictionary.md) содержит данные для этого региона. В настоящее время поддерживается только ключ `"color"`.
**Пример:** Возможное возвращаемое значение. Это означает, что столбцы `0` по `4` должны быть красными, а столбцы `5` до конца строки должны быть зелеными:


```
{
	0: {
		"color": Color(1, 0, 0)
	},
	5: {
		"color": Color(0, 1, 0)
	}
}
```

<a id="entry-32ec1a8965da10"></a>

### `get_text_edit() → TextEdit`

[syntax_highlighter.cpp, строка 103](../source/scene/0e00fa940d299d.html#f5)

Модификаторы `const`

Возвращает связанный узел [TextEdit](type-TextEdit.md).

<a id="entry-cae03ffccb20b3"></a>

### `update_cache() → void`

[syntax_highlighter.cpp, строка 77](../source/scene/0e00fa940d299d.html#f3)

Очищает, а затем обновляет кэши [SyntaxHighlighter](type-SyntaxHighlighter.md). Переопределяет `_update_cache` для обратного вызова.
**Примечание:** Это вызывается автоматически, когда связанный узел [TextEdit](type-TextEdit.md) обновляет свой собственный кэш.

## Реализация в исходниках

- [scene/resources/syntax_highlighter.cpp](../source/scene/0e00fa940d299d.html)
- [scene/resources/syntax_highlighter.h](../source/scene/a3db2a0ad71e77.html)

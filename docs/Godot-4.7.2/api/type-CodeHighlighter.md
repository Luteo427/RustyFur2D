# CodeHighlighter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SyntaxHighlighter](type-SyntaxHighlighter.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CodeHighlighter.xml)

Подсветка синтаксиса, предназначенная для кода.

Изменяя различные свойства этого ресурса, вы можете изменять цвета строк, комментариев, чисел и других текстовых шаблонов внутри элемента управления [TextEdit](type-TextEdit.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-390c3486f542cd"></a>

### `add_color_region(start_key: String, end_key: String, color: Color, line_only: bool = false) → void`

[syntax_highlighter.cpp, строка 492](../source/scene/0e00fa940d299d.html#f24)

Добавляет цветовую область (например, для комментариев или строк) от `start_key` до `end_key`. Оба ключа должны быть символами, и `start_key` не должен использоваться совместно с другими разделителями.
Если `line_only` — это `true` или `end_key` — это пустая [String](type-String.md), область не переносится на следующую строку.

<a id="entry-300069d05df2d3"></a>

### `add_keyword_color(keyword: String, color: Color) → void`

[syntax_highlighter.cpp, строка 426](../source/scene/0e00fa940d299d.html#f10)

Устанавливает цвет для ключевого слова.
Ключевое слово не может содержать никаких символов, кроме '_'.

<a id="entry-556dcfca2cf49b"></a>

### `add_member_keyword_color(member_keyword: String, color: Color) → void`

[syntax_highlighter.cpp, строка 459](../source/scene/0e00fa940d299d.html#f17)

Задает цвет для ключевого слова участника.
Ключевое слово участника не может содержать никаких символов, кроме '_'.
Оно не будет выделено, если ему предшествует '.'.

<a id="entry-01aa9dded2af58"></a>

### `clear_color_regions() → void`

[syntax_highlighter.cpp, строка 553](../source/scene/0e00fa940d299d.html#f28)

Удаляет все цветные области.

<a id="entry-42a72b47f2c0b8"></a>

### `clear_keyword_colors() → void`

[syntax_highlighter.cpp, строка 450](../source/scene/0e00fa940d299d.html#f15)

Удалить все ключевые слова.

<a id="entry-314fbcd0191b2d"></a>

### `clear_member_keyword_colors() → void`

[syntax_highlighter.cpp, строка 483](../source/scene/0e00fa940d299d.html#f22)

Удаляет все ключевые слова участников.

<a id="entry-250632028d2ba3"></a>

### `get_keyword_color(keyword: String) → Color`

[syntax_highlighter.cpp, строка 440](../source/scene/0e00fa940d299d.html#f13)

Модификаторы `const`

Возвращает цвет для ключевого слова.

<a id="entry-ccb1b97b83a055"></a>

### `get_member_keyword_color(member_keyword: String) → Color`

[syntax_highlighter.cpp, строка 473](../source/scene/0e00fa940d299d.html#f20)

Модификаторы `const`

Возвращает цвет для ключевого слова члена.

<a id="entry-2876182b4624fe"></a>

### `has_color_region(start_key: String) → bool`

[syntax_highlighter.cpp, строка 530](../source/scene/0e00fa940d299d.html#f26)

Модификаторы `const`

Возвращает `true`, если начальный ключ существует, в противном случае `false`.

<a id="entry-29641e86244f68"></a>

### `has_keyword_color(keyword: String) → bool`

[syntax_highlighter.cpp, строка 436](../source/scene/0e00fa940d299d.html#f12)

Модификаторы `const`

Возвращает `true`, если ключевое слово существует, в противном случае `false`.

<a id="entry-2c607ddb4e5992"></a>

### `has_member_keyword_color(member_keyword: String) → bool`

[syntax_highlighter.cpp, строка 469](../source/scene/0e00fa940d299d.html#f19)

Модификаторы `const`

Возвращает `true`, если ключевое слово члена существует, в противном случае — `false`.

<a id="entry-42c5ac69ecee67"></a>

### `remove_color_region(start_key: String) → void`

[syntax_highlighter.cpp, строка 520](../source/scene/0e00fa940d299d.html#f25)

Удаляет цветовую область, использующую эту клавишу запуска.

<a id="entry-e95f1a12416f8d"></a>

### `remove_keyword_color(keyword: String) → void`

[syntax_highlighter.cpp, строка 431](../source/scene/0e00fa940d299d.html#f11)

Удаляет ключевое слово.

<a id="entry-bf9d2756f3af61"></a>

### `remove_member_keyword_color(member_keyword: String) → void`

[syntax_highlighter.cpp, строка 464](../source/scene/0e00fa940d299d.html#f18)

Удаляет ключевое слово участника.

## Свойства

<a id="entry-ce2506c3e6b576"></a>

### `color_regions`

Тип `Dictionary` · Запись `set_color_regions` · Чтение `get_color_regions` · По умолчанию `{}`

Устанавливает цветовые регионы. Все существующие регионы будут удалены. Ключ [Dictionary](type-Dictionary.md) — это начальный и конечный ключ региона, разделенные пробелом. Значение — цвет региона.

<a id="entry-c2254b4cb9578d"></a>

### `function_color`

Тип `Color` · Запись `set_function_color` · Чтение `get_function_color` · По умолчанию `Color(0, 0, 0, 1)`

Устанавливает цвет для функций. Функция — это строка, не являющаяся ключевым словом, за которой следует '('.

<a id="entry-126116d53e4dd2"></a>

### `keyword_colors`

Тип `Dictionary` · Запись `set_keyword_colors` · Чтение `get_keyword_colors` · По умолчанию `{}`

Устанавливает цвета ключевых слов. Все существующие ключевые слова будут удалены. Ключ [Dictionary](type-Dictionary.md) — это ключевое слово. Значение — это цвет ключевого слова.

<a id="entry-893784f0012e1d"></a>

### `member_keyword_colors`

Тип `Dictionary` · Запись `set_member_keyword_colors` · Чтение `get_member_keyword_colors` · По умолчанию `{}`

Устанавливает цвета ключевых слов-членов. Все существующие ключевые слова-члены будут удалены. Ключ [Dictionary](type-Dictionary.md) — это ключевое слово-член. Значение — это цвет ключевого слова-члена.

<a id="entry-2c36a313d95048"></a>

### `member_variable_color`

Тип `Color` · Запись `set_member_variable_color` · Чтение `get_member_variable_color` · По умолчанию `Color(0, 0, 0, 1)`

Устанавливает цвет для переменных-членов. Переменная-член — это не ключевое слово, нефункциональная строка, начинающаяся с '.'.

<a id="entry-eb58bea90a65f4"></a>

### `number_color`

Тип `Color` · Запись `set_number_color` · Чтение `get_number_color` · По умолчанию `Color(0, 0, 0, 1)`

Устанавливает цвет для чисел.

<a id="entry-92090c05acca1d"></a>

### `symbol_color`

Тип `Color` · Запись `set_symbol_color` · Чтение `get_symbol_color` · По умолчанию `Color(0, 0, 0, 1)`

Устанавливает цвет символов.

## Дополнительные методы в дампе Windows

<a id="entry-955288b1858e00"></a>

### `set_keyword_colors(keywords: Dictionary) → void`

[syntax_highlighter.cpp, строка 445](../source/scene/0e00fa940d299d.html#f14)

Записывает значение свойства `keyword_colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d9447c4c1e24dc"></a>

### `get_keyword_colors() → Dictionary`

[syntax_highlighter.cpp, строка 455](../source/scene/0e00fa940d299d.html#f16)

Возвращает значение свойства `keyword_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b83ef987920d17"></a>

### `set_member_keyword_colors(member_keyword: Dictionary) → void`

[syntax_highlighter.cpp, строка 478](../source/scene/0e00fa940d299d.html#f21)

Записывает значение свойства `member_keyword_colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6a2bc918d6209e"></a>

### `get_member_keyword_colors() → Dictionary`

[syntax_highlighter.cpp, строка 488](../source/scene/0e00fa940d299d.html#f23)

Возвращает значение свойства `member_keyword_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3e5c656fc20689"></a>

### `set_color_regions(color_regions: Dictionary) → void`

[syntax_highlighter.cpp, строка 539](../source/scene/0e00fa940d299d.html#f27)

Записывает значение свойства `color_regions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-64f8ea9b85b6d0"></a>

### `get_color_regions() → Dictionary`

[syntax_highlighter.cpp, строка 558](../source/scene/0e00fa940d299d.html#f29)

Возвращает значение свойства `color_regions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d7da1c42ab2298"></a>

### `set_function_color(color: Color) → void`

[syntax_highlighter.cpp, строка 638](../source/scene/0e00fa940d299d.html#f36)

Записывает значение свойства `function_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-950fa9a428bf23"></a>

### `get_function_color() → Color`

[syntax_highlighter.cpp, строка 643](../source/scene/0e00fa940d299d.html#f37)

Возвращает значение свойства `function_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-acea015e0f5c48"></a>

### `set_number_color(color: Color) → void`

[syntax_highlighter.cpp, строка 620](../source/scene/0e00fa940d299d.html#f32)

Записывает значение свойства `number_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba0d5ab7f513c9"></a>

### `get_number_color() → Color`

[syntax_highlighter.cpp, строка 625](../source/scene/0e00fa940d299d.html#f33)

Возвращает значение свойства `number_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c81b5f59dba864"></a>

### `set_symbol_color(color: Color) → void`

[syntax_highlighter.cpp, строка 629](../source/scene/0e00fa940d299d.html#f34)

Записывает значение свойства `symbol_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f91e452d6dc313"></a>

### `get_symbol_color() → Color`

[syntax_highlighter.cpp, строка 634](../source/scene/0e00fa940d299d.html#f35)

Возвращает значение свойства `symbol_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61a4b2a24d93a1"></a>

### `set_member_variable_color(color: Color) → void`

[syntax_highlighter.cpp, строка 647](../source/scene/0e00fa940d299d.html#f38)

Записывает значение свойства `member_variable_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ea078ab8b6bc0"></a>

### `get_member_variable_color() → Color`

[syntax_highlighter.cpp, строка 652](../source/scene/0e00fa940d299d.html#f39)

Возвращает значение свойства `member_variable_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/syntax_highlighter.cpp](../source/scene/0e00fa940d299d.html)

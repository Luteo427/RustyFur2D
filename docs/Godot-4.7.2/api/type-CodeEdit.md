# CodeEdit

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextEdit](type-TextEdit.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CodeEdit.xml)

Многострочный текстовый редактор, предназначенный для редактирования кода.

CodeEdit — это специализированный [TextEdit](type-TextEdit.md), разработанный для редактирования файлов с простым текстовым кодом. Он обладает множеством функций, обычно встречающихся в редакторах кода, таких как номера строк, перенос строк, автодополнение кода, управление отступами и управление строками/комментариями.
**Примечание:** Независимо от локали, [CodeEdit](type-CodeEdit.md) по умолчанию всегда будет использовать направление текста слева направо для правильного отображения исходного кода.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-ef7cf78fd11274"></a>

### `_confirm_code_completion(replace: bool) → void`

Модификаторы `virtual`

Переопределить этот метод, чтобы определить, как следует вставлять выбранную запись. Если `replace` равен `true`, любой существующий текст должен быть заменен.

<a id="entry-f01d1f12ea285e"></a>

### `_filter_code_completion_candidates(candidates: Dictionary[]) → Dictionary[]`

Модификаторы `virtual const`

Переопределите этот метод, чтобы определить, какие элементы в `candidates` должны отображаться.
Как `candidates`, так и возвращаемый объект представляют собой [Array](type-Array.md) из [Dictionary](type-Dictionary.md). Содержимое [Dictionary](type-Dictionary.md) см. в `get_code_completion_option`.

<a id="entry-d0f058f51095bc"></a>

### `_request_code_completion(force: bool) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что произойдет, когда пользователь запрашивает завершение кода. Если `force` равен `true`, любые проверки следует обойти.

<a id="entry-e34940bfdf3ac8"></a>

### `add_auto_brace_completion_pair(start_key: String, end_key: String) → void`

[code_edit.cpp, строка 1426](../source/scene/6b3879fe8504d7.html#f29)

Добавляет пару скобок.
Начальный и конечный ключи должны быть символами. Только начальный ключ должен быть уникальным.

<a id="entry-b08f785459d8a8"></a>

### `add_code_completion_option(type: int, display_text: String, insert_text: String, text_color: Color = Color(1, 1, 1, 1), icon: Resource = null, value: Variant = null, location: int = 1024) → void`

[code_edit.cpp, строка 2456](../source/scene/6b3879fe8504d7.html#f114)

Аргумент `type` · Перечисление `CodeEdit.CodeCompletionKind`

Отправляет элемент в очередь потенциальных кандидатов для меню автозаполнения. Вызовите `update_code_completion_options`, чтобы обновить список.
`location` указывает расположение параметра относительно местоположения запроса на завершение кода. См. `CodeEdit.CodeCompletionLocation`, чтобы узнать, как задать это значение.
**Примечание:** Этот список заменит всех текущих кандидатов.

<a id="entry-d2feaf51f46448"></a>

### `add_comment_delimiter(start_key: String, end_key: String, line_only: bool = false) → void`

[code_edit.cpp, строка 2205](../source/scene/6b3879fe8504d7.html#f95)

Добавляет разделитель комментариев от `start_key` до `end_key`. Оба ключа должны быть символами, и `start_key` не должен использоваться совместно с другими разделителями.
Если `line_only` — это `true` или `end_key` — это пустая [String](type-String.md), область не переносится на следующую строку.

<a id="entry-ebd6c0e8a78911"></a>

### `add_string_delimiter(start_key: String, end_key: String, line_only: bool = false) → void`

[code_edit.cpp, строка 2176](../source/scene/6b3879fe8504d7.html#f88)

Определяет разделитель строк от `start_key` до `end_key`. Оба ключа должны быть символами, и `start_key` не должен использоваться совместно с другими разделителями.
Если `line_only` — `true`, или `end_key` — это пустая [String](type-String.md), область не переносится на следующую строку.

<a id="entry-001349a0b8fa30"></a>

### `can_fold_line(line: int) → bool`

[code_edit.cpp, строка 1822](../source/scene/6b3879fe8504d7.html#f69)

Модификаторы `const`

Возвращает `true`, если заданная строка является сворачиваемой. Строка является сворачиваемой, если она является началом допустимой области кода (см. `get_code_region_start_tag`), если она является началом комментария или блока строки, или если следующая непустая строка имеет больший отступ (см. `TextEdit.get_indent_level`).

<a id="entry-d576708808cfc9"></a>

### `cancel_code_completion() → void`

[code_edit.cpp, строка 2650](../source/scene/6b3879fe8504d7.html#f121)

Отменяет меню автозаполнения.

<a id="entry-4f7ba3b0a9b0e0"></a>

### `clear_bookmarked_lines() → void`

[code_edit.cpp, строка 1626](../source/scene/6b3879fe8504d7.html#f49)

Очищает все отмеченные строки.

<a id="entry-f7697da62d3107"></a>

### `clear_breakpointed_lines() → void`

[code_edit.cpp, строка 1597](../source/scene/6b3879fe8504d7.html#f45)

Очистить все линии точек останова.

<a id="entry-d0b531f077a905"></a>

### `clear_comment_delimiters() → void`

[code_edit.cpp, строка 2221](../source/scene/6b3879fe8504d7.html#f99)

Удаляет все разделители комментариев.

<a id="entry-eb8eb318b4a607"></a>

### `clear_executing_lines() → void`

[code_edit.cpp, строка 1655](../source/scene/6b3879fe8504d7.html#f53)

Очищает все выполненные строки.

<a id="entry-8fcf8e7370b7cf"></a>

### `clear_string_delimiters() → void`

[code_edit.cpp, строка 2192](../source/scene/6b3879fe8504d7.html#f92)

Удаляет все разделители строк.

<a id="entry-f7f059e7ca0e45"></a>

### `confirm_code_completion(replace: bool = false) → void`

[code_edit.cpp, строка 2529](../source/scene/6b3879fe8504d7.html#f120)

Вставляет выбранную запись в текст. Если `replace` равен `true`, любой существующий текст заменяется, а не объединяется.

<a id="entry-91351f41896f92"></a>

### `convert_indent(from_line: int = -1, to_line: int = -1) → void`

[code_edit.cpp, строка 1211](../source/scene/6b3879fe8504d7.html#f21)

Преобразует отступы строк между `from_line` и `to_line` в табуляции или пробелы, как установлено `indent_use_spaces`. 
Значения `-1` преобразуют весь текст.

<a id="entry-6610e695244361"></a>

### `create_code_region() → void`

[code_edit.cpp, строка 2098](../source/scene/6b3879fe8504d7.html#f82)

Создает новую область кода с выбранным фрагментом. Необходимо определить хотя бы один разделитель комментариев в одну строку (см. `add_comment_delimiter`).
Область кода — это часть кода, которая выделяется при сворачивании и может помочь организовать ваш скрипт.
Начальные и конечные теги области кода можно настроить (см. `set_code_region_tags`).
Области кода разделяются с помощью начальных и конечных тегов (соответственно `region` и `endregion` по умолчанию), которым предшествует разделитель комментариев в одну строку. (например, `#region` и `#endregion`)

<a id="entry-f1e2a29cf9aaaa"></a>

### `delete_lines() → void`

[code_edit.cpp, строка 2841](../source/scene/6b3879fe8504d7.html#f135)

Удаляет все выделенные строки или строки, на которых установлен курсор.

<a id="entry-8c71d142728488"></a>

### `do_indent() → void`

[code_edit.cpp, строка 1124](../source/scene/6b3879fe8504d7.html#f18)

Если выделения нет, отступ вставляется в каретку. В противном случае выбранные строки отступают как `indent_lines`. Эквивалентно действию `ProjectSettings.input/ui_text_indent`. Используемые символы отступа зависят от `indent_use_spaces` и `indent_size`.

<a id="entry-75390e524959f2"></a>

### `duplicate_lines() → void`

[code_edit.cpp, строка 2940](../source/scene/6b3879fe8504d7.html#f138)

Дублирует все строки, выбранные в данный момент с любым курсором. Дублирует всю строку под текущей, независимо от того, где в строке находится курсор.

<a id="entry-03998c18c664ed"></a>

### `duplicate_selection() → void`

[code_edit.cpp, строка 2902](../source/scene/6b3879fe8504d7.html#f137)

Дублирует весь выделенный текст и все строки, на которых установлен курсор.

<a id="entry-9cb21831a54564"></a>

### `fold_all_lines() → void`

[code_edit.cpp, строка 1994](../source/scene/6b3879fe8504d7.html#f72)

Складывает все линии, которые можно сложить (см. `can_fold_line`).

<a id="entry-775097c4d7425d"></a>

### `fold_line(line: int) → void`

[code_edit.cpp, строка 2006](../source/scene/6b3879fe8504d7.html#f73)

Складывает заданную строку, если это возможно (см. `can_fold_line`).

<a id="entry-f8cc9342fa09e1"></a>

### `get_auto_brace_completion_close_key(open_key: String) → String`

[code_edit.cpp, строка 1485](../source/scene/6b3879fe8504d7.html#f34)

Модификаторы `const`

Получает соответствующий ключ закрытия автоматической скобки для `open_key`.

<a id="entry-47f09ced52d5e8"></a>

### `get_bookmarked_lines() → PackedInt32Array`

[code_edit.cpp, строка 1634](../source/scene/6b3879fe8504d7.html#f50)

Модификаторы `const`

Получает все отмеченные закладками строки.

<a id="entry-eb6c6babc3e27d"></a>

### `get_breakpointed_lines() → PackedInt32Array`

[code_edit.cpp, строка 1605](../source/scene/6b3879fe8504d7.html#f46)

Модификаторы `const`

Получает все контрольные точки строк.

<a id="entry-99d642523eb748"></a>

### `get_code_completion_option(index: int) → Dictionary`

[code_edit.cpp, строка 2496](../source/scene/6b3879fe8504d7.html#f117)

Модификаторы `const`

Получает параметр завершения в `index`. Возвращаемый [Словарь] имеет следующие ключевые значения:
`kind`: `CodeCompletionKind`
`display_text`: Текст, отображаемый в меню автозаполнения.
`insert_text`: Текст, который должен быть вставлен при выборе этого элемента.
`font_color`: Цвет текста в меню автозаполнения.
`icon`: Значок для рисования в меню автозаполнения.
`default_value`: Значение символа.

<a id="entry-8cbe495244c4e6"></a>

### `get_code_completion_options() → Dictionary[]`

[code_edit.cpp, строка 2475](../source/scene/6b3879fe8504d7.html#f116)

Модификаторы `const`

Получает все параметры завершения, см. `get_code_completion_option` для получения информации о возвращаемом содержимом.

<a id="entry-ee6fc13570fe81"></a>

### `get_code_completion_selected_index() → int`

[code_edit.cpp, строка 2513](../source/scene/6b3879fe8504d7.html#f118)

Модификаторы `const`

Получает индекс текущего выбранного варианта завершения.

<a id="entry-d99669e5b7c82c"></a>

### `get_code_region_end_tag() → String`

[code_edit.cpp, строка 2137](../source/scene/6b3879fe8504d7.html#f84)

Модификаторы `const`

Возвращает конечный тег региона кода (без разделителя комментариев).

<a id="entry-aa90a932bc3843"></a>

### `get_code_region_start_tag() → String`

[code_edit.cpp, строка 2133](../source/scene/6b3879fe8504d7.html#f83)

Модификаторы `const`

Возвращает начальный тег региона кода (без разделителя комментариев).

<a id="entry-0713825baaced2"></a>

### `get_delimiter_end_key(delimiter_index: int) → String`

[code_edit.cpp, строка 2238](../source/scene/6b3879fe8504d7.html#f103)

Модификаторы `const`

Получает конечный ключ для индекса строки или области комментариев.

<a id="entry-520a9d1928a654"></a>

### `get_delimiter_end_position(line: int, column: int) → Vector2`

[code_edit.cpp, строка 2294](../source/scene/6b3879fe8504d7.html#f105)

Модификаторы `const`

Если `line` `column` находится в строке или комментарии, возвращает конечную позицию региона. Если нет или конец не найден, оба значения [Vector2](type-Vector2.md) будут `-1`.

<a id="entry-7e63149f63bb39"></a>

### `get_delimiter_start_key(delimiter_index: int) → String`

[code_edit.cpp, строка 2233](../source/scene/6b3879fe8504d7.html#f102)

Модификаторы `const`

Получает начальный ключ для индекса строки или области комментариев.

<a id="entry-bc771313cc61a3"></a>

### `get_delimiter_start_position(line: int, column: int) → Vector2`

[code_edit.cpp, строка 2243](../source/scene/6b3879fe8504d7.html#f104)

Модификаторы `const`

Если `line` `column` находится в строке или комментарии, возвращает начальную позицию региона. Если нет или начало не найдено, оба значения [Vector2](type-Vector2.md) будут `-1`.

<a id="entry-18653e8a464fb2"></a>

### `get_executing_lines() → PackedInt32Array`

[code_edit.cpp, строка 1663](../source/scene/6b3879fe8504d7.html#f54)

Модификаторы `const`

Получает все исполняемые строки.

<a id="entry-24cf3895ae2d42"></a>

### `get_folded_lines() → int[]`

[code_edit.cpp, строка 2087](../source/scene/6b3879fe8504d7.html#f81)

Модификаторы `const`

Возвращает все строки, которые в данный момент свернуты.

<a id="entry-baf884c12c6c66"></a>

### `get_text_for_code_completion() → String`

[code_edit.cpp, строка 2390](../source/scene/6b3879fe8504d7.html#f112)

Модификаторы `const`

Возвращает полный текст с символом `0xFFFF` в позиции курсора.

<a id="entry-efc933a17fa785"></a>

### `get_text_for_symbol_lookup() → String`

[code_edit.cpp, строка 2681](../source/scene/6b3879fe8504d7.html#f126)

Модификаторы `const`

Возвращает полный текст с символом `0xFFFF` в позиции курсора.

<a id="entry-d62f538bcc634c"></a>

### `get_text_with_cursor_char(line: int, column: int) → String`

[code_edit.cpp, строка 2694](../source/scene/6b3879fe8504d7.html#f127)

Модификаторы `const`

Возвращает полный текст с символом `0xFFFF` в указанном месте.

<a id="entry-ba4293adc893f3"></a>

### `has_auto_brace_completion_close_key(close_key: String) → bool`

[code_edit.cpp, строка 1476](../source/scene/6b3879fe8504d7.html#f33)

Модификаторы `const`

Возвращает `true`, если существует ключ закрытия `close_key`.

<a id="entry-6c00156324caa9"></a>

### `has_auto_brace_completion_open_key(open_key: String) → bool`

[code_edit.cpp, строка 1467](../source/scene/6b3879fe8504d7.html#f32)

Модификаторы `const`

Возвращает `true`, если существует открытый ключ `open_key`.

<a id="entry-4a1de7c7377026"></a>

### `has_comment_delimiter(start_key: String) → bool`

[code_edit.cpp, строка 2213](../source/scene/6b3879fe8504d7.html#f97)

Модификаторы `const`

Возвращает `true`, если существует комментарий `start_key`.

<a id="entry-d9a26a2831b87a"></a>

### `has_string_delimiter(start_key: String) → bool`

[code_edit.cpp, строка 2184](../source/scene/6b3879fe8504d7.html#f90)

Модификаторы `const`

Возвращает `true`, если строка `start_key` существует.

<a id="entry-dd154181e902ea"></a>

### `indent_lines() → void`

[code_edit.cpp, строка 1154](../source/scene/6b3879fe8504d7.html#f19)

Делает отступы во всех строках, которые выбраны или на которых есть курсор. Использует пробелы или табуляцию в зависимости от `indent_use_spaces`. См. `unindent_lines`.

<a id="entry-e4bbbe43904efd"></a>

### `is_in_comment(line: int, column: int = -1) → int`

[code_edit.cpp, строка 2229](../source/scene/6b3879fe8504d7.html#f101)

Модификаторы `const`

Возвращает индекс разделителя, если `line` `column` находится в комментарии. Если `column` не указан, вернет индекс разделителя, если вся `line` является комментарием. В противном случае `-1`.

<a id="entry-e162e8c40cb0f2"></a>

### `is_in_string(line: int, column: int = -1) → int`

[code_edit.cpp, строка 2200](../source/scene/6b3879fe8504d7.html#f94)

Модификаторы `const`

Возвращает индекс разделителя, если `line` `column` находится в строке. Если `column` не указан, вернет индекс разделителя, если вся `line` является строкой. В противном случае `-1`.

<a id="entry-116e379fcac983"></a>

### `is_line_bookmarked(line: int) → bool`

[code_edit.cpp, строка 1622](../source/scene/6b3879fe8504d7.html#f48)

Модификаторы `const`

Возвращает `true`, если данная строка добавлена в закладки. См. `set_line_as_bookmarked`.

<a id="entry-fbfb5f5af6e913"></a>

### `is_line_breakpointed(line: int) → bool`

[code_edit.cpp, строка 1593](../source/scene/6b3879fe8504d7.html#f44)

Модификаторы `const`

Возвращает `true`, если заданная строка имеет точку останова. См. `set_line_as_breakpoint`.

<a id="entry-4666d3302c7246"></a>

### `is_line_code_region_end(line: int) → bool`

[code_edit.cpp, строка 2162](../source/scene/6b3879fe8504d7.html#f87)

Модификаторы `const`

Возвращает `true`, если заданная строка является концом области кода. См. `set_code_region_tags`.

<a id="entry-161c16fd973915"></a>

### `is_line_code_region_start(line: int) → bool`

[code_edit.cpp, строка 2150](../source/scene/6b3879fe8504d7.html#f86)

Модификаторы `const`

Возвращает `true`, если заданная строка является началом области кода. См. `set_code_region_tags`.

<a id="entry-e635fab57e65d1"></a>

### `is_line_executing(line: int) → bool`

[code_edit.cpp, строка 1651](../source/scene/6b3879fe8504d7.html#f52)

Модификаторы `const`

Возвращает `true`, если заданная строка отмечена как исполняемая. См. `set_line_as_executing`.

<a id="entry-4661041ed1f08c"></a>

### `is_line_folded(line: int) → bool`

[code_edit.cpp, строка 2072](../source/scene/6b3879fe8504d7.html#f79)

Модификаторы `const`

Возвращает `true`, если заданная строка свернута. См. `fold_line`.

<a id="entry-333bac7ff34634"></a>

### `join_lines(line_ending: String = " ") → void`

[code_edit.cpp, строка 2864](../source/scene/6b3879fe8504d7.html#f136)

Объединяет все выделенные строки или строки, содержащие символ "^", со следующей строкой. Пробелы между ними будут удалены. Если следующая строка содержит контент, между ними будет вставлен параметр `line_ending`.

<a id="entry-71e129015f6921"></a>

### `move_lines_down() → void`

[code_edit.cpp, строка 2797](../source/scene/6b3879fe8504d7.html#f134)

Перемещает вниз все выделенные или имеющие курсор строки.

<a id="entry-f72995a3549d61"></a>

### `move_lines_up() → void`

[code_edit.cpp, строка 2764](../source/scene/6b3879fe8504d7.html#f133)

Перемещает вверх все выделенные или отмеченные курсором строки.

<a id="entry-40939e6d616e83"></a>

### `remove_comment_delimiter(start_key: String) → void`

[code_edit.cpp, строка 2209](../source/scene/6b3879fe8504d7.html#f96)

Удаляет разделитель комментариев с помощью `start_key`.

<a id="entry-70fcb090584ca4"></a>

### `remove_string_delimiter(start_key: String) → void`

[code_edit.cpp, строка 2180](../source/scene/6b3879fe8504d7.html#f89)

Удаляет разделитель строки с помощью `start_key`.

<a id="entry-db2718cb42dd90"></a>

### `request_code_completion(force: bool = false) → void`

[code_edit.cpp, строка 2412](../source/scene/6b3879fe8504d7.html#f113)

Выдает `code_completion_requested`, если `force` равен `true`, то все проверки будут пропущены. В противном случае будет проверяться, находится ли каретка в слове или перед префиксом. Будет игнорировать запрос, если все текущие параметры имеют тип file path, node path или signal.

<a id="entry-6ed233a6f12148"></a>

### `set_code_completion_selected_index(index: int) → void`

[code_edit.cpp, строка 2517](../source/scene/6b3879fe8504d7.html#f119)

Устанавливает текущий выбранный вариант завершения.

<a id="entry-e63883f72529e2"></a>

### `set_code_hint(code_hint: String) → void`

[code_edit.cpp, строка 2346](../source/scene/6b3879fe8504d7.html#f106)

Задает текст подсказки кода. Передайте пустую строку для очистки.

<a id="entry-7542113375f87a"></a>

### `set_code_hint_draw_below(draw_below: bool) → void`

[code_edit.cpp, строка 2355](../source/scene/6b3879fe8504d7.html#f107)

Если `true`, подсказка кода будет нарисована под основным курсором. Если `false`, подсказка кода будет нарисована над основным курсором. См. `set_code_hint`.

<a id="entry-d172e5ef1f13f9"></a>

### `set_code_region_tags(start: String = "region", end: String = "endregion") → void`

[code_edit.cpp, строка 2141](../source/scene/6b3879fe8504d7.html#f85)

Устанавливает начальный и конечный теги области кода (без разделителя комментариев).

<a id="entry-baa421f65dbfca"></a>

### `set_line_as_bookmarked(line: int, bookmarked: bool) → void`

[code_edit.cpp, строка 1616](../source/scene/6b3879fe8504d7.html#f47)

Устанавливает заданную строку как закладку. Если `true` и `gutters_draw_bookmarks` равно `true`, рисует значок `bookmark` в желобе для этой строки. См. `get_bookmarked_lines` и `is_line_bookmarked`.

<a id="entry-f92603e9f16b84"></a>

### `set_line_as_breakpoint(line: int, breakpointed: bool) → void`

[code_edit.cpp, строка 1579](../source/scene/6b3879fe8504d7.html#f43)

Устанавливает заданную строку как точку останова. Если `true` и `gutters_draw_breakpoints_gutter` равно `true`, рисует значок `breakpoint` в желобе для этой строки. См. `get_breakpointed_lines` и `is_line_breakpointed`.

<a id="entry-42579c08c0cc8e"></a>

### `set_line_as_executing(line: int, executing: bool) → void`

[code_edit.cpp, строка 1645](../source/scene/6b3879fe8504d7.html#f51)

Устанавливает заданную строку как исполняемую. Если `true` и `gutters_draw_executing_lines` равно `true`, рисует значок `executing_line` в желобе для этой строки. См. `get_executing_lines` и `is_line_executing`.

<a id="entry-dcf7f1c3799cca"></a>

### `set_symbol_lookup_word_as_valid(valid: bool) → void`

[code_edit.cpp, строка 2735](../source/scene/6b3879fe8504d7.html#f129)

Устанавливает символ, выданный `symbol_validate`, как допустимый поиск.

<a id="entry-890388f4e89c37"></a>

### `toggle_foldable_line(line: int) → void`

[code_edit.cpp, строка 2034](../source/scene/6b3879fe8504d7.html#f76)

Переключить сворачивание блока кода на указанной строке.

<a id="entry-80b08dfd2c9113"></a>

### `toggle_foldable_lines_at_carets() → void`

[code_edit.cpp, строка 2043](../source/scene/6b3879fe8504d7.html#f77)

Включает/выключает сворачивание блока кода на всех строках, на которых установлена каретка.

<a id="entry-0a278ab5794576"></a>

### `unfold_all_lines() → void`

[code_edit.cpp, строка 2014](../source/scene/6b3879fe8504d7.html#f74)

Разворачивает все сложенные строки.

<a id="entry-902cbca9407a9b"></a>

### `unfold_line(line: int) → void`

[code_edit.cpp, строка 2026](../source/scene/6b3879fe8504d7.html#f75)

Разворачивает заданную линию, если она сложена или скрыта под сложенной линией.

<a id="entry-9dac3c175f2717"></a>

### `unindent_lines() → void`

[code_edit.cpp, строка 1184](../source/scene/6b3879fe8504d7.html#f20)

Удаляет отступы всех выбранных или отмеченных курсором строк. Использует пробелы или табуляцию в зависимости от `indent_use_spaces`. Эквивалентно действию `ProjectSettings.input/ui_text_dedent`. См. `indent_lines`.

<a id="entry-e604019d7e31d6"></a>

### `update_code_completion_options(force: bool) → void`

[code_edit.cpp, строка 2468](../source/scene/6b3879fe8504d7.html#f115)

Отправляет все варианты завершения, добавленные с помощью `add_code_completion_option`. Попытается принудительно открыть меню автозаполнения, если `force` равен `true`.
**Примечание:** Это заменит всех текущих кандидатов.

## Свойства

<a id="entry-c5d0127e6efeb5"></a>

### `auto_brace_completion_enabled`

Тип `bool` · Запись `set_auto_brace_completion_enabled` · Чтение `is_auto_brace_completion_enabled` · По умолчанию `false`

Если `true`, использует `auto_brace_completion_pairs` для автоматической вставки закрывающей скобки, когда открывающая скобка вставляется при вводе или автодополнении. Также автоматически удаляет закрывающую скобку при использовании backspace на открывающей скобке.

<a id="entry-0891bf37a5cfca"></a>

### `auto_brace_completion_highlight_matching`

Тип `bool` · Запись `set_highlight_matching_braces_enabled` · Чтение `is_highlight_matching_braces_enabled` · По умолчанию `false`

Если `true`, выделяет пары фигурных скобок, когда курсор находится на одной из них, используя `auto_brace_completion_pairs`. Если пары совпадают, они будут подчеркнуты. Если фигурная скобка не совпадает, она окрашивается в `brace_mismatch_color`.

<a id="entry-21795a91e233a3"></a>

### `auto_brace_completion_pairs`

Тип `Dictionary` · Запись `set_auto_brace_completion_pairs` · Чтение `get_auto_brace_completion_pairs` · По умолчанию `{ "\"": "\"", "'": "'", "(": ")", "[": "]", "{": "}" }`

Устанавливает пары фигурных скобок для автозаполнения. Для каждой записи в словаре ключом является открывающая фигурная скобка, а значением — закрывающая фигурная скобка, которая ей соответствует. Фигурная скобка — это [Строка], состоящая из символов. См. `auto_brace_completion_enabled` и `auto_brace_completion_highlight_matching`.

<a id="entry-1206cbc4d42896"></a>

### `code_completion_enabled`

Тип `bool` · Запись `set_code_completion_enabled` · Чтение `is_code_completion_enabled` · По умолчанию `false`

Если `true`, действие `ProjectSettings.input/ui_text_completion_query` запрашивает автодополнение кода. Чтобы справиться с этим, см. `_request_code_completion` или `code_completion_requested`.

<a id="entry-4aa663e5b84dea"></a>

### `code_completion_prefixes`

Тип `String[]` · Запись `set_code_completion_prefixes` · Чтение `get_code_completion_prefixes` · По умолчанию `[]`

Устанавливает префиксы, которые будут запускать автодополнение кода.

<a id="entry-28e2e3f9205986"></a>

### `delimiter_comments`

Тип `String[]` · Запись `set_comment_delimiters` · Чтение `get_comment_delimiters` · По умолчанию `[]`

Устанавливает разделители комментариев. Все существующие разделители комментариев будут удалены.

<a id="entry-443fdb06034ab9"></a>

### `delimiter_strings`

Тип `String[]` · Запись `set_string_delimiters` · Чтение `get_string_delimiters` · По умолчанию `["' '", "\" \""]`

Устанавливает разделители строк. Все существующие разделители строк будут удалены.

<a id="entry-8db33e990efd67"></a>

### `gutters_draw_bookmarks`

Тип `bool` · Запись `set_draw_bookmarks_gutter` · Чтение `is_drawing_bookmarks_gutter` · По умолчанию `false`

Если `true`, закладки рисуются в желобе. Этот желоб используется совместно с точками останова и исполняемыми строками. См. `set_line_as_bookmarked`.

<a id="entry-5f245fd0978e6e"></a>

### `gutters_draw_breakpoints_gutter`

Тип `bool` · Запись `set_draw_breakpoints_gutter` · Чтение `is_drawing_breakpoints_gutter` · По умолчанию `false`

Если `true`, точки останова рисуются в желобе. Этот желоб используется совместно с закладками и выполняемыми строками. Щелчок по желобу переключит точку останова для строки, см. `set_line_as_breakpoint`.

<a id="entry-9d37655e3f63ba"></a>

### `gutters_draw_executing_lines`

Тип `bool` · Запись `set_draw_executing_lines_gutter` · Чтение `is_drawing_executing_lines_gutter` · По умолчанию `false`

Если `true`, то исполняемые строки отмечаются в желобе. Этот желоб используется совместно с точками останова и закладками. См. `set_line_as_executing`.

<a id="entry-c8be943993e179"></a>

### `gutters_draw_fold_gutter`

Тип `bool` · Запись `set_draw_fold_gutter` · Чтение `is_drawing_fold_gutter` · По умолчанию `false`

Если `true`, рисуется желоб сгиба. В этом желобе значок `can_fold_code_region` рисуется для каждой сгибаемой линии (см. `can_fold_line`), а значок `folded_code_region` рисуется для каждой сгибаемой линии (см. `is_line_folded`). Эти значки можно щелкнуть, чтобы переключить состояние сгиба, см. `toggle_foldable_line`. `line_folding` должен быть `true` для отображения значков.

<a id="entry-a6df7fdf5ed583"></a>

### `gutters_draw_line_numbers`

Тип `bool` · Запись `set_draw_line_numbers` · Чтение `is_draw_line_numbers_enabled` · По умолчанию `false`

Если `true`, рисуется разделитель номеров строк. Номера строк начинаются с `1` и увеличиваются для каждой строки текста. Щелчок и перетаскивание разделителя номеров строк выделит целые строки текста.

<a id="entry-6eee2709fd3c1c"></a>

### `gutters_line_numbers_min_digits`

Тип `int` · Запись `set_line_numbers_min_digits` · Чтение `get_line_numbers_min_digits` · По умолчанию `3`

Минимальная ширина в цифрах, зарезервированная для промежутка между номерами строк.

<a id="entry-90579d006fc96c"></a>

### `gutters_zero_pad_line_numbers`

Тип `bool` · Запись `set_line_numbers_zero_padded` · Чтение `is_line_numbers_zero_padded` · По умолчанию `false`

Если `true`, номера строк, нарисованные в желобе, дополняются нулями на основе общего количества строк. Требует, чтобы `gutters_draw_line_numbers` был установлен на `true`.

<a id="entry-182437221757ed"></a>

### `indent_automatic`

Тип `bool` · Запись `set_auto_indent_enabled` · Чтение `is_auto_indent_enabled` · По умолчанию `false`

Если `true`, дополнительный отступ автоматически вставляется при добавлении новой строки и нахождении префикса в `indent_automatic_prefixes`. Если найден открывающий ключ пары фигурных скобок, соответствующая закрывающая фигурная скобка будет перемещена на другую новую строку (см. `auto_brace_completion_pairs`).

<a id="entry-fcb766d06ac3c0"></a>

### `indent_automatic_prefixes`

Тип `String[]` · Запись `set_auto_indent_prefixes` · Чтение `get_auto_indent_prefixes` · По умолчанию `[":", "{", "[", "("]`

Префиксы для автоматического отступа. Используется, когда `indent_automatic` установлен в `true`.

<a id="entry-4acad8245768ad"></a>

### `indent_size`

Тип `int` · Запись `set_indent_size` · Чтение `get_indent_size` · По умолчанию `4`

Размер отступа табуляции (одно нажатие `Tab`) в символах. Если включено `indent_use_spaces`, то количество используемых пробелов.

<a id="entry-c757c872e94814"></a>

### `indent_use_spaces`

Тип `bool` · Запись `set_indent_using_spaces` · Чтение `is_indent_using_spaces` · По умолчанию `false`

Для отступов используйте пробелы вместо табуляции.

<a id="entry-f47e54251d2244"></a>

### `layout_direction`

Тип `int` · Запись `set_layout_direction` · Чтение `get_layout_direction` · Переопределяет `Control` · Перечисление `Control.LayoutDirection` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для CodeEdit.

Управляет направлением макета и направлением написания текста. Для некоторых языков (например, арабского и иврита) необходимы макеты справа налево. См. также `is_layout_rtl`.

<a id="entry-5f6143ac34a13d"></a>

### `line_folding`

Тип `bool` · Запись `set_line_folding_enabled` · Чтение `is_line_folding_enabled` · По умолчанию `false`

Если `true`, линии могут быть свернуты. В противном случае методы сворачивания линий, такие как `fold_line`, не будут работать, а `can_fold_line` всегда будет возвращать `false`. См. `gutters_draw_fold_gutter`.

<a id="entry-0f19fa04b4763b"></a>

### `line_length_guidelines`

Тип `int[]` · Запись `set_line_length_guidelines` · Чтение `get_line_length_guidelines` · По умолчанию `[]`

Рисует вертикальные линии в предоставленных столбцах. Первая запись считается основной жесткой направляющей и рисуется более заметно.

<a id="entry-645944b07b5291"></a>

### `symbol_lookup_on_click`

Тип `bool` · Запись `set_symbol_lookup_on_click_enabled` · Чтение `is_symbol_lookup_on_click_enabled` · По умолчанию `false`

Устанавливается при щелчке по проверенному слову из `symbol_validate`, должен быть выдан `symbol_lookup`.

<a id="entry-a14a12cc44a01a"></a>

### `symbol_tooltip_on_hover`

Тип `bool` · Запись `set_symbol_tooltip_on_hover_enabled` · Чтение `is_symbol_tooltip_on_hover_enabled` · По умолчанию `false`

Если `true`, то при наведении курсора на слово подается сигнал `symbol_hovered`.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Переопределяет `TextEdit` · Перечисление `Control.TextDirection` · По умолчанию `1`

Свойство унаследовано от [TextEdit](type-TextEdit.md). Здесь приведено значение для CodeEdit.

Направление написания базового текста.

## Элементы темы

<a id="entry-fcb806d6b30116"></a>

### `bookmark_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.5, 0.64, 1, 0.8)`

[Color](type-Color.md) значка закладки для строк, отмеченных закладками.

<a id="entry-09eab59f814846"></a>

### `brace_mismatch_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 0.2, 0.2, 1)`

[Color](type-Color.md) текста для выделения несовпадающих скобок.

<a id="entry-71f8989af78541"></a>

### `breakpoint_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.9, 0.29, 0.3, 1)`

[Color](type-Color.md) значка точки останова для строк, отмеченных закладками.

<a id="entry-50ce1618d29bf3"></a>

### `code_folding_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.8, 0.8, 0.8, 0.8)`

[Color](type-Color.md) для всех значков, связанных с переносом строк.

<a id="entry-463e639c591837"></a>

### `completion_background_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.17, 0.16, 0.2, 1)`

Устанавливает фон [Color](type-Color.md) для всплывающего окна автодополнения кода.

<a id="entry-4fd861d26f5776"></a>

### `completion_existing_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.87, 0.87, 0.87, 0.13)`

Подсветка фона [Цвет] для сопоставления текста в параметрах автодополнения кода.

<a id="entry-52837e17d3c00e"></a>

### `completion_scroll_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.29)`

[Цвет] полосы прокрутки во всплывающем окне автодополнения кода.

<a id="entry-ee93e260f02b03"></a>

### `completion_scroll_hovered_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.4)`

[Цвет] полосы прокрутки во всплывающем окне автодополнения кода при наведении курсора.

<a id="entry-15e0a81bdd328f"></a>

### `completion_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.26, 0.26, 0.27, 1)`

Подсветка фона [Цвет] для текущего выбранного элемента опции во всплывающем окне автодополнения кода.

<a id="entry-2fb8a41fc648b8"></a>

### `executing_line_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.98, 0.89, 0.27, 1)`

[Цвет] значка выполнения для выполнения линий.

<a id="entry-d851756f32c81b"></a>

### `folded_code_region_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.68, 0.46, 0.77, 0.2)`

[Цвет] подсветки фоновой линии для области свернутого кода.

<a id="entry-6f7050c77ab62a"></a>

### `line_length_guideline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.3, 0.5, 0.8, 0.1)`

[Цвет] основной направляющей длины линии, для второстепенных направляющих будет применено значение альфа 50%.

<a id="entry-6919cdc5cb4b03"></a>

### `line_number_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.67, 0.67, 0.67, 0.4)`

Устанавливает [Цвет] номеров строк.

<a id="entry-b69b922e5dc46e"></a>

### `completion_lines`

Категория темы `constant` · Тип `int` · По умолчанию `7`

Максимальное количество вариантов, отображаемых во всплывающем окне автодополнения кода одновременно.

<a id="entry-62afecfa721df0"></a>

### `completion_max_width`

Категория темы `constant` · Тип `int` · По умолчанию `50`

Максимальная ширина опций во всплывающем окне автодополнения кода. Опции длиннее будут обрезаны.

<a id="entry-b16674698e787b"></a>

### `completion_scroll_width`

Категория темы `constant` · Тип `int` · По умолчанию `6`

Ширина полосы прокрутки во всплывающем окне автодополнения кода.

<a id="entry-ce582c50c1591b"></a>

### `bookmark`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для рисования в области закладок для строк, отмеченных закладками.

<a id="entry-7979b8c1cb6d12"></a>

### `breakpoint`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для рисования в контрольных точек области для контрольных точек линий.

<a id="entry-52d4c0a2a7215a"></a>

### `can_fold`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для рисования в области сгиба линии, когда линию можно согнуть.

<a id="entry-6d92d22cf4f38e"></a>

### `can_fold_code_region`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для отрисовки в области сгиба строк, когда область кода может быть свернута.

<a id="entry-cfebda02910b33"></a>

### `completion_color_bg`

Категория темы `icon` · Тип `Texture2D`

Фоновая панель для окна предварительного просмотра цвета в автодополнении (видима, когда цвет полупрозрачен).

<a id="entry-b47f3001f4b2d9"></a>

### `executing_line`

Категория темы `icon` · Тип `Texture2D`

Значок для рисования в области выполнения линий выполнения.

<a id="entry-220e0a74300dab"></a>

### `folded`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для отрисовки в области сгиба линии, когда линия сложена и может быть развернута.

<a id="entry-463352aa36a002"></a>

### `folded_code_region`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для отрисовки в области сгиба строк, когда область кода свернута и может быть развернута.

<a id="entry-d7dc933f3779c3"></a>

### `folded_eol_icon`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для рисования в конце сложенной линии.

<a id="entry-b125d3477142e1"></a>

### `completion`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для всплывающего окна автодополнения кода.

## Сигналы

<a id="entry-362beddb9556b1"></a>

### `breakpoint_toggled(line: int)`

Вызывается при добавлении или удалении точки останова из строки. Если строка удаляется с помощью backspace, сигнал выдается на старой строке.

<a id="entry-7428addfbccda9"></a>

### `code_completion_requested()`

Выдается, когда пользователь запрашивает автодополнение кода. Этот сигнал не будет отправлен, если `_request_code_completion` переопределен или `code_completion_enabled` равен `false`.

<a id="entry-5cb15ea0927b95"></a>

### `symbol_hovered(symbol: String, line: int, column: int)`

Выдается, когда пользователь наводит курсор на символ. В отличие от `Control.mouse_entered`, этот сигнал выдается не сразу, а когда курсор находится над символом в течение `ProjectSettings.gui/timers/tooltip_delay_sec` секунд.
**Примечание:** `symbol_tooltip_on_hover` должен быть `true` для выдачи этого сигнала.

<a id="entry-7a8486054eced1"></a>

### `symbol_lookup(symbol: String, line: int, column: int)`

Генерируется, когда пользователь нажимает на допустимый символ.

<a id="entry-e41dee9887250a"></a>

### `symbol_validate(symbol: String)`

Вызывается, когда пользователь наводит курсор на символ. Символ должен быть проверен и на него должен быть дан ответ, вызвав `set_symbol_lookup_word_as_valid`.
**Примечание:** `symbol_lookup_on_click` должен быть `true` для выдачи этого сигнала.

## Константы и перечисления

<a id="entry-36d24270d1478c"></a>

### `KIND_CLASS`

Значение `0` · Перечисление `CodeCompletionKind`

Отмечает опцию как класс.

<a id="entry-6846f25e55d816"></a>

### `KIND_FUNCTION`

Значение `1` · Перечисление `CodeCompletionKind`

Отмечает опцию как функцию.

<a id="entry-4745a800472149"></a>

### `KIND_SIGNAL`

Значение `2` · Перечисление `CodeCompletionKind`

Отмечает опцию как сигнал Годо.

<a id="entry-1a54aab44f983a"></a>

### `KIND_VARIABLE`

Значение `3` · Перечисление `CodeCompletionKind`

Отмечает опцию как переменную.

<a id="entry-b6ceb0b80494b8"></a>

### `KIND_MEMBER`

Значение `4` · Перечисление `CodeCompletionKind`

Отмечает вариант как член.

<a id="entry-0e21d067c6fd5e"></a>

### `KIND_ENUM`

Значение `5` · Перечисление `CodeCompletionKind`

Отмечает параметр как запись перечисления.

<a id="entry-e5afbc4c7612d3"></a>

### `KIND_CONSTANT`

Значение `6` · Перечисление `CodeCompletionKind`

Отмечает опцию как константу.

<a id="entry-4b545eac955095"></a>

### `KIND_NODE_PATH`

Значение `7` · Перечисление `CodeCompletionKind`

Отмечает опцию как путь к узлу Godot.

<a id="entry-6f67fa82d63c53"></a>

### `KIND_FILE_PATH`

Значение `8` · Перечисление `CodeCompletionKind`

Отмечает опцию как путь к файлу.

<a id="entry-07dc78a784b355"></a>

### `KIND_PLAIN_TEXT`

Значение `9` · Перечисление `CodeCompletionKind`

Отмечает параметр как неклассифицированный или как обычный текст.

<a id="entry-81e750227fcbce"></a>

### `KIND_KEYWORD`

Значение `10` · Перечисление `CodeCompletionKind`

Помечает параметр как ключевое слово.

<a id="entry-ce0b7f96d11558"></a>

### `LOCATION_LOCAL`

Значение `0` · Перечисление `CodeCompletionLocation`

Параметр является локальным по отношению к местоположению запроса на автодополнение кода - например, локальной переменной. Последующее значение местоположения представляет параметры из внешнего класса, точное значение представляет, насколько они далеки (с точки зрения внутренних классов).

<a id="entry-9cc6ae52b23d7a"></a>

### `LOCATION_PARENT_MASK`

Значение `256` · Перечисление `CodeCompletionLocation`

Опция из содержащего класса или родительского класса относительно расположения запроса на автодополнение кода. Выполните побитовое ИЛИ с глубиной класса (например, `0` для локального класса, `1` для родительского, `2` для прародительского и т. д.), чтобы сохранить глубину опции в классе или родительском классе.

<a id="entry-645dcdf418880d"></a>

### `LOCATION_OTHER_USER_CODE`

Значение `512` · Перечисление `CodeCompletionLocation`

Опция взята из пользовательского кода, который не является локальным и не находится в производном классе (например, Autoload Singletons).

<a id="entry-c9cfb40d1cbed7"></a>

### `LOCATION_OTHER`

Значение `1024` · Перечисление `CodeCompletionLocation`

Опция взята из другого кода движка, не охваченного другими константами перечисления, например, встроенными классами.

## Дополнительные методы в дампе Windows

<a id="entry-6bbbc48a8d6a56"></a>

### `set_indent_size(size: int) → void`

[code_edit.cpp, строка 1068](../source/scene/6b3879fe8504d7.html#f10)

Записывает значение свойства `indent_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6d445dd391f7b"></a>

### `get_indent_size() → int`

[code_edit.cpp, строка 1083](../source/scene/6b3879fe8504d7.html#f11)

Возвращает значение свойства `indent_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-177b4039b2d588"></a>

### `set_indent_using_spaces(use_spaces: bool) → void`

[code_edit.cpp, строка 1087](../source/scene/6b3879fe8504d7.html#f12)

Записывает значение свойства `indent_use_spaces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fa7f3934082489"></a>

### `is_indent_using_spaces() → bool`

[code_edit.cpp, строка 1096](../source/scene/6b3879fe8504d7.html#f13)

Возвращает значение свойства `indent_use_spaces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0004b74758f97f"></a>

### `set_auto_indent_enabled(enable: bool) → void`

[code_edit.cpp, строка 1100](../source/scene/6b3879fe8504d7.html#f14)

Записывает значение свойства `indent_automatic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c7712bd76e9ad7"></a>

### `is_auto_indent_enabled() → bool`

[code_edit.cpp, строка 1104](../source/scene/6b3879fe8504d7.html#f15)

Возвращает значение свойства `indent_automatic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4fab0fd8c821b"></a>

### `set_auto_indent_prefixes(prefixes: typedarray::String) → void`

[code_edit.cpp, строка 1108](../source/scene/6b3879fe8504d7.html#f16)

Записывает значение свойства `indent_automatic_prefixes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b30b9e0e3a533"></a>

### `get_auto_indent_prefixes() → typedarray::String`

[code_edit.cpp, строка 1116](../source/scene/6b3879fe8504d7.html#f17)

Возвращает значение свойства `indent_automatic_prefixes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-09976713818b2c"></a>

### `set_auto_brace_completion_enabled(enable: bool) → void`

[code_edit.cpp, строка 1409](../source/scene/6b3879fe8504d7.html#f25)

Записывает значение свойства `auto_brace_completion_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9c3d5771eb06a"></a>

### `is_auto_brace_completion_enabled() → bool`

[code_edit.cpp, строка 1413](../source/scene/6b3879fe8504d7.html#f26)

Возвращает значение свойства `auto_brace_completion_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-31751615facd5b"></a>

### `set_highlight_matching_braces_enabled(enable: bool) → void`

[code_edit.cpp, строка 1417](../source/scene/6b3879fe8504d7.html#f27)

Записывает значение свойства `auto_brace_completion_highlight_matching`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a0b089e4159682"></a>

### `is_highlight_matching_braces_enabled() → bool`

[code_edit.cpp, строка 1422](../source/scene/6b3879fe8504d7.html#f28)

Возвращает значение свойства `auto_brace_completion_highlight_matching`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4dd201216e1cb0"></a>

### `set_auto_brace_completion_pairs(pairs: Dictionary) → void`

[code_edit.cpp, строка 1451](../source/scene/6b3879fe8504d7.html#f30)

Записывает значение свойства `auto_brace_completion_pairs`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4c3f269778a8e"></a>

### `get_auto_brace_completion_pairs() → Dictionary`

[code_edit.cpp, строка 1459](../source/scene/6b3879fe8504d7.html#f31)

Возвращает значение свойства `auto_brace_completion_pairs`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66ab316ad1e8cb"></a>

### `set_draw_breakpoints_gutter(enable: bool) → void`

[code_edit.cpp, строка 1499](../source/scene/6b3879fe8504d7.html#f36)

Записывает значение свойства `gutters_draw_breakpoints_gutter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a67a35d58ec89"></a>

### `is_drawing_breakpoints_gutter() → bool`

[code_edit.cpp, строка 1505](../source/scene/6b3879fe8504d7.html#f37)

Возвращает значение свойства `gutters_draw_breakpoints_gutter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16ed9b362e3441"></a>

### `set_draw_bookmarks_gutter(enable: bool) → void`

[code_edit.cpp, строка 1509](../source/scene/6b3879fe8504d7.html#f38)

Записывает значение свойства `gutters_draw_bookmarks`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1f6a756e6b038"></a>

### `is_drawing_bookmarks_gutter() → bool`

[code_edit.cpp, строка 1514](../source/scene/6b3879fe8504d7.html#f39)

Возвращает значение свойства `gutters_draw_bookmarks`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aaedf76d50bb51"></a>

### `set_draw_executing_lines_gutter(enable: bool) → void`

[code_edit.cpp, строка 1518](../source/scene/6b3879fe8504d7.html#f40)

Записывает значение свойства `gutters_draw_executing_lines`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79b6bb393ae41b"></a>

### `is_drawing_executing_lines_gutter() → bool`

[code_edit.cpp, строка 1523](../source/scene/6b3879fe8504d7.html#f41)

Возвращает значение свойства `gutters_draw_executing_lines`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9b038b3a7165d8"></a>

### `set_draw_line_numbers(enable: bool) → void`

[code_edit.cpp, строка 1674](../source/scene/6b3879fe8504d7.html#f55)

Записывает значение свойства `gutters_draw_line_numbers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb2b5f78abb715"></a>

### `is_draw_line_numbers_enabled() → bool`

[code_edit.cpp, строка 1678](../source/scene/6b3879fe8504d7.html#f56)

Возвращает значение свойства `gutters_draw_line_numbers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94532782919fa7"></a>

### `set_line_numbers_zero_padded(enable: bool) → void`

[code_edit.cpp, строка 1682](../source/scene/6b3879fe8504d7.html#f57)

Записывает значение свойства `gutters_zero_pad_line_numbers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-29d3a2cb77c79f"></a>

### `is_line_numbers_zero_padded() → bool`

[code_edit.cpp, строка 1693](../source/scene/6b3879fe8504d7.html#f58)

Возвращает значение свойства `gutters_zero_pad_line_numbers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c8c94bc566ef6f"></a>

### `set_line_numbers_min_digits(count: int) → void`

[code_edit.cpp, строка 1697](../source/scene/6b3879fe8504d7.html#f59)

Записывает значение свойства `gutters_line_numbers_min_digits`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b3956be37c3b9"></a>

### `get_line_numbers_min_digits() → int`

[code_edit.cpp, строка 1713](../source/scene/6b3879fe8504d7.html#f60)

Возвращает значение свойства `gutters_line_numbers_min_digits`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b87f8d21e5d5a"></a>

### `set_draw_fold_gutter(enable: bool) → void`

[code_edit.cpp, строка 1771](../source/scene/6b3879fe8504d7.html#f64)

Записывает значение свойства `gutters_draw_fold_gutter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad0d066d037094"></a>

### `is_drawing_fold_gutter() → bool`

[code_edit.cpp, строка 1775](../source/scene/6b3879fe8504d7.html#f65)

Возвращает значение свойства `gutters_draw_fold_gutter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c08d5c4dd30f3"></a>

### `set_line_folding_enabled(enabled: bool) → void`

[code_edit.cpp, строка 1813](../source/scene/6b3879fe8504d7.html#f67)

Записывает значение свойства `line_folding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aca27c1778c4b3"></a>

### `is_line_folding_enabled() → bool`

[code_edit.cpp, строка 1818](../source/scene/6b3879fe8504d7.html#f68)

Возвращает значение свойства `line_folding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-46909fb0032f30"></a>

### `set_string_delimiters(string_delimiters: typedarray::String) → void`

[code_edit.cpp, строка 2188](../source/scene/6b3879fe8504d7.html#f91)

Записывает значение свойства `delimiter_strings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d5b44f15de2bc"></a>

### `get_string_delimiters() → typedarray::String`

[code_edit.cpp, строка 2196](../source/scene/6b3879fe8504d7.html#f93)

Возвращает значение свойства `delimiter_strings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-28e27e437d6721"></a>

### `set_comment_delimiters(comment_delimiters: typedarray::String) → void`

[code_edit.cpp, строка 2217](../source/scene/6b3879fe8504d7.html#f98)

Записывает значение свойства `delimiter_comments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-91a505b365dead"></a>

### `get_comment_delimiters() → typedarray::String`

[code_edit.cpp, строка 2225](../source/scene/6b3879fe8504d7.html#f100)

Возвращает значение свойства `delimiter_comments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e01e36cf8daa9d"></a>

### `set_code_completion_enabled(enable: bool) → void`

[code_edit.cpp, строка 2364](../source/scene/6b3879fe8504d7.html#f108)

Записывает значение свойства `code_completion_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-397f15f5232816"></a>

### `is_code_completion_enabled() → bool`

[code_edit.cpp, строка 2368](../source/scene/6b3879fe8504d7.html#f109)

Возвращает значение свойства `code_completion_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d35cbb043e6d69"></a>

### `set_code_completion_prefixes(prefixes: typedarray::String) → void`

[code_edit.cpp, строка 2372](../source/scene/6b3879fe8504d7.html#f110)

Записывает значение свойства `code_completion_prefixes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a30f201a9e93b"></a>

### `get_code_completion_prefixes() → typedarray::String`

[code_edit.cpp, строка 2382](../source/scene/6b3879fe8504d7.html#f111)

Возвращает значение свойства `code_completion_prefixes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f3beeb5fdc040f"></a>

### `set_line_length_guidelines(guideline_columns: typedarray::int) → void`

[code_edit.cpp, строка 2662](../source/scene/6b3879fe8504d7.html#f122)

Записывает значение свойства `line_length_guidelines`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8a521872b5012c"></a>

### `get_line_length_guidelines() → typedarray::int`

[code_edit.cpp, строка 2667](../source/scene/6b3879fe8504d7.html#f123)

Возвращает значение свойства `line_length_guidelines`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a99ac2cefad97"></a>

### `set_symbol_lookup_on_click_enabled(enable: bool) → void`

[code_edit.cpp, строка 2672](../source/scene/6b3879fe8504d7.html#f124)

Записывает значение свойства `symbol_lookup_on_click`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dcd2c13728b151"></a>

### `is_symbol_lookup_on_click_enabled() → bool`

[code_edit.cpp, строка 2677](../source/scene/6b3879fe8504d7.html#f125)

Возвращает значение свойства `symbol_lookup_on_click`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-524531d8847624"></a>

### `set_symbol_tooltip_on_hover_enabled(enable: bool) → void`

[code_edit.cpp, строка 2744](../source/scene/6b3879fe8504d7.html#f130)

Записывает значение свойства `symbol_tooltip_on_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70fdffba9e7d64"></a>

### `is_symbol_tooltip_on_hover_enabled() → bool`

[code_edit.cpp, строка 2751](../source/scene/6b3879fe8504d7.html#f131)

Возвращает значение свойства `symbol_tooltip_on_hover`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/gui/code_edit.compat.inc](../source/scene/7e39ade6de1f40.html)
- [scene/gui/code_edit.cpp](../source/scene/6b3879fe8504d7.html)

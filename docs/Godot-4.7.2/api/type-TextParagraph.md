# TextParagraph

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextParagraph.xml)

Содержит абзац текста.

Абстракция над [TextServer](type-TextServer.md) для обработки одного абзаца текста.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-bbf4acd9fb4f70"></a>

### `add_object(key: Variant, size: Vector2, inline_align: int = 5, length: int = 1, baseline: float = 0.0) → bool`

[text_paragraph.cpp, строка 466](../source/scene/ac88b49db5b136.html#f22)

Аргумент `inline_align` · Перечисление `InlineAlignment`

Добавляет встроенный объект в текстовый буфер, `key` должен быть уникальным. В тексте объект представлен как `length` символов замены объекта.

<a id="entry-d9472bf722c499"></a>

### `add_string(text: String, font: Font, font_size: int, language: String = "", meta: Variant = null) → bool`

[text_paragraph.cpp, строка 451](../source/scene/ac88b49db5b136.html#f20)

Добавляет текстовый диапазон и шрифт для его отрисовки.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[text_paragraph.cpp, строка 318](../source/scene/ac88b49db5b136.html#f5)

Очищает текстовый абзац (удаляет текст и встроенные объекты).

<a id="entry-8245a3dfdce5be"></a>

### `clear_dropcap() → void`

[text_paragraph.cpp, строка 444](../source/scene/ac88b49db5b136.html#f19)

Удаляет начальную букву капитель (dropcap).

<a id="entry-c513acfc721e20"></a>

### `draw(canvas: RID, pos: Vector2, color: Color = Color(1, 1, 1, 1), dc_color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_paragraph.cpp, строка 841](../source/scene/ac88b49db5b136.html#f57)

Модификаторы `const`

Нарисуйте все строки текста и буквицы в элементе холста в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-e0f4057a2aa45d"></a>

### `draw_dropcap(canvas: RID, pos: Vector2, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_paragraph.cpp, строка 1082](../source/scene/ac88b49db5b136.html#f61)

Модификаторы `const`

Нарисуйте буквицу в элементе холста в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-438c4628a39936"></a>

### `draw_dropcap_outline(canvas: RID, pos: Vector2, outline_size: int = 1, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_paragraph.cpp, строка 1107](../source/scene/ac88b49db5b136.html#f62)

Модификаторы `const`

Нарисуйте контур буквицы в элементе холста в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-ac66bb07c38bca"></a>

### `draw_line(canvas: RID, pos: Vector2, line: int, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_paragraph.cpp, строка 1132](../source/scene/ac88b49db5b136.html#f63)

Модификаторы `const`

Нарисуйте одну строку текста в элементе холста в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-f44d43413f2a35"></a>

### `draw_line_outline(canvas: RID, pos: Vector2, line: int, outline_size: int = 1, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_paragraph.cpp, строка 1148](../source/scene/ac88b49db5b136.html#f64)

Модификаторы `const`

Нарисовать контур одной строки текста в элементе холста в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-1d3d29bf80ec80"></a>

### `draw_outline(canvas: RID, pos: Vector2, outline_size: int = 1, color: Color = Color(1, 1, 1, 1), dc_color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_paragraph.cpp, строка 945](../source/scene/ac88b49db5b136.html#f58)

Модификаторы `const`

Нарисовать контуры всех строк текста и буквицы в элементе холста в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-442eee6c947340"></a>

### `duplicate() → TextParagraph`

[text_paragraph.cpp, строка 329](../source/scene/ac88b49db5b136.html#f6)

Модификаторы `const`

Дублирует этот [TextParagraph](type-TextParagraph.md).

<a id="entry-2862e10bc1d8bf"></a>

### `get_dropcap_lines() → int`

[text_paragraph.cpp, строка 837](../source/scene/ac88b49db5b136.html#f56)

Модификаторы `const`

Возвращает количество строк, используемых в dropcap (буквицей).

<a id="entry-105bd21e924f7c"></a>

### `get_dropcap_rid() → RID`

[text_paragraph.cpp, строка 314](../source/scene/ac88b49db5b136.html#f4)

Модификаторы `const`

Возвращает RID текстового буфера буквицы.

<a id="entry-5bf85adc092bd4"></a>

### `get_dropcap_size() → Vector2`

[text_paragraph.cpp, строка 831](../source/scene/ac88b49db5b136.html#f55)

Модификаторы `const`

Возвращает размер ограничивающего прямоугольника буквицы.

<a id="entry-9d569c63364ee0"></a>

### `get_inferred_direction() → int`

[text_paragraph.cpp, строка 399](../source/scene/ac88b49db5b136.html#f13)

Модификаторы `const`

Перечисление результата `TextServer.Direction`

Возвращает направление написания текста, выведенное алгоритмом BiDi.

<a id="entry-00931a94d371df"></a>

### `get_line_ascent(line: int) → float`

[text_paragraph.cpp, строка 791](../source/scene/ac88b49db5b136.html#f50)

Модификаторы `const`

Возвращает высоту текстовой строки (количество пикселей над базовой линией для горизонтальной компоновки или слева от базовой линии для вертикальной).

<a id="entry-c0a04c25f1fbde"></a>

### `get_line_count() → int`

[text_paragraph.cpp, строка 643](../source/scene/ac88b49db5b136.html#f41)

Модификаторы `const`

Возвращает количество строк в абзаце.

<a id="entry-5177ce7427fc94"></a>

### `get_line_descent(line: int) → float`

[text_paragraph.cpp, строка 799](../source/scene/ac88b49db5b136.html#f51)

Модификаторы `const`

Возвращает смещение текстовой строки (количество пикселей ниже базовой линии для горизонтальной компоновки или справа от базовой линии для вертикальной).

<a id="entry-c691455f0480b5"></a>

### `get_line_object_rect(line: int, key: Variant) → Rect2`

[text_paragraph.cpp, строка 684](../source/scene/ac88b49db5b136.html#f47)

Модификаторы `const`

Возвращает ограничивающий прямоугольник встроенного объекта.

<a id="entry-ad1a588161ebdb"></a>

### `get_line_objects(line: int) → Array`

[text_paragraph.cpp, строка 676](../source/scene/ac88b49db5b136.html#f46)

Модификаторы `const`

Возвращает массив встроенных объектов в строке.

<a id="entry-d3bdbc871b8cb1"></a>

### `get_line_range(line: int) → Vector2i`

[text_paragraph.cpp, строка 783](../source/scene/ac88b49db5b136.html#f49)

Модификаторы `const`

Возвращает диапазон символов строки.

<a id="entry-c49effabba295d"></a>

### `get_line_rid(line: int) → RID`

[text_paragraph.cpp, строка 306](../source/scene/ac88b49db5b136.html#f3)

Модификаторы `const`

Возвращает RID буфера строки TextServer.

<a id="entry-eb96cd75420329"></a>

### `get_line_size(line: int) → Vector2`

[text_paragraph.cpp, строка 775](../source/scene/ac88b49db5b136.html#f48)

Модификаторы `const`

Возвращает размер ограничивающего прямоугольника строки текста. Возвращаемый размер округляется в большую сторону.

<a id="entry-a2c305dfb63f22"></a>

### `get_line_underline_position(line: int) → float`

[text_paragraph.cpp, строка 815](../source/scene/ac88b49db5b136.html#f53)

Модификаторы `const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-241ff23c2c2e2a"></a>

### `get_line_underline_thickness(line: int) → float`

[text_paragraph.cpp, строка 823](../source/scene/ac88b49db5b136.html#f54)

Модификаторы `const`

Возвращает толщину подчеркивания.

<a id="entry-a111a8116c8398"></a>

### `get_line_width(line: int) → float`

[text_paragraph.cpp, строка 807](../source/scene/ac88b49db5b136.html#f52)

Модификаторы `const`

Возвращает ширину (для горизонтального расположения) или высоту (для вертикального расположения) строки текста.

<a id="entry-2dcbb20acaf901"></a>

### `get_non_wrapped_size() → Vector2`

[text_paragraph.cpp, строка 581](../source/scene/ac88b49db5b136.html#f38)

Модификаторы `const`

Возвращает размер ограничивающей рамки абзаца без переносов строк.

<a id="entry-81173bde8ce417"></a>

### `get_range() → Vector2i`

[text_paragraph.cpp, строка 637](../source/scene/ac88b49db5b136.html#f40)

Модификаторы `const`

Возвращает диапазон символов абзаца/параграфа.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[text_paragraph.cpp, строка 302](../source/scene/ac88b49db5b136.html#f2)

Модификаторы `const`

Возвращает полный строковый буфер RID TextServer.

<a id="entry-083eaa2c80d1a6"></a>

### `get_size() → Vector2`

[text_paragraph.cpp, строка 588](../source/scene/ac88b49db5b136.html#f39)

Модификаторы `const`

Возвращает размер ограничивающей рамки абзаца.

<a id="entry-1d96e0b9600f3e"></a>

### `has_object(key: Variant) → bool`

[text_paragraph.cpp, строка 482](../source/scene/ac88b49db5b136.html#f24)

Модификаторы `const`

Возвращает `true`, если объект с `key` встроен в этот текстовый буфер заданной формы.

<a id="entry-d93d52a95dd2d7"></a>

### `hit_test(coords: Vector2) → int`

[text_paragraph.cpp, строка 1048](../source/scene/ac88b49db5b136.html#f59)

Модификаторы `const`

Возвращает смещение символа каретки в указанных координатах. Эта функция всегда возвращает допустимую позицию.

<a id="entry-37a1d123d0d89b"></a>

### `resize_object(key: Variant, size: Vector2, inline_align: int = 5, baseline: float = 0.0) → bool`

[text_paragraph.cpp, строка 474](../source/scene/ac88b49db5b136.html#f23)

Аргумент `inline_align` · Перечисление `InlineAlignment`

Устанавливает новый размер и выравнивание внедренного объекта.

<a id="entry-68d041e51b1895"></a>

### `set_bidi_override(override: Array) → void`

[text_paragraph.cpp, строка 459](../source/scene/ac88b49db5b136.html#f21)

Переопределяет BiDi для структурированного текста.
Диапазоны переопределения должны охватывать весь исходный текст без перекрытий. Алгоритм BiDi будет использоваться для каждого диапазона отдельно.

<a id="entry-86e50f57aec0b7"></a>

### `set_dropcap(text: String, font: Font, font_size: int, dropcap_margins: Rect2 = Rect2(0, 0, 0, 0), language: String = "") → bool`

[text_paragraph.cpp, строка 434](../source/scene/ac88b49db5b136.html#f18)

Устанавливает буквицу, переопределяет ранее установленную буквицу. Буквица — декоративный элемент в начале абзаца, который больше остального текста.

<a id="entry-05581b79e38689"></a>

### `tab_align(tab_stops: PackedFloat32Array) → void`

[text_paragraph.cpp, строка 505](../source/scene/ac88b49db5b136.html#f27)

Выравнивает абзац по указанным позициям табуляции.

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_alignment` · Чтение `get_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Горизонтальное выравнивание абзаца.

<a id="entry-8351506d5057ae"></a>

### `break_flags`

Тип `int` · Запись `set_break_flags` · Чтение `get_break_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true` · По умолчанию `3`

Правила переноса строк. Для получения дополнительной информации см. [TextServer](type-TextServer.md).

<a id="entry-55a28b3aaed81e"></a>

### `custom_punctuation`

Тип `String` · Запись `set_custom_punctuation` · Чтение `get_custom_punctuation` · По умолчанию `""`

Пользовательский список знаков препинания, используемый для разбиения слов. Если задана пустая строка, используются значения сервера по умолчанию.

<a id="entry-f77d472db447e9"></a>

### `direction`

Тип `int` · Запись `set_direction` · Чтение `get_direction` · Перечисление `TextServer.Direction` · По умолчанию `0`

Направление написания текста.

<a id="entry-3f3dc589fc0d1f"></a>

### `ellipsis_char`

Тип `String` · Запись `set_ellipsis_char` · Чтение `get_ellipsis_char` · По умолчанию `"…"`

Символ многоточия, используемый для обрезки текста.

<a id="entry-320cca7f3c7f59"></a>

### `justification_flags`

Тип `int` · Запись `set_justification_flags` · Чтение `get_justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true` · По умолчанию `163`

Правила выравнивания заливки линий.

<a id="entry-745b69ab5fe31b"></a>

### `line_spacing`

Тип `float` · Запись `set_line_spacing` · Чтение `get_line_spacing` · По умолчанию `0.0`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-26d5b274e16fd7"></a>

### `max_lines_visible`

Тип `int` · Запись `set_max_lines_visible` · Чтение `get_max_lines_visible` · По умолчанию `-1`

Ограничивает количество отображаемых строк текста.

<a id="entry-210348836050cb"></a>

### `orientation`

Тип `int` · Запись `set_orientation` · Чтение `get_orientation` · Перечисление `TextServer.Orientation` · По умолчанию `0`

Ориентация текста.

<a id="entry-591a3867a25a7c"></a>

### `preserve_control`

Тип `bool` · Запись `set_preserve_control` · Чтение `get_preserve_control` · По умолчанию `false`

Если установлено значение `true`, текст будет отображать управляющие символы.

<a id="entry-7c201712a334ae"></a>

### `preserve_invalid`

Тип `bool` · Запись `set_preserve_invalid` · Чтение `get_preserve_invalid` · По умолчанию `true`

Если установлено значение `true`, в тексте будут отображаться недопустимые символы.

<a id="entry-1bfe8fae2e73cd"></a>

### `text_overrun_behavior`

Тип `int` · Запись `set_text_overrun_behavior` · Чтение `get_text_overrun_behavior` · Перечисление `TextServer.OverrunBehavior` · По умолчанию `0`

Поведение обрезки, когда текст превышает заданную ширину абзаца.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `float` · Запись `set_width` · Чтение `get_width` · По умолчанию `-1.0`

Ширина абзаца.

## Дополнительные методы в дампе Windows

<a id="entry-1f1e48d8c2fcd8"></a>

### `set_direction(direction: enum::TextServer.Direction) → void`

[text_paragraph.cpp, строка 384](../source/scene/ac88b49db5b136.html#f11)

Записывает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be1f6c02a7934"></a>

### `get_direction() → enum::TextServer.Direction`

[text_paragraph.cpp, строка 392](../source/scene/ac88b49db5b136.html#f12)

Возвращает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-19bb33c4527014"></a>

### `set_custom_punctuation(custom_punctuation: String) → void`

[text_paragraph.cpp, строка 406](../source/scene/ac88b49db5b136.html#f14)

Записывает значение свойства `custom_punctuation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e4bf1efd512ab8"></a>

### `get_custom_punctuation() → String`

[text_paragraph.cpp, строка 413](../source/scene/ac88b49db5b136.html#f15)

Возвращает значение свойства `custom_punctuation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c239bc5bdecb0"></a>

### `set_orientation(orientation: enum::TextServer.Orientation) → void`

[text_paragraph.cpp, строка 419](../source/scene/ac88b49db5b136.html#f16)

Записывает значение свойства `orientation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fa45f4673d8f3"></a>

### `get_orientation() → enum::TextServer.Orientation`

[text_paragraph.cpp, строка 427](../source/scene/ac88b49db5b136.html#f17)

Возвращает значение свойства `orientation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e7cb3b0771b07a"></a>

### `set_preserve_invalid(enabled: bool) → void`

[text_paragraph.cpp, строка 356](../source/scene/ac88b49db5b136.html#f7)

Записывает значение свойства `preserve_invalid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6fbf381a5c3e9a"></a>

### `get_preserve_invalid() → bool`

[text_paragraph.cpp, строка 364](../source/scene/ac88b49db5b136.html#f8)

Возвращает значение свойства `preserve_invalid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-848d6096b679f7"></a>

### `set_preserve_control(enabled: bool) → void`

[text_paragraph.cpp, строка 370](../source/scene/ac88b49db5b136.html#f9)

Записывает значение свойства `preserve_control`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4de812769b80f"></a>

### `get_preserve_control() → bool`

[text_paragraph.cpp, строка 378](../source/scene/ac88b49db5b136.html#f10)

Возвращает значение свойства `preserve_control`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-93c58520f3dea2"></a>

### `set_alignment(alignment: enum::HorizontalAlignment) → void`

[text_paragraph.cpp, строка 488](../source/scene/ac88b49db5b136.html#f25)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ba3a2917c52c3"></a>

### `get_alignment() → enum::HorizontalAlignment`

[text_paragraph.cpp, строка 501](../source/scene/ac88b49db5b136.html#f26)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c9e54284adefa"></a>

### `set_break_flags(flags: bitfield::TextServer.LineBreakFlag) → void`

[text_paragraph.cpp, строка 525](../source/scene/ac88b49db5b136.html#f30)

Записывает значение свойства `break_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-574bf7f59ae77a"></a>

### `get_break_flags() → bitfield::TextServer.LineBreakFlag`

[text_paragraph.cpp, строка 534](../source/scene/ac88b49db5b136.html#f31)

Возвращает значение свойства `break_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3e1ab05bc4fbb8"></a>

### `set_justification_flags(flags: bitfield::TextServer.JustificationFlag) → void`

[text_paragraph.cpp, строка 512](../source/scene/ac88b49db5b136.html#f28)

Записывает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5f05c17aee137"></a>

### `get_justification_flags() → bitfield::TextServer.JustificationFlag`

[text_paragraph.cpp, строка 521](../source/scene/ac88b49db5b136.html#f29)

Возвращает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-580b2ea613181d"></a>

### `set_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[text_paragraph.cpp, строка 538](../source/scene/ac88b49db5b136.html#f32)

Записывает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4967d8c85ff72b"></a>

### `get_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[text_paragraph.cpp, строка 547](../source/scene/ac88b49db5b136.html#f33)

Возвращает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20f673b698b786"></a>

### `set_ellipsis_char(char: String) → void`

[text_paragraph.cpp, строка 551](../source/scene/ac88b49db5b136.html#f34)

Записывает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0e8990a885603"></a>

### `get_ellipsis_char() → String`

[text_paragraph.cpp, строка 564](../source/scene/ac88b49db5b136.html#f35)

Возвращает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d363c3d6a914ec"></a>

### `set_width(width: float) → void`

[text_paragraph.cpp, строка 568](../source/scene/ac88b49db5b136.html#f36)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d5e533722fa77"></a>

### `get_width() → float`

[text_paragraph.cpp, строка 577](../source/scene/ac88b49db5b136.html#f37)

Возвращает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5a5dc17d446a07"></a>

### `set_max_lines_visible(max_lines_visible: int) → void`

[text_paragraph.cpp, строка 650](../source/scene/ac88b49db5b136.html#f42)

Записывает значение свойства `max_lines_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f6bd471f42abc"></a>

### `get_max_lines_visible() → int`

[text_paragraph.cpp, строка 659](../source/scene/ac88b49db5b136.html#f43)

Возвращает значение свойства `max_lines_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2b34a7cabccc6"></a>

### `set_line_spacing(line_spacing: float) → void`

[text_paragraph.cpp, строка 663](../source/scene/ac88b49db5b136.html#f44)

Записывает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7266e48beecbba"></a>

### `get_line_spacing() → float`

[text_paragraph.cpp, строка 672](../source/scene/ac88b49db5b136.html#f45)

Возвращает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/text_paragraph.compat.inc](../source/scene/476594c8a37e63.html)
- [scene/resources/text_paragraph.cpp](../source/scene/ac88b49db5b136.html)
- [scene/resources/text_paragraph.h](../source/scene/13cbf6cc3ddb70.html)

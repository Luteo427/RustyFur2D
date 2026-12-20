# TextLine

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextLine.xml)

Содержит строку текста.

Абстракция над [TextServer](type-TextServer.md) для обработки одной строки текста.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-bbf4acd9fb4f70"></a>

### `add_object(key: Variant, size: Vector2, inline_align: int = 5, length: int = 1, baseline: float = 0.0) → bool`

[text_line.cpp, строка 226](../source/scene/67e9eee62d0c38.html#f16)

Аргумент `inline_align` · Перечисление `InlineAlignment`

Добавляет встроенный объект в текстовый буфер, `key` должен быть уникальным. В тексте объект представлен как `length` символов замены объекта.

<a id="entry-d9472bf722c499"></a>

### `add_string(text: String, font: Font, font_size: int, language: String = "", meta: Variant = null) → bool`

[text_line.cpp, строка 219](../source/scene/67e9eee62d0c38.html#f15)

Добавляет текстовый диапазон и шрифт для его отрисовки.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[text_line.cpp, строка 152](../source/scene/67e9eee62d0c38.html#f3)

Очищает текстовую строку (удаляет текст и встроенные объекты).

<a id="entry-78e270f1a22463"></a>

### `draw(canvas: RID, pos: Vector2, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_line.cpp, строка 394](../source/scene/67e9eee62d0c38.html#f38)

Модификаторы `const`

Нарисовать текст на холсте в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-caf93284ee4b4f"></a>

### `draw_outline(canvas: RID, pos: Vector2, outline_size: int = 1, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_line.cpp, строка 441](../source/scene/67e9eee62d0c38.html#f39)

Модификаторы `const`

Нарисовать текст на холсте в заданной позиции с `color`. `pos` указывает верхний левый угол ограничивающего прямоугольника. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-34b3dd22410206"></a>

### `duplicate() → TextLine`

[text_line.cpp, строка 156](../source/scene/67e9eee62d0c38.html#f4)

Модификаторы `const`

Дублирует этот [TextLine](type-TextLine.md).

<a id="entry-9d569c63364ee0"></a>

### `get_inferred_direction() → int`

[text_line.cpp, строка 201](../source/scene/67e9eee62d0c38.html#f11)

Модификаторы `const`

Перечисление результата `TextServer.Direction`

Возвращает направление написания текста, выведенное алгоритмом BiDi.

<a id="entry-fb3e12fbefe72a"></a>

### `get_line_ascent() → float`

[text_line.cpp, строка 369](../source/scene/67e9eee62d0c38.html#f33)

Модификаторы `const`

Возвращает высоту текста (количество пикселей над базовой линией для горизонтального расположения или слева от базовой линии для вертикального расположения).

<a id="entry-b6a84d30254830"></a>

### `get_line_descent() → float`

[text_line.cpp, строка 374](../source/scene/67e9eee62d0c38.html#f34)

Модификаторы `const`

Возвращает смещение текста (количество пикселей ниже базовой линии для горизонтальной компоновки или справа от базовой линии для вертикальной).

<a id="entry-c0cff9c706fa7e"></a>

### `get_line_underline_position() → float`

[text_line.cpp, строка 384](../source/scene/67e9eee62d0c38.html#f36)

Модификаторы `const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-60c08cf196f250"></a>

### `get_line_underline_thickness() → float`

[text_line.cpp, строка 389](../source/scene/67e9eee62d0c38.html#f37)

Модификаторы `const`

Возвращает толщину подчеркивания.

<a id="entry-3a5b254de33a33"></a>

### `get_line_width() → float`

[text_line.cpp, строка 379](../source/scene/67e9eee62d0c38.html#f35)

Модификаторы `const`

Возвращает ширину (для горизонтального расположения) или высоту (для вертикального расположения) текста.

<a id="entry-4d4a802122d25f"></a>

### `get_object_rect(key: Variant) → Rect2`

[text_line.cpp, строка 246](../source/scene/67e9eee62d0c38.html#f20)

Модификаторы `const`

Возвращает ограничивающий прямоугольник встроенного объекта.

<a id="entry-8c0dd0c43c88c3"></a>

### `get_objects() → Array`

[text_line.cpp, строка 242](../source/scene/67e9eee62d0c38.html#f19)

Модификаторы `const`

Возвращает массив встроенных объектов.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[text_line.cpp, строка 148](../source/scene/67e9eee62d0c38.html#f2)

Модификаторы `const`

Возвращает RID буфера TextServer.

<a id="entry-083eaa2c80d1a6"></a>

### `get_size() → Vector2`

[text_line.cpp, строка 364](../source/scene/67e9eee62d0c38.html#f32)

Модификаторы `const`

Возвращает размер ограничивающего прямоугольника текста.

<a id="entry-1d96e0b9600f3e"></a>

### `has_object(key: Variant) → bool`

[text_line.cpp, строка 237](../source/scene/67e9eee62d0c38.html#f18)

Модификаторы `const`

Возвращает `true`, если в эту строку встроен объект с `key`.

<a id="entry-fbbb4e388db0ca"></a>

### `hit_test(coords: float) → int`

[text_line.cpp, строка 488](../source/scene/67e9eee62d0c38.html#f40)

Модификаторы `const`

Возвращает смещение символа каретки на указанное смещение пикселей на базовой линии. Эта функция всегда возвращает допустимую позицию.

<a id="entry-37a1d123d0d89b"></a>

### `resize_object(key: Variant, size: Vector2, inline_align: int = 5, baseline: float = 0.0) → bool`

[text_line.cpp, строка 232](../source/scene/67e9eee62d0c38.html#f17)

Аргумент `inline_align` · Перечисление `InlineAlignment`

Устанавливает новый размер и выравнивание внедренного объекта.

<a id="entry-68d041e51b1895"></a>

### `set_bidi_override(override: Array) → void`

[text_line.cpp, строка 214](../source/scene/67e9eee62d0c38.html#f14)

Переопределяет BiDi для структурированного текста.
Диапазоны переопределения должны охватывать весь исходный текст без перекрытий. Алгоритм BiDi будет использоваться для каждого диапазона отдельно.

<a id="entry-05581b79e38689"></a>

### `tab_align(tab_stops: PackedFloat32Array) → void`

[text_line.cpp, строка 306](../source/scene/67e9eee62d0c38.html#f23)

Выравнивает текст по указанным позициям табуляции.

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_horizontal_alignment` · Чтение `get_horizontal_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Устанавливает выравнивание текста внутри строки так, как если бы строка была горизонтальной.

<a id="entry-f77d472db447e9"></a>

### `direction`

Тип `int` · Запись `set_direction` · Чтение `get_direction` · Перечисление `TextServer.Direction` · По умолчанию `0`

Направление написания текста.

<a id="entry-3f3dc589fc0d1f"></a>

### `ellipsis_char`

Тип `String` · Запись `set_ellipsis_char` · Чтение `get_ellipsis_char` · По умолчанию `"…"`

Символ многоточия, используемый для обрезки текста.

<a id="entry-f826edb6c33e8e"></a>

### `flags`

Тип `int` · Запись `set_flags` · Чтение `get_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true` · По умолчанию `3`

Правила выравнивания строк. Для получения дополнительной информации см. [TextServer](type-TextServer.md).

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

Тип `int` · Запись `set_text_overrun_behavior` · Чтение `get_text_overrun_behavior` · Перечисление `TextServer.OverrunBehavior` · По умолчанию `3`

Поведение обрезки, когда текст превышает установленную ширину текстовой строки.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `float` · Запись `set_width` · Чтение `get_width` · По умолчанию `-1.0`

Ширина текстовой строки.

## Дополнительные методы в дампе Windows

<a id="entry-1f1e48d8c2fcd8"></a>

### `set_direction(direction: enum::TextServer.Direction) → void`

[text_line.cpp, строка 192](../source/scene/67e9eee62d0c38.html#f9)

Записывает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be1f6c02a7934"></a>

### `get_direction() → enum::TextServer.Direction`

[text_line.cpp, строка 197](../source/scene/67e9eee62d0c38.html#f10)

Возвращает значение свойства `direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c239bc5bdecb0"></a>

### `set_orientation(orientation: enum::TextServer.Orientation) → void`

[text_line.cpp, строка 205](../source/scene/67e9eee62d0c38.html#f12)

Записывает значение свойства `orientation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fa45f4673d8f3"></a>

### `get_orientation() → enum::TextServer.Orientation`

[text_line.cpp, строка 210](../source/scene/67e9eee62d0c38.html#f13)

Возвращает значение свойства `orientation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e7cb3b0771b07a"></a>

### `set_preserve_invalid(enabled: bool) → void`

[text_line.cpp, строка 174](../source/scene/67e9eee62d0c38.html#f5)

Записывает значение свойства `preserve_invalid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6fbf381a5c3e9a"></a>

### `get_preserve_invalid() → bool`

[text_line.cpp, строка 179](../source/scene/67e9eee62d0c38.html#f6)

Возвращает значение свойства `preserve_invalid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-848d6096b679f7"></a>

### `set_preserve_control(enabled: bool) → void`

[text_line.cpp, строка 183](../source/scene/67e9eee62d0c38.html#f7)

Записывает значение свойства `preserve_control`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4de812769b80f"></a>

### `get_preserve_control() → bool`

[text_line.cpp, строка 188](../source/scene/67e9eee62d0c38.html#f8)

Возвращает значение свойства `preserve_control`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d363c3d6a914ec"></a>

### `set_width(width: float) → void`

[text_line.cpp, строка 350](../source/scene/67e9eee62d0c38.html#f30)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d5e533722fa77"></a>

### `get_width() → float`

[text_line.cpp, строка 360](../source/scene/67e9eee62d0c38.html#f31)

Возвращает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[text_line.cpp, строка 291](../source/scene/67e9eee62d0c38.html#f21)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[text_line.cpp, строка 302](../source/scene/67e9eee62d0c38.html#f22)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ed7fbc35a874e8"></a>

### `set_flags(flags: bitfield::TextServer.JustificationFlag) → void`

[text_line.cpp, строка 311](../source/scene/67e9eee62d0c38.html#f24)

Записывает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8bd3081e401483"></a>

### `get_flags() → bitfield::TextServer.JustificationFlag`

[text_line.cpp, строка 318](../source/scene/67e9eee62d0c38.html#f25)

Возвращает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-580b2ea613181d"></a>

### `set_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[text_line.cpp, строка 322](../source/scene/67e9eee62d0c38.html#f26)

Записывает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4967d8c85ff72b"></a>

### `get_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[text_line.cpp, строка 329](../source/scene/67e9eee62d0c38.html#f27)

Возвращает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20f673b698b786"></a>

### `set_ellipsis_char(char: String) → void`

[text_line.cpp, строка 333](../source/scene/67e9eee62d0c38.html#f28)

Записывает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0e8990a885603"></a>

### `get_ellipsis_char() → String`

[text_line.cpp, строка 346](../source/scene/67e9eee62d0c38.html#f29)

Возвращает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/text_line.compat.inc](../source/scene/66a1ddeb23a92d.html)
- [scene/resources/text_line.cpp](../source/scene/67e9eee62d0c38.html)

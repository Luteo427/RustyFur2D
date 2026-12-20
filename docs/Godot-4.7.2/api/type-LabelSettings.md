# LabelSettings

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LabelSettings.xml)

Предоставляет общие настройки для настройки текста в [Label](type-Label.md).

[LabelSettings](type-LabelSettings.md) — это ресурс, который предоставляет общие настройки для настройки текста в [Label](type-Label.md). Он будет иметь приоритет над свойствами, определенными в `Control.theme`. Ресурс может быть общим для нескольких меток и изменяться на лету, поэтому это удобный и гибкий способ настройки стиля текста.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-96390391e9fd90"></a>

### `add_stacked_outline(index: int = -1) → void`

[label_settings.cpp, строка 267](../source/scene/f3d0cf35cfe1d5.html#f25)

Добавляет новый сложенный контур к метке по указанному `index`. Если `index` равен `-1`, новый сложенный контур будет добавлен в конец списка.

<a id="entry-4e54d53271f920"></a>

### `add_stacked_shadow(index: int = -1) → void`

[label_settings.cpp, строка 336](../source/scene/f3d0cf35cfe1d5.html#f35)

Добавляет новую стекированную тень к метке с указанным `index`. Если `index` равен `-1`, новая стекированная тень будет добавлена в конец списка.

<a id="entry-7fa8cead052721"></a>

### `get_stacked_outline_color(index: int) → Color`

[label_settings.cpp, строка 314](../source/scene/f3d0cf35cfe1d5.html#f31)

Модификаторы `const`

Возвращает цвет сложенного контура в `index`.

<a id="entry-ef3d3d052ac0f7"></a>

### `get_stacked_outline_size(index: int) → int`

[label_settings.cpp, строка 301](../source/scene/f3d0cf35cfe1d5.html#f29)

Модификаторы `const`

Возвращает размер сложенного контура в `index`.

<a id="entry-815b05200a5e18"></a>

### `get_stacked_shadow_color(index: int) → Color`

[label_settings.cpp, строка 383](../source/scene/f3d0cf35cfe1d5.html#f41)

Модификаторы `const`

Возвращает цвет стекированной тени в `index`.

<a id="entry-1328aac90db9f6"></a>

### `get_stacked_shadow_offset(index: int) → Vector2`

[label_settings.cpp, строка 370](../source/scene/f3d0cf35cfe1d5.html#f39)

Модификаторы `const`

Возвращает смещение стекированной тени в `index`.

<a id="entry-67f0af48e7537a"></a>

### `get_stacked_shadow_outline_size(index: int) → int`

[label_settings.cpp, строка 396](../source/scene/f3d0cf35cfe1d5.html#f43)

Модификаторы `const`

Возвращает размер контура стекированной тени в `index`.

<a id="entry-b5174a64ce808c"></a>

### `move_stacked_outline(from_index: int, to_position: int) → void`

[label_settings.cpp, строка 277](../source/scene/f3d0cf35cfe1d5.html#f26)

Перемещает сложенный контур с индексом `from_index` в заданную позицию `to_position` в массиве.

<a id="entry-edf7841722f246"></a>

### `move_stacked_shadow(from_index: int, to_position: int) → void`

[label_settings.cpp, строка 346](../source/scene/f3d0cf35cfe1d5.html#f36)

Перемещает сложенную тень по индексу `from_index` в заданную позицию `to_position` в массиве.

<a id="entry-47965671d4ccda"></a>

### `remove_stacked_outline(index: int) → void`

[label_settings.cpp, строка 286](../source/scene/f3d0cf35cfe1d5.html#f27)

Удаляет сложенный контур по индексу `index`.

<a id="entry-fa5995254f6c9a"></a>

### `remove_stacked_shadow(index: int) → void`

[label_settings.cpp, строка 355](../source/scene/f3d0cf35cfe1d5.html#f37)

Удаляет накопленную тень по индексу `index`.

<a id="entry-628872d9e9e152"></a>

### `set_stacked_outline_color(index: int, color: Color) → void`

[label_settings.cpp, строка 306](../source/scene/f3d0cf35cfe1d5.html#f30)

Устанавливает цвет сложенного контура, идентифицированного заданным `index`, на `color`.

<a id="entry-e99b82cf41d9b9"></a>

### `set_stacked_outline_size(index: int, size: int) → void`

[label_settings.cpp, строка 293](../source/scene/f3d0cf35cfe1d5.html#f28)

Устанавливает размер сложенного контура, идентифицированного заданным `index`, равным `size`.

<a id="entry-bc63c31a07e1be"></a>

### `set_stacked_shadow_color(index: int, color: Color) → void`

[label_settings.cpp, строка 375](../source/scene/f3d0cf35cfe1d5.html#f40)

Устанавливает цвет тени, идентифицированной указанным `index`, на `color`.

<a id="entry-d3b9ced627781d"></a>

### `set_stacked_shadow_offset(index: int, offset: Vector2) → void`

[label_settings.cpp, строка 362](../source/scene/f3d0cf35cfe1d5.html#f38)

Устанавливает смещение тени, идентифицированной заданным `index`, на `offset`.

<a id="entry-070545f936ef80"></a>

### `set_stacked_shadow_outline_size(index: int, size: int) → void`

[label_settings.cpp, строка 388](../source/scene/f3d0cf35cfe1d5.html#f42)

Устанавливает размер контура тени, идентифицированной указанным `index`, на `size`.

## Свойства

<a id="entry-2d84a3a9ce5a47"></a>

### `font`

Тип `Font` · Запись `set_font` · Чтение `get_font`

[Font](type-Font.md), используемый для текста.

<a id="entry-25f32a65f28727"></a>

### `font_color`

Тип `Color` · Запись `set_font_color` · Чтение `get_font_color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет текста.

<a id="entry-3484ccec4da677"></a>

### `font_size`

Тип `int` · Запись `set_font_size` · Чтение `get_font_size` · По умолчанию `16`

Размер текста.

<a id="entry-745b69ab5fe31b"></a>

### `line_spacing`

Тип `float` · Запись `set_line_spacing` · Чтение `get_line_spacing` · По умолчанию `3.0`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-8d730f7719e714"></a>

### `outline_color`

Тип `Color` · Запись `set_outline_color` · Чтение `get_outline_color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет контура.

<a id="entry-049e6709611bf0"></a>

### `outline_size`

Тип `int` · Запись `set_outline_size` · Чтение `get_outline_size` · По умолчанию `0`

Размер обводки текста.

<a id="entry-debea4b83325a6"></a>

### `paragraph_spacing`

Тип `float` · Запись `set_paragraph_spacing` · Чтение `get_paragraph_spacing` · По умолчанию `0.0`

Вертикальный интервал между абзацами. Добавляется поверх `line_spacing`.

<a id="entry-1d7a4692e73c74"></a>

### `shadow_color`

Тип `Color` · Запись `set_shadow_color` · Чтение `get_shadow_color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет эффекта тени. Если альфа равен `0`, тень не будет нарисована.

<a id="entry-a32168903db8b6"></a>

### `shadow_offset`

Тип `Vector2` · Запись `set_shadow_offset` · Чтение `get_shadow_offset` · По умолчанию `Vector2(1, 1)`

Смещение эффекта тени в пикселях.

<a id="entry-a89da3664e36e7"></a>

### `shadow_size`

Тип `int` · Запись `set_shadow_size` · Чтение `get_shadow_size` · По умолчанию `1`

Размер эффекта тени.

<a id="entry-42ea273acad787"></a>

### `stacked_outline_count`

Тип `int` · Запись `set_stacked_outline_count` · Чтение `get_stacked_outline_count` · По умолчанию `0`

Количество сложенных контуров.

<a id="entry-15201093c142dc"></a>

### `stacked_outline_{index}/color`

Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Цвет контура по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. stacked_outline_count - 1`.

<a id="entry-36270f3c1eb820"></a>

### `stacked_outline_{index}/size`

Тип `int` · По умолчанию `0`

Размер контура по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. stacked_outline_count - 1`.

<a id="entry-591543023b54d5"></a>

### `stacked_shadow_count`

Тип `int` · Запись `set_stacked_shadow_count` · Чтение `get_stacked_shadow_count` · По умолчанию `0`

Количество наложенных друг на друга теней.

<a id="entry-f0df4dc91c98c3"></a>

### `stacked_shadow_{index}/color`

Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Цвет тени по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. stacked_shadow_count - 1`.

<a id="entry-b1b1aa5fd70985"></a>

### `stacked_shadow_{index}/offset`

Тип `Vector2` · По умолчанию `Vector2(1, 1)`

Смещение тени по `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. stacked_shadow_count - 1`.

<a id="entry-af47ad507208ba"></a>

### `stacked_shadow_{index}/outline_size`

Тип `int` · По умолчанию `0`

Размер контура тени по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. stacked_shadow_count - 1`.

## Дополнительные методы в дампе Windows

<a id="entry-48b67233a2fa61"></a>

### `set_line_spacing(spacing: float) → void`

[label_settings.cpp, строка 134](../source/scene/f3d0cf35cfe1d5.html#f2)

Записывает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7266e48beecbba"></a>

### `get_line_spacing() → float`

[label_settings.cpp, строка 141](../source/scene/f3d0cf35cfe1d5.html#f3)

Возвращает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2fe3a332d6f459"></a>

### `set_paragraph_spacing(spacing: float) → void`

[label_settings.cpp, строка 145](../source/scene/f3d0cf35cfe1d5.html#f4)

Записывает значение свойства `paragraph_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1492625b3d9e35"></a>

### `get_paragraph_spacing() → float`

[label_settings.cpp, строка 152](../source/scene/f3d0cf35cfe1d5.html#f5)

Возвращает значение свойства `paragraph_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5e38748a77cb94"></a>

### `set_font(font: Font) → void`

[label_settings.cpp, строка 156](../source/scene/f3d0cf35cfe1d5.html#f6)

Записывает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92058ceab59915"></a>

### `get_font() → Font`

[label_settings.cpp, строка 169](../source/scene/f3d0cf35cfe1d5.html#f7)

Возвращает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6235a78860c62"></a>

### `set_font_size(size: int) → void`

[label_settings.cpp, строка 173](../source/scene/f3d0cf35cfe1d5.html#f8)

Записывает значение свойства `font_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ceb45751e76610"></a>

### `get_font_size() → int`

[label_settings.cpp, строка 180](../source/scene/f3d0cf35cfe1d5.html#f9)

Возвращает значение свойства `font_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11ac605cbbcd9"></a>

### `set_font_color(color: Color) → void`

[label_settings.cpp, строка 184](../source/scene/f3d0cf35cfe1d5.html#f10)

Записывает значение свойства `font_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f308756401fc4c"></a>

### `get_font_color() → Color`

[label_settings.cpp, строка 191](../source/scene/f3d0cf35cfe1d5.html#f11)

Возвращает значение свойства `font_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2023c410b7e5e0"></a>

### `set_outline_size(size: int) → void`

[label_settings.cpp, строка 195](../source/scene/f3d0cf35cfe1d5.html#f12)

Записывает значение свойства `outline_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e01b9c0789b31"></a>

### `get_outline_size() → int`

[label_settings.cpp, строка 202](../source/scene/f3d0cf35cfe1d5.html#f13)

Возвращает значение свойства `outline_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9d6014d2d8f7da"></a>

### `set_outline_color(color: Color) → void`

[label_settings.cpp, строка 206](../source/scene/f3d0cf35cfe1d5.html#f14)

Записывает значение свойства `outline_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ae4f78653e2426"></a>

### `get_outline_color() → Color`

[label_settings.cpp, строка 213](../source/scene/f3d0cf35cfe1d5.html#f15)

Возвращает значение свойства `outline_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f1a0d8604c781"></a>

### `set_shadow_size(size: int) → void`

[label_settings.cpp, строка 217](../source/scene/f3d0cf35cfe1d5.html#f16)

Записывает значение свойства `shadow_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32d7f9319c9d8b"></a>

### `get_shadow_size() → int`

[label_settings.cpp, строка 224](../source/scene/f3d0cf35cfe1d5.html#f17)

Возвращает значение свойства `shadow_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6cd275d803cbe"></a>

### `set_shadow_color(color: Color) → void`

[label_settings.cpp, строка 228](../source/scene/f3d0cf35cfe1d5.html#f18)

Записывает значение свойства `shadow_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fa5265836e5579"></a>

### `get_shadow_color() → Color`

[label_settings.cpp, строка 235](../source/scene/f3d0cf35cfe1d5.html#f19)

Возвращает значение свойства `shadow_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e3ad7069a36f6e"></a>

### `set_shadow_offset(offset: Vector2) → void`

[label_settings.cpp, строка 239](../source/scene/f3d0cf35cfe1d5.html#f20)

Записывает значение свойства `shadow_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dcbab7151c6e8c"></a>

### `get_shadow_offset() → Vector2`

[label_settings.cpp, строка 246](../source/scene/f3d0cf35cfe1d5.html#f21)

Возвращает значение свойства `shadow_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dbd8a6c8f2ca50"></a>

### `get_stacked_outline_count() → int`

[label_settings.cpp, строка 254](../source/scene/f3d0cf35cfe1d5.html#f23)

Возвращает значение свойства `stacked_outline_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-26c28a5ffb9bb5"></a>

### `set_stacked_outline_count(count: int) → void`

[label_settings.cpp, строка 258](../source/scene/f3d0cf35cfe1d5.html#f24)

Записывает значение свойства `stacked_outline_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6c98492e46b62b"></a>

### `get_stacked_shadow_count() → int`

[label_settings.cpp, строка 323](../source/scene/f3d0cf35cfe1d5.html#f33)

Возвращает значение свойства `stacked_shadow_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5863724cbec10b"></a>

### `set_stacked_shadow_count(count: int) → void`

[label_settings.cpp, строка 327](../source/scene/f3d0cf35cfe1d5.html#f34)

Записывает значение свойства `stacked_shadow_count`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/label_settings.cpp](../source/scene/f3d0cf35cfe1d5.html)
- [scene/resources/label_settings.h](../source/scene/755e0bb2705919.html)

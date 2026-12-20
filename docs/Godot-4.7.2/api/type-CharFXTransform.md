# CharFXTransform

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CharFXTransform.xml)

Управляет тем, как будет отображаться отдельный символ в [RichTextEffect](type-RichTextEffect.md).

Задавая различные свойства этого объекта, вы можете управлять тем, как будут отображаться отдельные символы в [RichTextEffect](type-RichTextEffect.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [BBCode in RichTextLabel](../manual/tutorials/ui/bbcode_in_richtextlabel.html)

## Свойства

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(0, 0, 0, 1)` · keywords `colour`

Цвет, которым будет нарисован персонаж.

<a id="entry-eab06f3a424d26"></a>

### `elapsed_time`

Тип `float` · Запись `set_elapsed_time` · Чтение `get_elapsed_time` · По умолчанию `0.0`

Время, прошедшее с момента добавления [RichTextLabel](type-RichTextLabel.md) в дерево сцены (в секундах). Время останавливается, когда [RichTextLabel](type-RichTextLabel.md) приостанавливается (см. `Node.process_mode`). Сбрасывается, когда текст в [RichTextLabel](type-RichTextLabel.md) изменяется.
**Примечание:** Время все еще идет, пока [RichTextLabel](type-RichTextLabel.md) скрыт.

<a id="entry-bb5ee87234b182"></a>

### `env`

Тип `Dictionary` · Запись `set_environment` · Чтение `get_environment` · По умолчанию `{}`

Содержит аргументы, переданные в открывающем теге BBCode. По умолчанию аргументы являются строками; если их содержимое соответствует типу, например [bool](type-bool.md), [int](type-int.md) или [float](type-float.md), они будут преобразованы автоматически. Цветовые коды в форме `#rrggbb` или `#rgb` будут преобразованы в непрозрачный [Color](type-Color.md). Строковые аргументы не могут содержать пробелы, даже если они заключены в кавычки. 
Если они присутствуют, кавычки также будут присутствовать в конечной строке. Например, открывающий тег BBCode `[example foo=hello bar=true baz=42 color=#ffffff]` будет сопоставлен со следующим [Dictionary](type-Dictionary.md):


```
{"foo": "hello", "bar": true, "baz": 42, "color": Color(1, 1, 1, 1)}
```

<a id="entry-2d84a3a9ce5a47"></a>

### `font`

Тип `RID` · Запись `set_font` · Чтение `get_font` · По умолчанию `RID()`

[TextServer](type-TextServer.md) RID шрифта, используемого для отображения глифа, это значение можно использовать с методами `TextServer.font_*` для получения информации о шрифте.
**Примечание:** Только для чтения. Установка этого свойства не повлияет на рисование.

<a id="entry-d050da3840e93c"></a>

### `glyph_count`

Тип `int` · Запись `set_glyph_count` · Чтение `get_glyph_count` · По умолчанию `0`

Количество глифов в кластере графем. Это значение задается в первом глифе кластера.
**Примечание:** Только для чтения. Установка этого свойства не повлияет на рисование.

<a id="entry-df988fc05d12bc"></a>

### `glyph_flags`

Тип `int` · Запись `set_glyph_flags` · Чтение `get_glyph_flags` · По умолчанию `0`

Флаги глифов. См. `TextServer.GraphemeFlag` для получения дополнительной информации.
**Примечание:** Только для чтения. Установка этого свойства не повлияет на рисование.

<a id="entry-97f5442c24b677"></a>

### `glyph_index`

Тип `int` · Запись `set_glyph_index` · Чтение `get_glyph_index` · По умолчанию `0`

Индекс глифа, специфичный для `font`. Если вы хотите заменить этот глиф, используйте `TextServer.font_get_glyph_index` с `font`, чтобы получить новый индекс глифа для одного символа.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение позиции, с которой будет нарисован символ (в пикселях).

<a id="entry-e37718f7f0bff5"></a>

### `outline`

Тип `bool` · Запись `set_outline` · Чтение `is_outline` · По умолчанию `false`

Если `true`, FX-преобразование вызывается для контурного рисования.
**Примечание:** Только для чтения. Установка этого свойства не повлияет на рисование.

<a id="entry-a0f1fc78365224"></a>

### `range`

Тип `Vector2i` · Запись `set_range` · Чтение `get_range` · По умолчанию `Vector2i(0, 0)`

Абсолютный диапазон символов в строке, соответствующий глифу.
**Примечание:** Только для чтения. Установка этого свойства не повлияет на рисование.

<a id="entry-a2413f6234d905"></a>

### `relative_index`

Тип `int` · Запись `set_relative_index` · Чтение `get_relative_index` · По умолчанию `0`

Смещение символа глифа относительно текущего пользовательского блока [RichTextEffect](type-RichTextEffect.md).
**Примечание:** Только для чтения. Установка этого свойства не повлияет на рисование.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform2D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform2D(1, 0, 0, 1, 0, 0)`

Текущее преобразование текущего глифа. Его можно переопределить (например, управляя положением и вращением из кривой). Вы также можете изменить существующее значение, чтобы применить преобразования поверх других эффектов.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visibility` · Чтение `is_visible` · По умолчанию `true`

Если `true`, символ будет нарисован. Если `false`, символ будет скрыт. Символы вокруг скрытых символов будут переформатированы, чтобы занять пространство скрытых символов. Если это нежелательно, вместо этого установите их `color` на `Color(1, 1, 1, 0)`.

## Дополнительные методы в дампе Windows

<a id="entry-a1b2dd2bc00641"></a>

### `get_transform() → Transform2D`

[rich_text_effect.h, строка 61](../source/scene/0df4467965c830.html#f1)

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e0dc5b66f7a33"></a>

### `set_transform(transform: Transform2D) → void`

[rich_text_effect.h, строка 60](../source/scene/0df4467965c830.html#f0)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c580857da78380"></a>

### `get_range() → Vector2i`

[rich_text_effect.h, строка 63](../source/scene/0df4467965c830.html#f2)

Возвращает значение свойства `range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8acdfadc609abc"></a>

### `set_range(range: Vector2i) → void`

[rich_text_effect.h, строка 64](../source/scene/0df4467965c830.html#f3)

Записывает значение свойства `range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-097efd0b9ce72a"></a>

### `get_elapsed_time() → float`

[rich_text_effect.h, строка 66](../source/scene/0df4467965c830.html#f4)

Возвращает значение свойства `elapsed_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79209466ab90e6"></a>

### `set_elapsed_time(time: float) → void`

[rich_text_effect.h, строка 67](../source/scene/0df4467965c830.html#f5)

Записывает значение свойства `elapsed_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[rich_text_effect.h, строка 69](../source/scene/0df4467965c830.html#f6)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7394d0fbc0a133"></a>

### `set_visibility(visibility: bool) → void`

[rich_text_effect.h, строка 70](../source/scene/0df4467965c830.html#f7)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-789f690dbfdc58"></a>

### `is_outline() → bool`

[rich_text_effect.h, строка 72](../source/scene/0df4467965c830.html#f8)

Возвращает значение свойства `outline`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1487c799e143c6"></a>

### `set_outline(outline: bool) → void`

[rich_text_effect.h, строка 73](../source/scene/0df4467965c830.html#f9)

Записывает значение свойства `outline`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[rich_text_effect.h, строка 75](../source/scene/0df4467965c830.html#f10)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[rich_text_effect.h, строка 76](../source/scene/0df4467965c830.html#f11)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[rich_text_effect.h, строка 78](../source/scene/0df4467965c830.html#f12)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[rich_text_effect.h, строка 79](../source/scene/0df4467965c830.html#f13)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a3f84abfe654b"></a>

### `get_environment() → Dictionary`

[rich_text_effect.h, строка 96](../source/scene/0df4467965c830.html#f24)

Возвращает значение свойства `env`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4366a4b441874"></a>

### `set_environment(environment: Dictionary) → void`

[rich_text_effect.h, строка 97](../source/scene/0df4467965c830.html#f25)

Записывает значение свойства `env`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da6ffeb7aca3d7"></a>

### `get_glyph_index() → int`

[rich_text_effect.h, строка 81](../source/scene/0df4467965c830.html#f14)

Возвращает значение свойства `glyph_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df27614cfcc6ba"></a>

### `set_glyph_index(glyph_index: int) → void`

[rich_text_effect.h, строка 82](../source/scene/0df4467965c830.html#f15)

Записывает значение свойства `glyph_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b28e2c0cda98a5"></a>

### `get_relative_index() → int`

[rich_text_effect.h, строка 90](../source/scene/0df4467965c830.html#f20)

Возвращает значение свойства `relative_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11877349327dc4"></a>

### `set_relative_index(relative_index: int) → void`

[rich_text_effect.h, строка 91](../source/scene/0df4467965c830.html#f21)

Записывает значение свойства `relative_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-28cc1cc559004e"></a>

### `get_glyph_count() → int`

[rich_text_effect.h, строка 87](../source/scene/0df4467965c830.html#f18)

Возвращает значение свойства `glyph_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f30c653f90c759"></a>

### `set_glyph_count(glyph_count: int) → void`

[rich_text_effect.h, строка 88](../source/scene/0df4467965c830.html#f19)

Записывает значение свойства `glyph_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5edd22546e4a9d"></a>

### `get_glyph_flags() → int`

[rich_text_effect.h, строка 84](../source/scene/0df4467965c830.html#f16)

Возвращает значение свойства `glyph_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7055f1e281ef76"></a>

### `set_glyph_flags(glyph_flags: int) → void`

[rich_text_effect.h, строка 85](../source/scene/0df4467965c830.html#f17)

Записывает значение свойства `glyph_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-234adbb1636722"></a>

### `get_font() → RID`

[rich_text_effect.h, строка 93](../source/scene/0df4467965c830.html#f22)

Возвращает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-024fb741a12671"></a>

### `set_font(font: RID) → void`

[rich_text_effect.h, строка 94](../source/scene/0df4467965c830.html#f23)

Записывает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/gui/rich_text_effect.cpp](../source/scene/911d2bc5f6cc93.html)
- [scene/gui/rich_text_effect.h](../source/scene/0df4467965c830.html)

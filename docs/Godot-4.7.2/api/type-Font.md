# Font

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Font.xml)

Абстрактный базовый класс для шрифтов и вариаций шрифтов.

Абстрактный базовый класс для разных типов шрифтов. Имеет методы для рисования текста и интроспекции символов шрифта.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-e5f8f577850560"></a>

### `draw_char(canvas_item: RID, pos: Vector2, char: int, font_size: int, modulate: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → float`

[font.cpp, строка 508](../source/scene/07f3eb2cdda886.html#f33)

Модификаторы `const`

Нарисуйте один символ Unicode `char` на элементе холста, используя шрифт, в заданной позиции, с цветом `modulate`. `pos` указывает базовую линию, а не верхнюю. Чтобы рисовать сверху, *ascent* необходимо добавить к оси Y. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
**Примечание:** Не используйте эту функцию для рисования строк посимвольно, используйте вместо этого `draw_string` или [TextLine](type-TextLine.md).

<a id="entry-ec73ff301eb0b0"></a>

### `draw_char_outline(canvas_item: RID, pos: Vector2, char: int, font_size: int, size: int = -1, modulate: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → float`

[font.cpp, строка 522](../source/scene/07f3eb2cdda886.html#f34)

Модификаторы `const`

Нарисуйте контур одного символа Unicode `char` в элементе холста, используя шрифт, в заданной позиции, с цветом `modulate` и размером контура `size`. `pos` указывает базовую линию, а не верхнюю. Чтобы рисовать сверху, *ascent* необходимо добавить к оси Y. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
**Примечание:** Не используйте эту функцию для рисования строк посимвольно, вместо этого используйте `draw_string` или [TextLine](type-TextLine.md).

<a id="entry-7a0dcdbb2c6a48"></a>

### `draw_multiline_string(canvas_item: RID, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, max_lines: int = -1, modulate: Color = Color(1, 1, 1, 1), brk_flags: int = 3, justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[font.cpp, строка 400](../source/scene/07f3eb2cdda886.html#f29)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `brk_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Разбивает `text` на строки, используя правила, заданные `brk_flags`, и рисует его в элементе холста, используя шрифт, в заданной позиции, с цветом `modulate`, опционально обрезая ширину и выравнивая по горизонтали. `pos` указывает базовую линию первой строки, а не верхнюю. Чтобы рисовать сверху, *ascent* необходимо добавить к оси Y. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
См. также `CanvasItem.draw_multiline_string`.

<a id="entry-e23c6d91ce6009"></a>

### `draw_multiline_string_outline(canvas_item: RID, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, max_lines: int = -1, size: int = 1, modulate: Color = Color(1, 1, 1, 1), brk_flags: int = 3, justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[font.cpp, строка 463](../source/scene/07f3eb2cdda886.html#f31)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `brk_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Разбивает `text` на строки, используя правила, заданные `brk_flags`, и рисует контур текста в элементе холста, используя шрифт, в заданной позиции, с цветом `modulate` и размером контура `size`, опционально обрезая ширину и выравнивая по горизонтали. `pos` указывает базовую линию первой строки, а не верх. Чтобы рисовать сверху, *ascent* необходимо добавить к оси Y. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
См. также `CanvasItem.draw_multiline_string_outline`.

<a id="entry-d7540e8254619c"></a>

### `draw_string(canvas_item: RID, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, modulate: Color = Color(1, 1, 1, 1), justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[font.cpp, строка 368](../source/scene/07f3eb2cdda886.html#f28)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Нарисуйте `text` на элементе холста, используя шрифт, в заданной позиции, с `modulate` цветом, опционально обрезав ширину и выровняв по горизонтали. `pos` указывает базовую линию, а не верх. Чтобы рисовать сверху, *ascent* необходимо добавить к оси Y. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
См. также `CanvasItem.draw_string`.

<a id="entry-71ff6075c5cac1"></a>

### `draw_string_outline(canvas_item: RID, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, size: int = 1, modulate: Color = Color(1, 1, 1, 1), justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[font.cpp, строка 431](../source/scene/07f3eb2cdda886.html#f30)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Нарисовать `text` контур в элементе холста, используя шрифт, в заданной позиции, с `modulate` цветом и `size` размером контура, опционально обрезая ширину и выравнивая по горизонтали. `pos` указывает базовую линию, а не верх. Чтобы рисовать сверху, *ascent* необходимо добавить к оси Y. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
См. также `CanvasItem.draw_string_outline`.

<a id="entry-3772d0810b5427"></a>

### `find_variation(variation_coordinates: Dictionary, face_index: int = 0, strength: float = 0.0, transform: Transform2D = Transform2D(1, 0, 0, 1, 0, 0), spacing_top: int = 0, spacing_bottom: int = 0, spacing_space: int = 0, spacing_glyph: int = 0, baseline_offset: float = 0.0, palette_index: int = 0, custom_colors: PackedColorArray = PackedColorArray()) → RID`

[font.h, строка 127](../source/scene/34bd7bdcc664be.html#f5)

Модификаторы `const`

Возвращает [TextServer](type-TextServer.md) RID кэша шрифтов для определенной вариации.

<a id="entry-73c9e75f7e92c1"></a>

### `get_ascent(font_size: int = 16) → float`

[font.cpp, строка 229](../source/scene/07f3eb2cdda886.html#f11)

Модификаторы `const`

Возвращает максимальное значение подъема шрифта (количество пикселей над базовой линией) для данного шрифта и всех резервных шрифтов.
**Примечание:** Реальный подъем строки зависит от контекста и может значительно отличаться от значения, возвращаемого этой функцией. Используйте его только в качестве приблизительной оценки (например, как подъем пустой строки).

<a id="entry-e1680c75281b75"></a>

### `get_char_size(char: int, font_size: int) → Vector2`

[font.cpp, строка 495](../source/scene/07f3eb2cdda886.html#f32)

Модификаторы `const`

Возвращает размер символа. Не учитывает кернинг.
**Примечание:** Не используйте эту функцию для вычисления ширины строки символ за символом, вместо этого используйте `get_string_size` или [TextLine](type-TextLine.md). Возвращаемая высота — это высота шрифта (см. также `get_height`) и не имеет отношения к высоте глифа.

<a id="entry-fa4a2c3b80547b"></a>

### `get_descent(font_size: int = 16) → float`

[font.cpp, строка 240](../source/scene/07f3eb2cdda886.html#f12)

Модификаторы `const`

Возвращает максимальное значение наклона шрифта (количество пикселей ниже базовой линии) для данного шрифта и всех резервных шрифтов.
**Примечание:** Реальный наклон строки зависит от контекста и может значительно отличаться от значения, возвращаемого этой функцией. Используйте его только в качестве приблизительной оценки (например, как наклон пустой строки).

<a id="entry-62ff9d4887c505"></a>

### `get_face_count() → int`

[font.cpp, строка 581](../source/scene/07f3eb2cdda886.html#f41)

Модификаторы `const`

Возвращает количество шрифтов в коллекции TrueType / OpenType.

<a id="entry-bb27d3d1f54f75"></a>

### `get_font_name() → String`

[font.cpp, строка 273](../source/scene/07f3eb2cdda886.html#f15)

Модификаторы `const`

Возвращает имя семейства шрифтов.

<a id="entry-3948d3f69217c1"></a>

### `get_font_stretch() → int`

[font.cpp, строка 305](../source/scene/07f3eb2cdda886.html#f23)

Модификаторы `const`

Возвращает величину растяжения шрифта по сравнению с нормальной шириной. Процентное значение между `50%` и `200%`.

<a id="entry-0f1fd8dc8a700c"></a>

### `get_font_style() → int`

[font.cpp, строка 297](../source/scene/07f3eb2cdda886.html#f21)

Модификаторы `const`

Перечисление результата `TextServer.FontStyle`

Возвращает флаги стиля шрифта.

<a id="entry-137cc24752323d"></a>

### `get_font_style_name() → String`

[font.cpp, строка 293](../source/scene/07f3eb2cdda886.html#f20)

Модификаторы `const`

Возвращает имя стиля шрифта.

<a id="entry-7d6be77ed9716b"></a>

### `get_font_weight() → int`

[font.cpp, строка 301](../source/scene/07f3eb2cdda886.html#f22)

Модификаторы `const`

Возвращает жирность (начертание) шрифта. Значение в диапазоне `100...999`, нормальный шрифт — `400`, жирный шрифт — `700`.

<a id="entry-f781174adca1fb"></a>

### `get_height(font_size: int = 16) → float`

[font.cpp, строка 217](../source/scene/07f3eb2cdda886.html#f10)

Модификаторы `const`

Возвращает общую среднюю высоту шрифта (подъем плюс спуск) в пикселях.
**Примечание:** Реальная высота строки зависит от контекста и может значительно отличаться от значения, возвращаемого этой функцией. Используйте ее только как грубую оценку (например, как высоту пустой строки).

<a id="entry-c6b64c877e9551"></a>

### `get_multiline_string_size(text: String, alignment: int = 0, width: float = -1, font_size: int = 16, max_lines: int = -1, brk_flags: int = 3, justification_flags: int = 3, direction: int = 0, orientation: int = 0) → Vector2`

[font.cpp, строка 344](../source/scene/07f3eb2cdda886.html#f27)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `brk_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Возвращает размер ограничивающего прямоугольника строки, разбитой на строки, с учетом кернинга и продвижения.
См. также `draw_multiline_string`.

<a id="entry-4df93af1cb4d24"></a>

### `get_opentype_features() → Dictionary`

[font.cpp, строка 309](../source/scene/07f3eb2cdda886.html#f24)

Модификаторы `const`

Возвращает набор тегов функций OpenType. Дополнительная информация: [Теги функций OpenType](https://docs.microsoft.com/en-us/typography/opentype/spec/featuretags).

<a id="entry-69230c76ae638c"></a>

### `get_ot_name_strings() → Dictionary`

[font.cpp, строка 289](../source/scene/07f3eb2cdda886.html#f19)

Модификаторы `const`

Возвращает [Dictionary](type-Dictionary.md) со строками названий шрифтов OpenType (локализованные названия шрифтов, версия, описание, информация о лицензии, пример текста и т. д.).

<a id="entry-74e30fb24d6354"></a>

### `get_palette_colors(index: int) → PackedColorArray`

[font.cpp, строка 285](../source/scene/07f3eb2cdda886.html#f18)

Модификаторы `const`

Возвращает массив в предопределенной цветовой палитре по адресу `index`. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов. Цвета можно переопределить с помощью [FontVariation](type-FontVariation.md).

<a id="entry-e49be77349f856"></a>

### `get_palette_count() → int`

[font.cpp, строка 277](../source/scene/07f3eb2cdda886.html#f16)

Модификаторы `const`

Возвращает количество предопределенных цветовых палитр. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов.

<a id="entry-6200d6f609a77e"></a>

### `get_palette_name(index: int) → String`

[font.cpp, строка 281](../source/scene/07f3eb2cdda886.html#f17)

Модификаторы `const`

Возвращает название предопределенной цветовой палитры по адресу `index`. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов.

<a id="entry-8f858e8f8a3756"></a>

### `get_rids() → RID[]`

[font.cpp, строка 209](../source/scene/07f3eb2cdda886.html#f9)

Модификаторы `const`

Возвращает [Array](type-Array.md) допустимых [Font](type-Font.md) [RID](type-RID.md), которые можно передать методам [TextServer](type-TextServer.md).

<a id="entry-cdca11b7a84fb2"></a>

### `get_spacing(spacing: int) → int`

[font.h, строка 149](../source/scene/34bd7bdcc664be.html#f7)

Модификаторы `const`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Возвращает величину интервала для заданного типа `spacing`.

<a id="entry-61974b8ce4bf99"></a>

### `get_string_size(text: String, alignment: int = 0, width: float = -1, font_size: int = 16, justification_flags: int = 3, direction: int = 0, orientation: int = 0) → Vector2`

[font.cpp, строка 319](../source/scene/07f3eb2cdda886.html#f26)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Возвращает размер ограничивающего прямоугольника однострочной строки с учетом кернинга, продвижения и субпиксельного позиционирования. См. также `get_multiline_string_size` и `draw_string`.
Например, чтобы получить размер строки, отображаемый однострочной меткой (Label), используйте:



```gdscript
var string_size = $Label.get_theme_font("font").get_string_size($Label.text, HORIZONTAL_ALIGNMENT_LEFT, -1, $Label.get_theme_font_size("font_size"))
```




```csharp
Label label = GetNode<Label>("Label");
Vector2 stringSize = label.GetThemeFont("font").GetStringSize(label.Text, HorizontalAlignment.Left, -1, label.GetThemeFontSize("font_size"));
```



**Примечание:** Поскольку кернинг, продвижение и субпиксельное позиционирование учитываются `get_string_size`, использование отдельных вызовов `get_string_size` для подстрок строки, а затем сложение результатов вернет другой результат по сравнению с использованием одного вызова `get_string_size` для всей строки.
**Примечание:** Реальная высота строки зависит от контекста и может значительно отличаться от значения, возвращаемого `get_height`.

<a id="entry-60530f8ff81061"></a>

### `get_supported_chars() → String`

[font.cpp, строка 549](../source/scene/07f3eb2cdda886.html#f36)

Модификаторы `const`

Возвращает строку, содержащую все символы, доступные в шрифте.
Если заданный символ включен в более чем один источник данных шрифта, он появляется только один раз в возвращаемой строке.

<a id="entry-7bb8e6af37e41d"></a>

### `get_supported_feature_list() → Dictionary`

[font.cpp, строка 573](../source/scene/07f3eb2cdda886.html#f39)

Модификаторы `const`

Возвращает список функций OpenType, поддерживаемых шрифтом.

<a id="entry-e4f3877ee1abec"></a>

### `get_supported_variation_list() → Dictionary`

[font.cpp, строка 577](../source/scene/07f3eb2cdda886.html#f40)

Модификаторы `const`

Возвращает список поддерживаемых [координат вариантов](https://docs.microsoft.com/en-us/typography/opentype/spec/dvaraxisreg), каждая координата возвращается как `tag: Vector3i(min_value,max_value,default_value)`.
Вариации шрифта позволяют непрерывно изменять характеристики глифов вдоль некоторой заданной оси дизайна, такой как толщина, ширина или наклон.
Чтобы распечатать доступные оси вариаций переменного шрифта:


```
var fv = FontVariation.new()
fv.base_font = load("res://RobotoFlex.ttf")
var variation_list = fv.get_supported_variation_list()
for tag in variation_list:
	var name = TextServerManager.get_primary_interface().tag_to_name(tag)
	var values = variation_list[tag]
	print("variation axis: %s (%d)\n\tmin, max, default: %s" % [name, tag, values])
```


**Примечание:** Чтобы задать и получить координаты вариации [FontVariation](type-FontVariation.md), используйте `FontVariation.variation_opentype`.

<a id="entry-c44c8165f6ea72"></a>

### `get_underline_position(font_size: int = 16) → float`

[font.cpp, строка 251](../source/scene/07f3eb2cdda886.html#f13)

Модификаторы `const`

Возвращает среднее смещение подчеркивания в пикселях ниже базовой линии.
**Примечание:** Реальное положение подчеркивания строки зависит от контекста и может значительно отличаться от значения, возвращаемого этой функцией. Используйте его только как грубую оценку.

<a id="entry-79aed429ca46aa"></a>

### `get_underline_thickness(font_size: int = 16) → float`

[font.cpp, строка 262](../source/scene/07f3eb2cdda886.html#f14)

Модификаторы `const`

Возвращает среднюю толщину подчеркивания.
**Примечание:** Реальная толщина подчеркивания строки зависит от контекста и может значительно отличаться от значения, возвращаемого этой функцией. Используйте ее только как грубую оценку.

<a id="entry-3957817b1d4d82"></a>

### `has_char(char: int) → bool`

[font.cpp, строка 537](../source/scene/07f3eb2cdda886.html#f35)

Модификаторы `const`

Возвращает `true`, если в шрифте доступен символ Unicode `char`.

<a id="entry-50466c32a8f9dd"></a>

### `is_language_supported(language: String) → bool`

[font.cpp, строка 565](../source/scene/07f3eb2cdda886.html#f37)

Модификаторы `const`

Возвращает `true`, если шрифт поддерживает указанный язык (в виде [кода ISO 639](https://en.wikipedia.org/wiki/ISO_639-1)).

<a id="entry-9a29e0e418fd35"></a>

### `is_script_supported(script: String) → bool`

[font.cpp, строка 569](../source/scene/07f3eb2cdda886.html#f38)

Модификаторы `const`

Возвращает `true`, если шрифт поддерживает указанный шрифт (в виде [кода ISO 15924](https://en.wikipedia.org/wiki/ISO_15924)).

<a id="entry-5802e45ab7f424"></a>

### `set_cache_capacity(single_line: int, multi_line: int) → void`

[font.cpp, строка 314](../source/scene/07f3eb2cdda886.html#f25)

Устанавливает емкость кэша LRU для методов `draw_*`.

## Свойства

<a id="entry-5ae4d512e1e57c"></a>

### `fallbacks`

Тип `Font[]` · Запись `set_fallbacks` · Чтение `get_fallbacks` · По умолчанию `[]`

Массив резервных [Font](type-Font.md) для использования в качестве замены, если глиф не найден в текущем [Font](type-Font.md).
Если этот массив пуст в [FontVariation](type-FontVariation.md), вместо него используются резервные `FontVariation.base_font`.

## Дополнительные методы в дампе Windows

<a id="entry-b8dc4f0d28d44f"></a>

### `set_fallbacks(fallbacks: typedarray::Font) → void`

[font.cpp, строка 183](../source/scene/07f3eb2cdda886.html#f7)

Записывает значение свойства `fallbacks`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c923b0e2b94c73"></a>

### `get_fallbacks() → typedarray::Font`

[font.cpp, строка 204](../source/scene/07f3eb2cdda886.html#f8)

Возвращает значение свойства `fallbacks`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/font.compat.inc](../source/scene/f5fe5f078912fe.html)
- [scene/resources/font.cpp](../source/scene/07f3eb2cdda886.html)
- [scene/resources/font.h](../source/scene/34bd7bdcc664be.html)

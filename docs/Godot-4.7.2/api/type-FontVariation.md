# FontVariation

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Font](type-Font.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FontVariation.xml)

Вариант шрифта с дополнительными настройками.

Предоставляет вариации OpenType, имитацию жирного/наклонного начертания и дополнительные настройки шрифта, такие как функции OpenType и дополнительный интервал.
Чтобы использовать имитацию жирного шрифта:



```gdscript
var fv = FontVariation.new()
fv.base_font = load("res://BarlowCondensed-Regular.ttf")
fv.variation_embolden = 1.2
$Label.add_theme_font_override("font", fv)
$Label.add_theme_font_size_override("font_size", 64)
```




```csharp
var fv = new FontVariation();
fv.SetBaseFont(ResourceLoader.Load<FontFile>("res://BarlowCondensed-Regular.ttf"));
fv.SetVariationEmbolden(1.2);
GetNode("Label").AddThemeFontOverride("font", fv);
GetNode("Label").AddThemeFontSizeOverride("font_size", 64);
```



To set the coordinate of multiple variation axes:


```
var fv = FontVariation.new();
var ts = TextServerManager.get_primary_interface()
fv.base_font = load("res://BarlowCondensed-Regular.ttf")
fv.variation_opentype = { ts.name_to_tag("wght"): 900, ts.name_to_tag("custom_hght"): 900 }
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e2982f3decf2d5"></a>

### `set_spacing(spacing: int, value: int) → void`

[font.cpp, строка 3169](../source/scene/07f3eb2cdda886.html#f186)

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Устанавливает интервал для `spacing` на `value` в пикселях (не относительно размера шрифта).

## Свойства

<a id="entry-3cb31ba2d38d4e"></a>

### `base_font`

Тип `Font` · Запись `set_base_font` · Чтение `get_base_font`

Базовый шрифт, используемый для создания вариации. Если не задано, используется шрифт по умолчанию [Theme](type-Theme.md).

<a id="entry-da27b8f492d116"></a>

### `baseline_offset`

Тип `float` · Запись `set_baseline_offset` · Чтение `get_baseline_offset` · По умолчанию `0.0`

Дополнительное смещение базовой линии (в виде доли высоты шрифта).

<a id="entry-285465aaf73ef7"></a>

### `opentype_features`

Тип `Dictionary` · Запись `set_opentype_features` · Чтение `get_opentype_features` · По умолчанию `{}`

Набор тегов функций OpenType. Дополнительная информация: [Теги функций OpenType](https://docs.microsoft.com/en-us/typography/opentype/spec/featuretags).

<a id="entry-fbde5db6ea06ec"></a>

### `palette_custom_colors`

Тип `PackedColorArray` · Запись `set_palette_custom_colors` · Чтение `get_palette_custom_colors` · По умолчанию `PackedColorArray()`

Массив цветов для переопределения предопределенной палитры. Используйте `Color(0, 0, 0, 0)`, чтобы сохранить цвет предопределенной палитры в определенной позиции.

<a id="entry-e1e25cbae67518"></a>

### `palette_index`

Тип `int` · Запись `set_palette_index` · Чтение `get_palette_index` · По умолчанию `0`

Индекс палитры.

<a id="entry-57411e60b149dd"></a>

### `spacing_bottom`

Тип `int` · Запись `set_spacing` · Чтение `get_spacing` · По умолчанию `0`

Дополнительный интервал внизу строки в пикселях.

<a id="entry-52ee264c20e70d"></a>

### `spacing_glyph`

Тип `int` · Запись `set_spacing` · Чтение `get_spacing` · По умолчанию `0`

Дополнительный интервал между графическими глифами.

<a id="entry-c2d050707718d9"></a>

### `spacing_space`

Тип `int` · Запись `set_spacing` · Чтение `get_spacing` · По умолчанию `0`

Дополнительная ширина пробельных глифов.

<a id="entry-aa839caab9ff59"></a>

### `spacing_top`

Тип `int` · Запись `set_spacing` · Чтение `get_spacing` · По умолчанию `0`

Дополнительный интервал в верхней части строки в пикселях.

<a id="entry-2fa971cad3424c"></a>

### `variation_embolden`

Тип `float` · Запись `set_variation_embolden` · Чтение `get_variation_embolden` · По умолчанию `0.0`

Если не равно нулю, то контуры шрифта становятся жирными. Отрицательные значения уменьшают толщину контура.
**Примечание:** У жирных шрифтов могут быть самопересекающиеся контуры, что помешает корректной работе шрифтов MSDF и [TextMesh](type-TextMesh.md).

<a id="entry-23f084b1125f3d"></a>

### `variation_face_index`

Тип `int` · Запись `set_variation_face_index` · Чтение `get_variation_face_index` · По умолчанию `0`

Активный индекс шрифтов в файле коллекции TrueType/OpenType.

<a id="entry-3da7607bdd39cd"></a>

### `variation_opentype`

Тип `Dictionary` · Запись `set_variation_opentype` · Чтение `get_variation_opentype` · По умолчанию `{}`

Координаты вариаций шрифта OpenType. Дополнительная информация: [Теги вариаций OpenType](https://docs.microsoft.com/en-us/typography/opentype/spec/dvaraxisreg).
**Примечание:** Этот [Dictionary](type-Dictionary.md) использует теги OpenType в качестве ключей. Оси вариаций можно идентифицировать как по тегам ([int](type-int.md), например `0x77678674`), так и по именам ([String](type-String.md), например `wght`). Некоторые оси могут быть доступны по нескольким именам. Например, `wght` относится к той же оси, что и `weight`. Теги, с другой стороны, уникальны. Для преобразования между именами и тегами используйте `TextServer.name_to_tag` и `TextServer.tag_to_name`.
**Примечание:** Чтобы получить доступные оси вариаций шрифта, используйте `Font.get_supported_variation_list`.

<a id="entry-ff061b5f0a8345"></a>

### `variation_transform`

Тип `Transform2D` · Запись `set_variation_transform` · Чтение `get_variation_transform` · По умолчанию `Transform2D(1, 0, 0, 1, 0, 0)`

2D-преобразование, применяемое к контурам шрифта, можно использовать для наклона, переворачивания и поворота глифов.
Например, чтобы имитировать курсивное начертание с помощью наклона, примените следующее преобразование [ `Transform2D(1.0, slant, 0.0, 1.0, 0.0, 0.0)`.

## Дополнительные методы в дампе Windows

<a id="entry-239d00a2c4c111"></a>

### `set_base_font(font: Font) → void`

[font.cpp, строка 3042](../source/scene/07f3eb2cdda886.html#f173)

Записывает значение свойства `base_font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a5eea8fab881ed"></a>

### `get_base_font() → Font`

[font.cpp, строка 3056](../source/scene/07f3eb2cdda886.html#f174)

Возвращает значение свойства `base_font`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-69754ed3e820d2"></a>

### `set_variation_opentype(coords: Dictionary) → void`

[font.cpp, строка 3114](../source/scene/07f3eb2cdda886.html#f176)

Записывает значение свойства `variation_opentype`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2909d65ad22513"></a>

### `get_variation_opentype() → Dictionary`

[font.cpp, строка 3121](../source/scene/07f3eb2cdda886.html#f177)

Возвращает значение свойства `variation_opentype`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce6a277edf6314"></a>

### `set_variation_embolden(strength: float) → void`

[font.cpp, строка 3125](../source/scene/07f3eb2cdda886.html#f178)

Записывает значение свойства `variation_embolden`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6172aecec77e6e"></a>

### `get_variation_embolden() → float`

[font.cpp, строка 3132](../source/scene/07f3eb2cdda886.html#f179)

Возвращает значение свойства `variation_embolden`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4a302deb0c37f7"></a>

### `set_variation_face_index(face_index: int) → void`

[font.cpp, строка 3147](../source/scene/07f3eb2cdda886.html#f182)

Записывает значение свойства `variation_face_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a87e73720d43d6"></a>

### `get_variation_face_index() → int`

[font.cpp, строка 3154](../source/scene/07f3eb2cdda886.html#f183)

Возвращает значение свойства `variation_face_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe0ba6a5929f3f"></a>

### `set_variation_transform(transform: Transform2D) → void`

[font.cpp, строка 3136](../source/scene/07f3eb2cdda886.html#f180)

Записывает значение свойства `variation_transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c09efd32c01d5a"></a>

### `get_variation_transform() → Transform2D`

[font.cpp, строка 3143](../source/scene/07f3eb2cdda886.html#f181)

Возвращает значение свойства `variation_transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da94e05004ab72"></a>

### `set_opentype_features(features: Dictionary) → void`

[font.cpp, строка 3158](../source/scene/07f3eb2cdda886.html#f184)

Записывает значение свойства `opentype_features`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4526f3b8e4a0b"></a>

### `set_baseline_offset(baseline_offset: float) → void`

[font.cpp, строка 3182](../source/scene/07f3eb2cdda886.html#f188)

Записывает значение свойства `baseline_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26e37046dc13da"></a>

### `get_baseline_offset() → float`

[font.cpp, строка 3189](../source/scene/07f3eb2cdda886.html#f189)

Возвращает значение свойства `baseline_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2e1ae69ad336e8"></a>

### `get_palette_index() → int`

[font.cpp, строка 3200](../source/scene/07f3eb2cdda886.html#f191)

Возвращает значение свойства `palette_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-918ed5af40c0d8"></a>

### `set_palette_index(palette_index: int) → void`

[font.cpp, строка 3193](../source/scene/07f3eb2cdda886.html#f190)

Записывает значение свойства `palette_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-10f19603f5a060"></a>

### `get_palette_custom_colors() → PackedColorArray`

[font.cpp, строка 3211](../source/scene/07f3eb2cdda886.html#f193)

Возвращает значение свойства `palette_custom_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a56a1fe6022e0c"></a>

### `set_palette_custom_colors(colors: PackedColorArray) → void`

[font.cpp, строка 3204](../source/scene/07f3eb2cdda886.html#f192)

Записывает значение свойства `palette_custom_colors`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/font.cpp](../source/scene/07f3eb2cdda886.html)

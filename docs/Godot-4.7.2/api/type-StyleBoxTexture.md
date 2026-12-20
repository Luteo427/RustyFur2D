# StyleBoxTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StyleBox](type-StyleBox.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StyleBoxTexture.xml)

Девяти-сторонний текстурный [StyleBox](type-StyleBox.md).

Текстурный девяти-сторонний [StyleBox](type-StyleBox.md), похожий на [NinePatchRect](type-NinePatchRect.md). Этот stylebox выполняет масштабирование текстуры 3×3, где полностью растягивается только центральная ячейка. Это позволяет разрабатывать ограниченные стили независимо от размера stylebox.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-29d37058c4e454"></a>

### `get_expand_margin(margin: int) → float`

[style_box_texture.cpp, строка 103](../source/scene/26879f25f72c9f.html#f10)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает размер поля расширения для указанного `Side`.

<a id="entry-9eeea7aec8d16a"></a>

### `get_texture_margin(margin: int) → float`

[style_box_texture.cpp, строка 76](../source/scene/26879f25f72c9f.html#f6)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает размер поля указанного `Side`.

<a id="entry-0b65a736e9bc00"></a>

### `set_expand_margin(margin: int, size: float) → void`

[style_box_texture.cpp, строка 82](../source/scene/26879f25f72c9f.html#f7)

Аргумент `margin` · Перечисление `Side`

Устанавливает поле расширения на `size` пикселей для указанной `Side`.

<a id="entry-559a24e472f933"></a>

### `set_expand_margin_all(size: float) → void`

[style_box_texture.cpp, строка 88](../source/scene/26879f25f72c9f.html#f8)

Устанавливает поле расширения на `size` пикселей для всех сторон.

<a id="entry-7c3118ef83e87d"></a>

### `set_texture_margin(margin: int, size: float) → void`

[style_box_texture.cpp, строка 54](../source/scene/26879f25f72c9f.html#f3)

Аргумент `margin` · Перечисление `Side`

Устанавливает поле в `size` пикселей для указанной `Side`.

<a id="entry-b41a45247b90b6"></a>

### `set_texture_margin_all(size: float) → void`

[style_box_texture.cpp, строка 61](../source/scene/26879f25f72c9f.html#f4)

Устанавливает поле в `size` пикселей для всех сторон.

## Свойства

<a id="entry-3bd910b7617421"></a>

### `axis_stretch_horizontal`

Тип `int` · Запись `set_h_axis_stretch_mode` · Чтение `get_h_axis_stretch_mode` · Перечисление `StyleBoxTexture.AxisStretchMode` · По умолчанию `0`

Управляет тем, как текстура stylebox будет растягиваться или располагаться по горизонтали.

<a id="entry-4ce5e37d5af61a"></a>

### `axis_stretch_vertical`

Тип `int` · Запись `set_v_axis_stretch_mode` · Чтение `get_v_axis_stretch_mode` · Перечисление `StyleBoxTexture.AxisStretchMode` · По умолчанию `0`

Управляет тем, как текстура stylebox будет растягиваться или располагаться по вертикали.

<a id="entry-3c54cc1de00354"></a>

### `draw_center`

Тип `bool` · Запись `set_draw_center` · Чтение `is_draw_center_enabled` · По умолчанию `true`

Если `true`, будет нарисован центральный элемент текстуры из девяти участков.

<a id="entry-92feeb4bfe094e"></a>

### `expand_margin_bottom`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет нижнее поле этого стиля при рисовании, в результате чего оно отображается больше, чем требуется.

<a id="entry-31ae1b6a2fdb25"></a>

### `expand_margin_left`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет левое поле этого стиля при рисовании, в результате чего оно отображается больше, чем требуется.

<a id="entry-b3f821a280a36b"></a>

### `expand_margin_right`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет правое поле этого стиля при рисовании, в результате чего оно отображается больше, чем требуется.

<a id="entry-6d321ee8da248c"></a>

### `expand_margin_top`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет верхнее поле этого стиля при рисовании, в результате чего оно отображается больше, чем требуется.

<a id="entry-90a37a96a55794"></a>

### `modulate_color`

Тип `Color` · Запись `set_modulate` · Чтение `get_modulate` · По умолчанию `Color(1, 1, 1, 1)`

Изменяет цвет текстуры при рисовании этого stylebox.

<a id="entry-c7a15735fc9e59"></a>

### `region_rect`

Тип `Rect2` · Запись `set_region_rect` · Чтение `get_region_rect` · По умолчанию `Rect2(0, 0, 0, 0)`

Регион для использования из `texture`.
Это эквивалентно первой обертке `texture` в [AtlasTexture](type-AtlasTexture.md) с тем же регионом.
Если пусто (`Rect2(0, 0, 0, 0)`), используется вся текстура `texture`.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Текстура, используемая при рисовании этого stylebox.

<a id="entry-f6aa09b013aa38"></a>

### `texture_margin_bottom`

Тип `float` · Запись `set_texture_margin` · Чтение `get_texture_margin` · По умолчанию `0.0`

Увеличивает нижнее поле поля текстуры 3×3.
Более высокое значение означает, что большая часть исходной текстуры считается частью нижней границы поля 3×3.
Это также значение, используемое в качестве резервного для `StyleBox.content_margin_bottom`, если оно отрицательное.

<a id="entry-9b958a326c4c3f"></a>

### `texture_margin_left`

Тип `float` · Запись `set_texture_margin` · Чтение `get_texture_margin` · По умолчанию `0.0`

Увеличивает левое поле поля текстуры 3×3.
Более высокое значение означает, что большая часть исходной текстуры считается частью левой границы поля 3×3.
Это также значение, используемое в качестве резервного варианта для `StyleBox.content_margin_left`, если оно отрицательное.

<a id="entry-e6fbee36f0674e"></a>

### `texture_margin_right`

Тип `float` · Запись `set_texture_margin` · Чтение `get_texture_margin` · По умолчанию `0.0`

Увеличивает правое поле поля текстуры 3×3.
Более высокое значение означает, что большая часть исходной текстуры считается частью правой границы поля 3×3.
Это также значение, используемое в качестве резервного для `StyleBox.content_margin_right`, если оно отрицательное.

<a id="entry-43e72d4a9cc9a5"></a>

### `texture_margin_top`

Тип `float` · Запись `set_texture_margin` · Чтение `get_texture_margin` · По умолчанию `0.0`

Увеличивает верхнее поле поля текстуры 3×3.
Более высокое значение означает, что большая часть исходной текстуры считается частью верхней границы поля 3×3.
Это также значение, используемое в качестве резервного для `StyleBox.content_margin_top`, если оно отрицательное.

## Константы и перечисления

<a id="entry-16b51f8323a42d"></a>

### `AXIS_STRETCH_MODE_STRETCH`

Значение `0` · Перечисление `AxisStretchMode`

Растянуть текстуру stylebox. Это приведет к видимым искажениям, если только размер текстуры не будет идеально соответствовать размеру stylebox.

<a id="entry-354230a91ea6c0"></a>

### `AXIS_STRETCH_MODE_TILE`

Значение `1` · Перечисление `AxisStretchMode`

Повторяет текстуру stylebox, чтобы она соответствовала размеру stylebox в соответствии с системой девяти частей.

<a id="entry-e6ec9fb1f7c43f"></a>

### `AXIS_STRETCH_MODE_TILE_FIT`

Значение `2` · Перечисление `AxisStretchMode`

Повторяет текстуру stylebox для соответствия размеру stylebox в соответствии с системой из девяти частей. В отличие от `AXIS_STRETCH_MODE_TILE`, текстура может быть слегка растянута, чтобы сделать текстуру из девяти частей бесшовной.

## Дополнительные методы в дампе Windows

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[style_box_texture.cpp, строка 42](../source/scene/26879f25f72c9f.html#f1)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[style_box_texture.cpp, строка 50](../source/scene/26879f25f72c9f.html#f2)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a1bb0bf1ab0d11"></a>

### `set_region_rect(region: Rect2) → void`

[style_box_texture.cpp, строка 108](../source/scene/26879f25f72c9f.html#f11)

Записывает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1e3dcf23f3a95"></a>

### `get_region_rect() → Rect2`

[style_box_texture.cpp, строка 117](../source/scene/26879f25f72c9f.html#f12)

Возвращает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0261b7a3e433d6"></a>

### `set_draw_center(enable: bool) → void`

[style_box_texture.cpp, строка 121](../source/scene/26879f25f72c9f.html#f13)

Записывает значение свойства `draw_center`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-562f4691262c0f"></a>

### `is_draw_center_enabled() → bool`

[style_box_texture.cpp, строка 126](../source/scene/26879f25f72c9f.html#f14)

Возвращает значение свойства `draw_center`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66361d85857c16"></a>

### `set_modulate(color: Color) → void`

[style_box_texture.cpp, строка 150](../source/scene/26879f25f72c9f.html#f19)

Записывает значение свойства `modulate_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdc3011fb29cbd"></a>

### `get_modulate() → Color`

[style_box_texture.cpp, строка 158](../source/scene/26879f25f72c9f.html#f20)

Возвращает значение свойства `modulate_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-340ee7f29fc939"></a>

### `set_h_axis_stretch_mode(mode: enum::StyleBoxTexture.AxisStretchMode) → void`

[style_box_texture.cpp, строка 130](../source/scene/26879f25f72c9f.html#f15)

Записывает значение свойства `axis_stretch_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bb2472619e56e"></a>

### `get_h_axis_stretch_mode() → enum::StyleBoxTexture.AxisStretchMode`

[style_box_texture.cpp, строка 136](../source/scene/26879f25f72c9f.html#f16)

Возвращает значение свойства `axis_stretch_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d1158b116aae6a"></a>

### `set_v_axis_stretch_mode(mode: enum::StyleBoxTexture.AxisStretchMode) → void`

[style_box_texture.cpp, строка 140](../source/scene/26879f25f72c9f.html#f17)

Записывает значение свойства `axis_stretch_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a26c63b13b7d5a"></a>

### `get_v_axis_stretch_mode() → enum::StyleBoxTexture.AxisStretchMode`

[style_box_texture.cpp, строка 146](../source/scene/26879f25f72c9f.html#f18)

Возвращает значение свойства `axis_stretch_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/style_box_texture.cpp](../source/scene/26879f25f72c9f.html)

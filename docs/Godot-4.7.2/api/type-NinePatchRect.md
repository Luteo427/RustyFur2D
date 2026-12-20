# NinePatchRect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NinePatchRect.xml)

Элемент управления, который отображает текстуру, сохраняя ее углы нетронутыми, но размещая ее края и центр.

Также известный как 9-секционные панели, [NinePatchRect](type-NinePatchRect.md) создает чистые панели любого размера на основе небольшой текстуры. Для этого он разбивает текстуру на сетку 3×3. Когда вы масштабируете узел, он размещает края текстуры по горизонтали или вертикали, размещает центр по обеим осям и оставляет углы неизменными.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-79a74599b52a7f"></a>

### `get_patch_margin(margin: int) → int`

[nine_patch_rect.cpp, строка 134](../source/scene/817fe319ae398c.html#f7)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает размер поля на указанной `Side`.

<a id="entry-64ad9fcd2bba7d"></a>

### `set_patch_margin(margin: int, value: int) → void`

[nine_patch_rect.cpp, строка 122](../source/scene/817fe319ae398c.html#f6)

Аргумент `margin` · Перечисление `Side`

Устанавливает размер поля на указанной стороне `Side` равным `value` пикселей.

## Свойства

<a id="entry-3bd910b7617421"></a>

### `axis_stretch_horizontal`

Тип `int` · Запись `set_h_axis_stretch_mode` · Чтение `get_h_axis_stretch_mode` · Перечисление `NinePatchRect.AxisStretchMode` · По умолчанию `0`

Режим растяжения, используемый для горизонтального растяжения/тайлинга.

<a id="entry-4ce5e37d5af61a"></a>

### `axis_stretch_vertical`

Тип `int` · Запись `set_v_axis_stretch_mode` · Чтение `get_v_axis_stretch_mode` · Перечисление `NinePatchRect.AxisStretchMode` · По умолчанию `0`

Режим растяжения, используемый для вертикального растяжения/тайлинга.

<a id="entry-3c54cc1de00354"></a>

### `draw_center`

Тип `bool` · Запись `set_draw_center` · Чтение `is_draw_center_enabled` · По умолчанию `true`

Если `true`, рисуем центр панели. В противном случае рисуем только границы 9-слоя.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для NinePatchRect.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-0b7fe7f7812c39"></a>

### `patch_margin_bottom`

Тип `int` · Запись `set_patch_margin` · Чтение `get_patch_margin` · По умолчанию `0`

Высота нижнего ряда 9-слоя. Поле 16 означает, что нижние углы и сторона 9-слоя будут иметь высоту 16 пикселей. Вы можете задать все 4 значения полей по отдельности, чтобы создавать панели с неравномерными границами.

<a id="entry-f0b96f2dedc674"></a>

### `patch_margin_left`

Тип `int` · Запись `set_patch_margin` · Чтение `get_patch_margin` · По умолчанию `0`

Ширина левого столбца 9-слоя. Поле 16 означает, что левые углы и сторона 9-слоя будут иметь ширину 16 пикселей. Вы можете задать все 4 значения полей по отдельности, чтобы создавать панели с неравномерными границами.

<a id="entry-3fb31e1dfce9cc"></a>

### `patch_margin_right`

Тип `int` · Запись `set_patch_margin` · Чтение `get_patch_margin` · По умолчанию `0`

Ширина правого столбца 9-слоя. Поле 16 означает, что правые углы и сторона 9-слоя будут иметь ширину 16 пикселей. Вы можете задать все 4 значения полей по отдельности, чтобы создавать панели с неравномерными границами.

<a id="entry-6ad7b4a1fdd584"></a>

### `patch_margin_top`

Тип `int` · Запись `set_patch_margin` · Чтение `get_patch_margin` · По умолчанию `0`

Высота верхней строки 9-слоя. Поле 16 означает, что верхние углы и сторона 9-слоя будут иметь высоту 16 пикселей. Вы можете задать все 4 значения полей по отдельности, чтобы создавать панели с неравномерными границами.

<a id="entry-c7a15735fc9e59"></a>

### `region_rect`

Тип `Rect2` · Запись `set_region_rect` · Чтение `get_region_rect` · По умолчанию `Rect2(0, 0, 0, 0)`

Прямоугольная область текстуры для выборки. Если вы работаете с атласом, используйте это свойство для определения области, которую должен использовать 9-срез. Все остальные свойства относятся к этому. Если прямоугольник пуст, NinePatchRect будет использовать всю текстуру.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Ресурс текстуры узла.

## Сигналы

<a id="entry-1e009872b4e90d"></a>

### `texture_changed()`

Вызывается при изменении текстуры узла.

## Константы и перечисления

<a id="entry-16b51f8323a42d"></a>

### `AXIS_STRETCH_MODE_STRETCH`

Значение `0` · Перечисление `AxisStretchMode`

Растягивает центральную текстуру по NinePatchRect. Это может привести к искажению текстуры.

<a id="entry-354230a91ea6c0"></a>

### `AXIS_STRETCH_MODE_TILE`

Значение `1` · Перечисление `AxisStretchMode`

Повторяет центральную текстуру по NinePatchRect. Это не вызовет видимых искажений. Текстура должна быть бесшовной, чтобы это работало без отображения артефактов между краями.

<a id="entry-e6ec9fb1f7c43f"></a>

### `AXIS_STRETCH_MODE_TILE_FIT`

Значение `2` · Перечисление `AxisStretchMode`

Повторяет центральную текстуру по NinePatchRect, но также растягивает текстуру, чтобы убедиться, что каждый тайл виден полностью. Это может привести к искажению текстуры, но меньше, чем `AXIS_STRETCH_MODE_STRETCH`. Текстура должна быть бесшовной, чтобы это работало без отображения артефактов между краями.

## Дополнительные методы в дампе Windows

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[nine_patch_rect.cpp, строка 98](../source/scene/817fe319ae398c.html#f4)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[nine_patch_rect.cpp, строка 118](../source/scene/817fe319ae398c.html#f5)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5fc9d36fa10c42"></a>

### `set_region_rect(rect: Rect2) → void`

[nine_patch_rect.cpp, строка 139](../source/scene/817fe319ae398c.html#f8)

Записывает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1e3dcf23f3a95"></a>

### `get_region_rect() → Rect2`

[nine_patch_rect.cpp, строка 149](../source/scene/817fe319ae398c.html#f9)

Возвращает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2cc730a97fc55e"></a>

### `set_draw_center(draw_center: bool) → void`

[nine_patch_rect.cpp, строка 153](../source/scene/817fe319ae398c.html#f10)

Записывает значение свойства `draw_center`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-562f4691262c0f"></a>

### `is_draw_center_enabled() → bool`

[nine_patch_rect.cpp, строка 162](../source/scene/817fe319ae398c.html#f11)

Возвращает значение свойства `draw_center`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-01bb702d51fb58"></a>

### `set_h_axis_stretch_mode(mode: enum::NinePatchRect.AxisStretchMode) → void`

[nine_patch_rect.cpp, строка 166](../source/scene/817fe319ae398c.html#f12)

Записывает значение свойства `axis_stretch_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-01723f4dc76812"></a>

### `get_h_axis_stretch_mode() → enum::NinePatchRect.AxisStretchMode`

[nine_patch_rect.cpp, строка 175](../source/scene/817fe319ae398c.html#f13)

Возвращает значение свойства `axis_stretch_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e6edd6c8ac2595"></a>

### `set_v_axis_stretch_mode(mode: enum::NinePatchRect.AxisStretchMode) → void`

[nine_patch_rect.cpp, строка 179](../source/scene/817fe319ae398c.html#f14)

Записывает значение свойства `axis_stretch_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59eb2d28becee0"></a>

### `get_v_axis_stretch_mode() → enum::NinePatchRect.AxisStretchMode`

[nine_patch_rect.cpp, строка 188](../source/scene/817fe319ae398c.html#f15)

Возвращает значение свойства `axis_stretch_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/nine_patch_rect.cpp](../source/scene/817fe319ae398c.html)

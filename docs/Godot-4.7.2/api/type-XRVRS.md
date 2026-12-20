# XRVRS

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRVRS.xml)

Вспомогательный класс для XR-интерфейсов, который генерирует изображения VRS.

Этот класс используется различными XR-интерфейсами для создания текстур VRS, которые могут быть использованы для ускорения рендеринга.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-758d5e01fc9b9d"></a>

### `make_vrs_texture(target_size: Vector2, eye_foci: PackedVector2Array) → RID`

[xr_vrs.cpp, строка 106](../source/servers/8e45f66bba4fda.html#f8)

Генерирует VRS текстуру, основанную на рендере `target_size` скорректированного по размеру VRS тайла. Для каждой точки фокусировки глаза, переданной в параметре `eye_foci`, создается слой. Фокусная точна должна находиться в NDC.
Результат будет кэширован, при запросе текстуры VRS с неизмененными параметрами и настройками будет возвращен кэшированный RID.

## Свойства

<a id="entry-ef9a90ba88e8c2"></a>

### `vrs_min_radius`

Тип `float` · Запись `set_vrs_min_radius` · Чтение `get_vrs_min_radius` · По умолчанию `20.0`

Минимальный радиус вокруг фокусной точки, при котором гарантируется полное качество изображения, если использовать VRS в процентах от размера экрана.

<a id="entry-b1e4db9f675c18"></a>

### `vrs_render_region`

Тип `Rect2i` · Запись `set_vrs_render_region` · Чтение `get_vrs_render_region` · По умолчанию `Rect2i(0, 0, 0, 0)`

Область рендеринга, к которой будет масштабирована текстура VRS при генерации.

<a id="entry-dd1e791f855697"></a>

### `vrs_strength`

Тип `float` · Запись `set_vrs_strength` · Чтение `get_vrs_strength` · По умолчанию `1.0`

Сила, используемая для расчета карты плотности VRS. Чем больше это значение, тем заметнее VRS.

## Дополнительные методы в дампе Windows

<a id="entry-66275f5e8e2af4"></a>

### `get_vrs_min_radius() → float`

[xr_vrs.cpp, строка 63](../source/servers/8e45f66bba4fda.html#f2)

Возвращает значение свойства `vrs_min_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1648288a9791ea"></a>

### `set_vrs_min_radius(radius: float) → void`

[xr_vrs.cpp, строка 67](../source/servers/8e45f66bba4fda.html#f3)

Записывает значение свойства `vrs_min_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f32f4a70714844"></a>

### `get_vrs_strength() → float`

[xr_vrs.cpp, строка 80](../source/servers/8e45f66bba4fda.html#f4)

Возвращает значение свойства `vrs_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ac880d94e886d"></a>

### `set_vrs_strength(strength: float) → void`

[xr_vrs.cpp, строка 84](../source/servers/8e45f66bba4fda.html#f5)

Записывает значение свойства `vrs_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-81640e8345e508"></a>

### `get_vrs_render_region() → Rect2i`

[xr_vrs.cpp, строка 97](../source/servers/8e45f66bba4fda.html#f6)

Возвращает значение свойства `vrs_render_region`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-288d33893beb50"></a>

### `set_vrs_render_region(render_region: Rect2i) → void`

[xr_vrs.cpp, строка 101](../source/servers/8e45f66bba4fda.html#f7)

Записывает значение свойства `vrs_render_region`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/xr/xr_vrs.cpp](../source/servers/8e45f66bba4fda.html)

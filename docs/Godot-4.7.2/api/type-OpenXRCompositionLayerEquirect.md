# OpenXRCompositionLayerEquirect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRCompositionLayer](type-OpenXRCompositionLayer.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRCompositionLayerEquirect.xml)

Слой композиции OpenXR, который визуализируется как внутренний срез сферы.

Слой композиции OpenXR, позволяющий визуализировать [SubViewport](type-SubViewport.md) на внутреннем срезе сферы.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-ba6dcc6d87b32c"></a>

### `central_horizontal_angle`

Тип `float` · Запись `set_central_horizontal_angle` · Чтение `get_central_horizontal_angle` · По умолчанию `1.5707964`

Центральный горизонтальный угол сферы. Используется для установки ширины.

<a id="entry-477605015b2066"></a>

### `fallback_segments`

Тип `int` · Запись `set_fallback_segments` · Чтение `get_fallback_segments` · По умолчанию `10`

Количество сегментов, используемых в резервной сетке.

<a id="entry-2d767b1620cd6a"></a>

### `lower_vertical_angle`

Тип `float` · Запись `set_lower_vertical_angle` · Чтение `get_lower_vertical_angle` · По умолчанию `0.7853982`

Нижний вертикальный угол сферы. Используется (вместе с `upper_vertical_angle`) для установки высоты.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `1.0`

Радиус сферы.

<a id="entry-ad95e5d9c6d23f"></a>

### `upper_vertical_angle`

Тип `float` · Запись `set_upper_vertical_angle` · Чтение `get_upper_vertical_angle` · По умолчанию `0.7853982`

Верхний вертикальный угол сферы. Используется (вместе с `lower_vertical_angle`) для установки высоты.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[openxr_composition_layer_equirect.cpp, строка 138](../source/modules/e1344d950400f9.html#f4)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[openxr_composition_layer_equirect.cpp, строка 147](../source/modules/e1344d950400f9.html#f5)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5ab017776c912f"></a>

### `set_central_horizontal_angle(angle: float) → void`

[openxr_composition_layer_equirect.cpp, строка 151](../source/modules/e1344d950400f9.html#f6)

Записывает значение свойства `central_horizontal_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-680a2c794bcd45"></a>

### `get_central_horizontal_angle() → float`

[openxr_composition_layer_equirect.cpp, строка 160](../source/modules/e1344d950400f9.html#f7)

Возвращает значение свойства `central_horizontal_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-28a01d646c4a94"></a>

### `set_upper_vertical_angle(angle: float) → void`

[openxr_composition_layer_equirect.cpp, строка 164](../source/modules/e1344d950400f9.html#f8)

Записывает значение свойства `upper_vertical_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-53af6241537611"></a>

### `get_upper_vertical_angle() → float`

[openxr_composition_layer_equirect.cpp, строка 173](../source/modules/e1344d950400f9.html#f9)

Возвращает значение свойства `upper_vertical_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11724b84287949"></a>

### `set_lower_vertical_angle(angle: float) → void`

[openxr_composition_layer_equirect.cpp, строка 177](../source/modules/e1344d950400f9.html#f10)

Записывает значение свойства `lower_vertical_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e64bbeb8a258c9"></a>

### `get_lower_vertical_angle() → float`

[openxr_composition_layer_equirect.cpp, строка 186](../source/modules/e1344d950400f9.html#f11)

Возвращает значение свойства `lower_vertical_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f916ee2a802eb8"></a>

### `set_fallback_segments(segments: int) → void`

[openxr_composition_layer_equirect.cpp, строка 190](../source/modules/e1344d950400f9.html#f12)

Записывает значение свойства `fallback_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0845e641c4fc9"></a>

### `get_fallback_segments() → int`

[openxr_composition_layer_equirect.cpp, строка 196](../source/modules/e1344d950400f9.html#f13)

Возвращает значение свойства `fallback_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/scene/openxr_composition_layer_equirect.cpp](../source/modules/e1344d950400f9.html)
- [modules/openxr/scene/openxr_composition_layer_equirect.h](../source/modules/2ac84f0170b830.html)

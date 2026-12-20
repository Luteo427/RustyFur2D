# OpenXRCompositionLayerCylinder

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRCompositionLayer](type-OpenXRCompositionLayer.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRCompositionLayerCylinder.xml)

Слой композиции OpenXR, который визуализируется как внутренний срез цилиндра.

Слой композиции OpenXR, позволяющий визуализировать [SubViewport](type-SubViewport.md) на внутреннем срезе цилиндра.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-90d78f2144823f"></a>

### `aspect_ratio`

Тип `float` · Запись `set_aspect_ratio` · Чтение `get_aspect_ratio` · По умолчанию `1.0`

Соотношение сторон среза. Используется для установки высоты относительно ширины.

<a id="entry-978aafd29e9b22"></a>

### `central_angle`

Тип `float` · Запись `set_central_angle` · Чтение `get_central_angle` · По умолчанию `1.5707964`

Центральный угол цилиндра. Используется для установки ширины.

<a id="entry-477605015b2066"></a>

### `fallback_segments`

Тип `int` · Запись `set_fallback_segments` · Чтение `get_fallback_segments` · По умолчанию `10`

Количество сегментов, используемых в резервной сетке.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `1.0`

Радиус цилиндра.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[openxr_composition_layer_cylinder.cpp, строка 130](../source/modules/8dd039a68dd0f6.html#f4)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[openxr_composition_layer_cylinder.cpp, строка 139](../source/modules/8dd039a68dd0f6.html#f5)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7120661a65ad12"></a>

### `set_aspect_ratio(aspect_ratio: float) → void`

[openxr_composition_layer_cylinder.cpp, строка 143](../source/modules/8dd039a68dd0f6.html#f6)

Записывает значение свойства `aspect_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-08397695cea8da"></a>

### `get_aspect_ratio() → float`

[openxr_composition_layer_cylinder.cpp, строка 152](../source/modules/8dd039a68dd0f6.html#f7)

Возвращает значение свойства `aspect_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45d7012c62ba3b"></a>

### `set_central_angle(angle: float) → void`

[openxr_composition_layer_cylinder.cpp, строка 156](../source/modules/8dd039a68dd0f6.html#f8)

Записывает значение свойства `central_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-41df5fea4203d1"></a>

### `get_central_angle() → float`

[openxr_composition_layer_cylinder.cpp, строка 165](../source/modules/8dd039a68dd0f6.html#f9)

Возвращает значение свойства `central_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f916ee2a802eb8"></a>

### `set_fallback_segments(segments: int) → void`

[openxr_composition_layer_cylinder.cpp, строка 169](../source/modules/8dd039a68dd0f6.html#f10)

Записывает значение свойства `fallback_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0845e641c4fc9"></a>

### `get_fallback_segments() → int`

[openxr_composition_layer_cylinder.cpp, строка 175](../source/modules/8dd039a68dd0f6.html#f11)

Возвращает значение свойства `fallback_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/scene/openxr_composition_layer_cylinder.cpp](../source/modules/8dd039a68dd0f6.html)
- [modules/openxr/scene/openxr_composition_layer_cylinder.h](../source/modules/2e6c1a08b9e609.html)

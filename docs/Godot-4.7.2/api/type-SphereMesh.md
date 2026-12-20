# SphereMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SphereMesh.xml)

Класс, представляющий собой сферическую [PrimitiveMesh](type-PrimitiveMesh.md).

Класс, представляющий собой сферическую [PrimitiveMesh](type-PrimitiveMesh.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `1.0`

Полная высота сферы.

<a id="entry-383fda11389a50"></a>

### `is_hemisphere`

Тип `bool` · Запись `set_is_hemisphere` · Чтение `get_is_hemisphere` · По умолчанию `false`

Если `true`, создается полушарие вместо полной сферы.
**Примечание:** Чтобы получить обычное полушарие, высота и радиус сферы должны быть равны.

<a id="entry-cefad8b95f0524"></a>

### `radial_segments`

Тип `int` · Запись `set_radial_segments` · Чтение `get_radial_segments` · По умолчанию `64`

Количество радиальных сегментов на сфере.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус сферы.

<a id="entry-c6025701d2067c"></a>

### `rings`

Тип `int` · Запись `set_rings` · Чтение `get_rings` · По умолчанию `32`

Количество сегментов вдоль высоты сферы.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[primitive_meshes.cpp, строка 2116](../source/scene/aec27ee2e9fa85.html#f110)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[primitive_meshes.cpp, строка 2125](../source/scene/aec27ee2e9fa85.html#f111)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[primitive_meshes.cpp, строка 2129](../source/scene/aec27ee2e9fa85.html#f112)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[primitive_meshes.cpp, строка 2138](../source/scene/aec27ee2e9fa85.html#f113)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a089968b09a64b"></a>

### `set_radial_segments(radial_segments: int) → void`

[primitive_meshes.cpp, строка 2142](../source/scene/aec27ee2e9fa85.html#f114)

Записывает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb33abcb8e8312"></a>

### `get_radial_segments() → int`

[primitive_meshes.cpp, строка 2150](../source/scene/aec27ee2e9fa85.html#f115)

Возвращает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3742be3565859"></a>

### `set_rings(rings: int) → void`

[primitive_meshes.cpp, строка 2154](../source/scene/aec27ee2e9fa85.html#f116)

Записывает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1c6885a560eeb"></a>

### `get_rings() → int`

[primitive_meshes.cpp, строка 2163](../source/scene/aec27ee2e9fa85.html#f117)

Возвращает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9f60b07c44d47b"></a>

### `set_is_hemisphere(is_hemisphere: bool) → void`

[primitive_meshes.cpp, строка 2167](../source/scene/aec27ee2e9fa85.html#f118)

Записывает значение свойства `is_hemisphere`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-05c37b6fdfd3b7"></a>

### `get_is_hemisphere() → bool`

[primitive_meshes.cpp, строка 2176](../source/scene/aec27ee2e9fa85.html#f119)

Возвращает значение свойства `is_hemisphere`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)

# CapsuleMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CapsuleMesh.xml)

Класс, представляющий собой капсулообразную [PrimitiveMesh](type-PrimitiveMesh.md).

Класс, представляющий собой капсулообразную [PrimitiveMesh](type-PrimitiveMesh.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `2.0`

Общая высота сетки капсулы (включая полусферические концы).
**Примечание:** `height` капсулы должна быть как минимум вдвое больше `radius`. В противном случае капсула становится круглой. Если `height` меньше удвоенного `radius`, свойства корректируются до допустимого значения.

<a id="entry-cefad8b95f0524"></a>

### `radial_segments`

Тип `int` · Запись `set_radial_segments` · Чтение `get_radial_segments` · По умолчанию `64`

Число радиальных сегментов на сетке капсулы.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус сетки капсулы.
**Примечание:** `radius` капсулы не может быть больше половины её `height`. В противном случае капсула становится кругом. Если `radius` больше половины `height`, свойства корректируются до допустимого значения.

<a id="entry-c6025701d2067c"></a>

### `rings`

Тип `int` · Запись `set_rings` · Чтение `get_rings` · По умолчанию `8`

Количество колец по высоте капсулы.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[primitive_meshes.cpp, строка 637](../source/scene/aec27ee2e9fa85.html#f37)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[primitive_meshes.cpp, строка 650](../source/scene/aec27ee2e9fa85.html#f38)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[primitive_meshes.cpp, строка 654](../source/scene/aec27ee2e9fa85.html#f39)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[primitive_meshes.cpp, строка 667](../source/scene/aec27ee2e9fa85.html#f40)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-134c690b8f1161"></a>

### `set_radial_segments(segments: int) → void`

[primitive_meshes.cpp, строка 671](../source/scene/aec27ee2e9fa85.html#f41)

Записывает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb33abcb8e8312"></a>

### `get_radial_segments() → int`

[primitive_meshes.cpp, строка 680](../source/scene/aec27ee2e9fa85.html#f42)

Возвращает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3742be3565859"></a>

### `set_rings(rings: int) → void`

[primitive_meshes.cpp, строка 684](../source/scene/aec27ee2e9fa85.html#f43)

Записывает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1c6885a560eeb"></a>

### `get_rings() → int`

[primitive_meshes.cpp, строка 694](../source/scene/aec27ee2e9fa85.html#f44)

Возвращает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)

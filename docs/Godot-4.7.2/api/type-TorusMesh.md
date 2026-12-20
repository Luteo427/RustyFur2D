# TorusMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TorusMesh.xml)

Класс, представляющий тор [PrimitiveMesh](type-PrimitiveMesh.md).

Класс, представляющий тор [PrimitiveMesh](type-PrimitiveMesh.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-36caba17495ab2"></a>

### `inner_radius`

Тип `float` · Запись `set_inner_radius` · Чтение `get_inner_radius` · По умолчанию `0.5`

Внутренний радиус торуса.

<a id="entry-828b538f5dee5b"></a>

### `outer_radius`

Тип `float` · Запись `set_outer_radius` · Чтение `get_outer_radius` · По умолчанию `1.0`

Внешний радиус торуса.

<a id="entry-3c0d368ff17b79"></a>

### `ring_segments`

Тип `int` · Запись `set_ring_segments` · Чтение `get_ring_segments` · По умолчанию `32`

Число ребер, из которых построено каждое кольцо торуса.

<a id="entry-c6025701d2067c"></a>

### `rings`

Тип `int` · Запись `set_rings` · Чтение `get_rings` · По умолчанию `64`

Количество срезов, из которых построен торус.

## Дополнительные методы в дампе Windows

<a id="entry-0e9fe6c989271a"></a>

### `set_inner_radius(radius: float) → void`

[primitive_meshes.cpp, строка 2325](../source/scene/aec27ee2e9fa85.html#f124)

Записывает значение свойства `inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b5a7341817ba4"></a>

### `get_inner_radius() → float`

[primitive_meshes.cpp, строка 2333](../source/scene/aec27ee2e9fa85.html#f125)

Возвращает значение свойства `inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7aafa3e42d1bf8"></a>

### `set_outer_radius(radius: float) → void`

[primitive_meshes.cpp, строка 2337](../source/scene/aec27ee2e9fa85.html#f126)

Записывает значение свойства `outer_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-507402604246c7"></a>

### `get_outer_radius() → float`

[primitive_meshes.cpp, строка 2345](../source/scene/aec27ee2e9fa85.html#f127)

Возвращает значение свойства `outer_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3742be3565859"></a>

### `set_rings(rings: int) → void`

[primitive_meshes.cpp, строка 2349](../source/scene/aec27ee2e9fa85.html#f128)

Записывает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1c6885a560eeb"></a>

### `get_rings() → int`

[primitive_meshes.cpp, строка 2358](../source/scene/aec27ee2e9fa85.html#f129)

Возвращает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a1f18f08a82767"></a>

### `set_ring_segments(rings: int) → void`

[primitive_meshes.cpp, строка 2362](../source/scene/aec27ee2e9fa85.html#f130)

Записывает значение свойства `ring_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b0ed6205fff1f"></a>

### `get_ring_segments() → int`

[primitive_meshes.cpp, строка 2371](../source/scene/aec27ee2e9fa85.html#f131)

Возвращает значение свойства `ring_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)

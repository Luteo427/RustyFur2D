# CSGTorus3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGPrimitive3D](type-CSGPrimitive3D.md) → [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGTorus3D.xml)

Форма тора CSG.

Этот узел позволяет вам создать тор для использования с системой CSG.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG имеет значительные затраты ЦП по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG в другой узел CSG также имеет значительные затраты ЦП, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Свойства

<a id="entry-36caba17495ab2"></a>

### `inner_radius`

Тип `float` · Запись `set_inner_radius` · Чтение `get_inner_radius` · По умолчанию `0.5`

Внутренний радиус торуса.

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

Материал, используемый для визуализации торуса.

<a id="entry-828b538f5dee5b"></a>

### `outer_radius`

Тип `float` · Запись `set_outer_radius` · Чтение `get_outer_radius` · По умолчанию `1.0`

Внешний радиус торуса.

<a id="entry-269237a3e17248"></a>

### `ring_sides`

Тип `int` · Запись `set_ring_sides` · Чтение `get_ring_sides` · По умолчанию `6`

Число ребер, из которых построено каждое кольцо торуса.

<a id="entry-24ae1a2c0d0e16"></a>

### `sides`

Тип `int` · Запись `set_sides` · Чтение `get_sides` · По умолчанию `8`

Количество срезов, из которых построен торус.

<a id="entry-00d9ebf9230e24"></a>

### `smooth_faces`

Тип `bool` · Запись `set_smooth_faces` · Чтение `get_smooth_faces` · По умолчанию `true`

Если `true`, то нормали тора устанавливаются так, чтобы придать гладкий эффект, делая тор скругленным. Если `false`, то тор будет иметь плоский затененный вид.

## Дополнительные методы в дампе Windows

<a id="entry-0e9fe6c989271a"></a>

### `set_inner_radius(radius: float) → void`

[csg_shape.cpp, строка 2264](../source/modules/a81f2e3a53dfac.html#f112)

Записывает значение свойства `inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b5a7341817ba4"></a>

### `get_inner_radius() → float`

[csg_shape.cpp, строка 2270](../source/modules/a81f2e3a53dfac.html#f113)

Возвращает значение свойства `inner_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7aafa3e42d1bf8"></a>

### `set_outer_radius(radius: float) → void`

[csg_shape.cpp, строка 2274](../source/modules/a81f2e3a53dfac.html#f114)

Записывает значение свойства `outer_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-507402604246c7"></a>

### `get_outer_radius() → float`

[csg_shape.cpp, строка 2280](../source/modules/a81f2e3a53dfac.html#f115)

Возвращает значение свойства `outer_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5480e14f051d26"></a>

### `set_sides(sides: int) → void`

[csg_shape.cpp, строка 2284](../source/modules/a81f2e3a53dfac.html#f116)

Записывает значение свойства `sides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49f822bb2035d9"></a>

### `get_sides() → int`

[csg_shape.cpp, строка 2291](../source/modules/a81f2e3a53dfac.html#f117)

Возвращает значение свойства `sides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cae05980195663"></a>

### `set_ring_sides(sides: int) → void`

[csg_shape.cpp, строка 2295](../source/modules/a81f2e3a53dfac.html#f118)

Записывает значение свойства `ring_sides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-447dfedffc05d3"></a>

### `get_ring_sides() → int`

[csg_shape.cpp, строка 2302](../source/modules/a81f2e3a53dfac.html#f119)

Возвращает значение свойства `ring_sides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[csg_shape.cpp, строка 2315](../source/modules/a81f2e3a53dfac.html#f122)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[csg_shape.cpp, строка 2320](../source/modules/a81f2e3a53dfac.html#f123)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-414c3f7534fce0"></a>

### `set_smooth_faces(smooth_faces: bool) → void`

[csg_shape.cpp, строка 2306](../source/modules/a81f2e3a53dfac.html#f120)

Записывает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-276906db353fc7"></a>

### `get_smooth_faces() → bool`

[csg_shape.cpp, строка 2311](../source/modules/a81f2e3a53dfac.html#f121)

Возвращает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)

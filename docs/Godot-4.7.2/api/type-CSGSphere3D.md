# CSGSphere3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGPrimitive3D](type-CSGPrimitive3D.md) → [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGSphere3D.xml)

Форма сферы CSG.

Этот узел позволяет вам создать сферу для использования с системой CSG.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG имеет значительные затраты ЦП по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG в другой узел CSG также имеет значительные затраты ЦП, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Свойства

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

Материал, используемый для визуализации сферы.

<a id="entry-cefad8b95f0524"></a>

### `radial_segments`

Тип `int` · Запись `set_radial_segments` · Чтение `get_radial_segments` · По умолчанию `12`

Количество вертикальных срезов сферы.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус сферы.

<a id="entry-c6025701d2067c"></a>

### `rings`

Тип `int` · Запись `set_rings` · Чтение `get_rings` · По умолчанию `6`

Количество горизонтальных срезов сферы.

<a id="entry-00d9ebf9230e24"></a>

### `smooth_faces`

Тип `bool` · Запись `set_smooth_faces` · Чтение `get_smooth_faces` · По умолчанию `true`

Если `true`, нормали сферы устанавливаются так, чтобы придать плавный эффект, делая сферу кажущейся округлой. Если `false`, сфера будет иметь плоский затененный вид.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[csg_shape.cpp, строка 1661](../source/modules/a81f2e3a53dfac.html#f77)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[csg_shape.cpp, строка 1668](../source/modules/a81f2e3a53dfac.html#f78)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a089968b09a64b"></a>

### `set_radial_segments(radial_segments: int) → void`

[csg_shape.cpp, строка 1672](../source/modules/a81f2e3a53dfac.html#f79)

Записывает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb33abcb8e8312"></a>

### `get_radial_segments() → int`

[csg_shape.cpp, строка 1678](../source/modules/a81f2e3a53dfac.html#f80)

Возвращает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3742be3565859"></a>

### `set_rings(rings: int) → void`

[csg_shape.cpp, строка 1682](../source/modules/a81f2e3a53dfac.html#f81)

Записывает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1c6885a560eeb"></a>

### `get_rings() → int`

[csg_shape.cpp, строка 1688](../source/modules/a81f2e3a53dfac.html#f82)

Возвращает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-414c3f7534fce0"></a>

### `set_smooth_faces(smooth_faces: bool) → void`

[csg_shape.cpp, строка 1692](../source/modules/a81f2e3a53dfac.html#f83)

Записывает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-276906db353fc7"></a>

### `get_smooth_faces() → bool`

[csg_shape.cpp, строка 1697](../source/modules/a81f2e3a53dfac.html#f84)

Возвращает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[csg_shape.cpp, строка 1701](../source/modules/a81f2e3a53dfac.html#f85)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[csg_shape.cpp, строка 1706](../source/modules/a81f2e3a53dfac.html#f86)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)

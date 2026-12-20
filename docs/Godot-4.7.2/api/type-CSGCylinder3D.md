# CSGCylinder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGPrimitive3D](type-CSGPrimitive3D.md) → [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGCylinder3D.xml)

Форма цилиндра CSG.

Этот узел позволяет создать цилиндр (или конус) для использования с системой CSG.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG требует значительных затрат ресурсов ЦП по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG в пределах другого узла CSG также требует значительных затрат ресурсов ЦП, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Свойства

<a id="entry-25b5325e1e9d25"></a>

### `cone`

Тип `bool` · Запись `set_cone` · Чтение `is_cone` · По умолчанию `false`

Если `true` создается конус, `radius` будет применяться только к одной стороне.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `2.0`

Высота цилиндра.

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

Материал, используемый для изготовления цилиндра.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус цилиндра.

<a id="entry-24ae1a2c0d0e16"></a>

### `sides`

Тип `int` · Запись `set_sides` · Чтение `get_sides` · По умолчанию `8`

Число сторон цилиндра. Чем больше это число, тем больше деталей будет в цилиндре.

<a id="entry-00d9ebf9230e24"></a>

### `smooth_faces`

Тип `bool` · Запись `set_smooth_faces` · Чтение `get_smooth_faces` · По умолчанию `true`

Если `true`, нормали цилиндра устанавливаются так, чтобы придать сглаженный эффект, делая цилиндр округлым. Если `false`, цилиндр будет иметь плоский затененный вид.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[csg_shape.cpp, строка 2039](../source/modules/a81f2e3a53dfac.html#f97)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[csg_shape.cpp, строка 2045](../source/modules/a81f2e3a53dfac.html#f98)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[csg_shape.cpp, строка 2049](../source/modules/a81f2e3a53dfac.html#f99)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[csg_shape.cpp, строка 2055](../source/modules/a81f2e3a53dfac.html#f100)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5480e14f051d26"></a>

### `set_sides(sides: int) → void`

[csg_shape.cpp, строка 2059](../source/modules/a81f2e3a53dfac.html#f101)

Записывает значение свойства `sides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49f822bb2035d9"></a>

### `get_sides() → int`

[csg_shape.cpp, строка 2066](../source/modules/a81f2e3a53dfac.html#f102)

Возвращает значение свойства `sides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3cf1d9230c73e"></a>

### `set_cone(cone: bool) → void`

[csg_shape.cpp, строка 2070](../source/modules/a81f2e3a53dfac.html#f103)

Записывает значение свойства `cone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8bb3b3b2ba9676"></a>

### `is_cone() → bool`

[csg_shape.cpp, строка 2076](../source/modules/a81f2e3a53dfac.html#f104)

Возвращает значение свойства `cone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[csg_shape.cpp, строка 2089](../source/modules/a81f2e3a53dfac.html#f107)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[csg_shape.cpp, строка 2094](../source/modules/a81f2e3a53dfac.html#f108)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-414c3f7534fce0"></a>

### `set_smooth_faces(smooth_faces: bool) → void`

[csg_shape.cpp, строка 2080](../source/modules/a81f2e3a53dfac.html#f105)

Записывает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-276906db353fc7"></a>

### `get_smooth_faces() → bool`

[csg_shape.cpp, строка 2085](../source/modules/a81f2e3a53dfac.html#f106)

Возвращает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)

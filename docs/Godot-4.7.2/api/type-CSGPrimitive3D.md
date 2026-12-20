# CSGPrimitive3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGPrimitive3D.xml)

Базовый класс для примитивов CSG.

Родительский класс для различных примитивов CSG. Он содержит код и функциональность, которые являются общими для них. Его нельзя использовать напрямую. Вместо этого используйте один из различных классов, которые наследуют от него.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG имеет значительные затраты ЦП по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG внутри другого узла CSG также имеет значительные затраты ЦП, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Свойства

<a id="entry-189fa8609b59f3"></a>

### `flip_faces`

Тип `bool` · Запись `set_flip_faces` · Чтение `get_flip_faces` · По умолчанию `false`

Если установлено, порядок вершин в каждом треугольнике меняется на обратный, в результате чего отрисовывается задняя сторона сетки.

## Дополнительные методы в дампе Windows

<a id="entry-6d2ccc96bd05c4"></a>

### `set_flip_faces(flip_faces: bool) → void`

[csg_shape.cpp, строка 1289](../source/modules/a81f2e3a53dfac.html#f65)

Записывает значение свойства `flip_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-860602aae8dea5"></a>

### `get_flip_faces() → bool`

[csg_shape.cpp, строка 1299](../source/modules/a81f2e3a53dfac.html#f66)

Возвращает значение свойства `flip_faces`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)

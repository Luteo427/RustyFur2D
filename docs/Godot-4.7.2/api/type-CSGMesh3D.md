# CSGMesh3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGPrimitive3D](type-CSGPrimitive3D.md) → [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGMesh3D.xml)

Форма сетки CSG, использующая ресурс сетки.

Этот узел CSG позволяет использовать любой ресурс сетки в качестве формы CSG, при условии, что он *многообразный*. Форма многообразия замкнута, не пересекается сама с собой, не содержит внутренних граней и не имеет ребер, которые соединяются более чем с двумя гранями. См. также [CSGPolygon3D](type-CSGPolygon3D.md) для рисования 2D-выдавленных полигонов, которые будут использоваться в качестве узлов CSG.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG требует значительных затрат ресурсов ЦП по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с помощью [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG внутри другого узла CSG также требует значительных затрат ресурсов ЦП, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Свойства

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

[Material](type-Material.md), используемый при рисовании формы CSG.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

Ресурс [Mesh](type-Mesh.md) для использования в качестве формы CSG.
**Примечание:** Некоторые типы [Mesh](type-Mesh.md), такие как [PlaneMesh](type-PlaneMesh.md), [PointMesh](type-PointMesh.md), [QuadMesh](type-QuadMesh.md) и [RibbonTrailMesh](type-RibbonTrailMesh.md), исключены из подсказки типа для этого свойства, так как эти примитивы не являются *manifold* и, таким образом, несовместимы с алгоритмом CSG.
**Примечание:** При использовании [ArrayMesh](type-ArrayMesh.md) все атрибуты вершин, кроме `Mesh.ARRAY_VERTEX`, `Mesh.ARRAY_NORMAL` и `Mesh.ARRAY_TEX_UV`, остаются неиспользованными. Только `Mesh.ARRAY_VERTEX` и `Mesh.ARRAY_TEX_UV` будут переданы в графический процессор.
`Mesh.ARRAY_NORMAL` используется только для определения того, какие грани требуют использования плоского затенения. По умолчанию CSGMesh будет игнорировать нормали вершин сетки, пересчитывать их для каждой вершины и использовать сглаженный шейдер. Если для грани требуется плоский шейдер, убедитесь, что все нормали вершин грани приблизительно равны.

## Дополнительные методы в дампе Windows

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[csg_shape.cpp, строка 1486](../source/modules/a81f2e3a53dfac.html#f73)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[csg_shape.cpp, строка 1502](../source/modules/a81f2e3a53dfac.html#f74)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[csg_shape.cpp, строка 1462](../source/modules/a81f2e3a53dfac.html#f70)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[csg_shape.cpp, строка 1470](../source/modules/a81f2e3a53dfac.html#f71)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)

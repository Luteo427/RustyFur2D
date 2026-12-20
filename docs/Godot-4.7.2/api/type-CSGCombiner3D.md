# CSGCombiner3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGCombiner3D.xml)

Узел CSG, позволяющий комбинировать другие модификаторы CSG.

Для сложных расположений фигур иногда требуется добавить структуру к узлам CSG. Узел CSGCombiner3D позволяет вам создать эту структуру. Узел инкапсулирует результат операций CSG своих потомков. Таким образом, можно выполнять операции над одним набором фигур, которые являются потомками одного узла CSGCombiner3D, и набор отдельных операций над вторым набором фигур, которые являются потомками второго узла CSGCombiner3D, а затем выполнять операцию, которая принимает два конечных результата в качестве входных данных для создания окончательной фигуры.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG имеет значительные затраты процессора по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG в пределах другого узла CSG также имеет значительные затраты процессора, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)

# AnimationNodeSub2

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeSub2.xml)

Смешивает две анимации методом вычитания внутри [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Смешивает две анимации вычитающим образом на основе значения количества.
Этот узел анимации обычно используется для предварительного расчета, чтобы отменить любые дополнительные позы из анимации для источника анимации «add» в [AnimationNodeAdd2](type-AnimationNodeAdd2.md) или [AnimationNodeAdd3](type-AnimationNodeAdd3.md).
В общем случае значение смешивания должно находиться в диапазоне `[0.0, 1.0]`, но значения за пределами этого диапазона могут использоваться для усиленных или инвертированных анимаций.
**Примечание:** Это вычисление отличается от использования отрицательного значения в [AnimationNodeAdd2](type-AnimationNodeAdd2.md), поскольку матрицы преобразования не удовлетворяют коммутативному закону. [AnimationNodeSub2](type-AnimationNodeSub2.md) умножает матрицу преобразования инвертированной анимации с левой стороны, тогда как отрицательное [AnimationNodeAdd2](type-AnimationNodeAdd2.md) умножает ее с правой стороны.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)

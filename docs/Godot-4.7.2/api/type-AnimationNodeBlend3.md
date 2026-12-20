# AnimationNodeBlend3

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeBlend3.xml)

Смешивает две из трех анимаций линейно внутри [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Смешивает две анимации из трех линейно из трех на основе значения количества.
Этот узел анимации имеет три входа:
- Базовая анимация для смешивания
- Анимация "-blend" для смешивания, когда количество смешивания отрицательное
- Анимация "+blend" для смешивания, когда количество смешивания положительное
В общем, значение смешивания должно быть в диапазоне `[-1.0, 1.0]`. Значения за пределами этого диапазона могут смешивать усиленные анимации, однако [AnimationNodeAdd3](type-AnimationNodeAdd3.md) подходит для этой цели лучше.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)

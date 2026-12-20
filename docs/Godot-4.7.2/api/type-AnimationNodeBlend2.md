# AnimationNodeBlend2

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeBlend2.xml)

Смешивает две анимации линейно внутри [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Смешивает две анимации линейно на основе значения количества.
В общем случае значение смешивания должно быть в диапазоне `[0.0, 1.0]`. Значения за пределами этого диапазона могут смешивать усиленные или инвертированные анимации, однако [AnimationNodeAdd2](type-AnimationNodeAdd2.md) подходит для этой цели лучше.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)

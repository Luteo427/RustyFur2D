# AnimationNodeAdd2

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeAdd2.xml)

Смешивает две анимации аддитивно внутри [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Смешивает две анимации аддитивно на основе значения количества.
Если количество больше `1.0`, анимация, подключенная к порту "in", смешивается с усиленной анимацией, подключенной к порту "add".
Если количество меньше `0.0`, анимация, подключенная к порту "in", смешивается с инвертированной анимацией, подключенной к порту "add".

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)

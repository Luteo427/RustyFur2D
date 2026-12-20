# AnimationNodeAdd3

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeAdd3.xml)

Смешивает две из трех анимаций аддитивно внутри [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Выполняет аддитивное смешивание двух из трёх анимаций в зависимости от значения параметра amount.
Данный узел анимации имеет три входа:
- Базовая анимация, к которой применяется смешивание
- Анимация "-add", смешиваемая при отрицательном значении amount
- Анимация "+add", смешиваемая при положительном значении amount
Если абсолютное значение amount превышает `1.0`, анимация, подключённая к порту "in", смешивается с усиленной анимацией, подключённой к порту "-add"/"+add".
**Примечание:** Знаки используются только для различения портов, а аддитивное смешивание всегда происходит на основе абсолютных значений, поэтому анимация с порта "-add" не вычитается из анимации порта "in".

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)

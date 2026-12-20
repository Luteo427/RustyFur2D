# SkeletonModification2DStackHolder

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DStackHolder.xml)

Модификация, которая содержит и выполняет [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md).

Этот [SkeletonModification2D](type-SkeletonModification2D.md) содержит ссылку на [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), что позволяет использовать несколько стеков модификаций на одном [Skeleton2D](type-Skeleton2D.md).
**Примечание:** Изменения в удерживаемом [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md) будут выполнены только в том случае, если их режим выполнения совпадает с режимом выполнения SkeletonModification2DStackHolder.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ce138c736312d3"></a>

### `get_held_modification_stack() → SkeletonModificationStack2D`

[skeleton_modification_2d_stackholder.cpp, строка 122](../source/scene/930b58ba567040.html#f7)

Модификаторы `const`

Возвращает [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), который содержит эта модификация.

<a id="entry-0bf68cd66b6cdf"></a>

### `set_held_modification_stack(held_modification_stack: SkeletonModificationStack2D) → void`

[skeleton_modification_2d_stackholder.cpp, строка 113](../source/scene/930b58ba567040.html#f6)

Устанавливает [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), который удерживает эта модификация. Этот стек модификации будет затем выполнен при выполнении этой модификации.

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_stackholder.cpp](../source/scene/930b58ba567040.html)

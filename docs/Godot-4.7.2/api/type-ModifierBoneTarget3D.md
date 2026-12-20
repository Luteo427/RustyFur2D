# ModifierBoneTarget3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ModifierBoneTarget3D.xml)

Узел, который динамически копирует 3D-преобразование кости в ее родителе [Skeleton3D](type-Skeleton3D.md).

Этот узел выбирает кость в [Skeleton3D](type-Skeleton3D.md) и прикрепляется к ней. Это означает, что узел [ModifierBoneTarget3D](type-ModifierBoneTarget3D.md) будет динамически копировать 3D-преобразование выбранной кости.
Функциональность аналогична [BoneAttachment3D](type-BoneAttachment3D.md), но этот узел использует цикл [SkeletonModifier3D](type-SkeletonModifier3D.md) и предназначен для использования в качестве ещё одного целевого объекта [SkeletonModifier3D](type-SkeletonModifier3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-37bb8571579fe5"></a>

### `bone`

Тип `int` · Запись `set_bone` · Чтение `get_bone` · По умолчанию `-1`

Индекс прикрепленной кости.

<a id="entry-b103cf530d9301"></a>

### `bone_name`

Тип `String` · Запись `set_bone_name` · Чтение `get_bone_name` · По умолчанию `""`

Название прикрепленной кости.

## Дополнительные методы в дампе Windows

<a id="entry-4c37a6f38483e6"></a>

### `set_bone_name(bone_name: String) → void`

[modifier_bone_target_3d.cpp, строка 45](../source/scene/c98a63b16204ef.html#f1)

Записывает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be24c1729c139"></a>

### `get_bone_name() → String`

[modifier_bone_target_3d.cpp, строка 53](../source/scene/c98a63b16204ef.html#f2)

Возвращает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aced536146ca3d"></a>

### `set_bone(bone: int) → void`

[modifier_bone_target_3d.cpp, строка 57](../source/scene/c98a63b16204ef.html#f3)

Записывает значение свойства `bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a48274cf0d2bdb"></a>

### `get_bone() → int`

[modifier_bone_target_3d.cpp, строка 70](../source/scene/c98a63b16204ef.html#f4)

Возвращает значение свойства `bone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/modifier_bone_target_3d.cpp](../source/scene/c98a63b16204ef.html)
- [scene/3d/modifier_bone_target_3d.h](../source/scene/e2a8af8e019e52.html)

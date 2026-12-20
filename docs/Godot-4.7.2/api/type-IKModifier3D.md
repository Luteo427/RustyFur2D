# IKModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/IKModifier3D.xml)

Узел для обратной кинематики, который может изменять более одной кости.

Базовый класс [SkeletonModifier3D](type-SkeletonModifier3D.md), содержащий списки суставов и применяющий обратную кинематику. Этот класс включает в себя структуры, перечисления и вспомогательные методы, полезные для решения задач обратной кинематики.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Inverse Kinematics Returns to Godot 4.6 - IKModifier3D](https://godotengine.org/article/inverse-kinematics-returns-to-godot-4-6/#ikmodifier3d-and-7-child-classes)

## Методы

<a id="entry-8a549f5b4e9f82"></a>

### `clear_settings() → void`

[ik_modifier_3d.h, строка 130](../source/scene/91afe1c7d9f55b.html#f3)

Очищает все настройки.

<a id="entry-0bde975aea3f98"></a>

### `get_setting_count() → int`

[ik_modifier_3d.cpp, строка 198](../source/scene/af627d2f44b68a.html#f20)

Модификаторы `const`

Возвращает количество настроек.

<a id="entry-fdb0b93d8bfbc8"></a>

### `reset() → void`

[ik_modifier_3d.cpp, строка 202](../source/scene/af627d2f44b68a.html#f21)

Сбрасывает состояние относительно текущего положения кости.

<a id="entry-d2137431b47e2a"></a>

### `set_setting_count(count: int) → void`

[ik_modifier_3d.h, строка 127](../source/scene/91afe1c7d9f55b.html#f2)

Задает количество настроек.

## Свойства

<a id="entry-6b5e771efb7e63"></a>

### `mutable_bone_axes`

Тип `bool` · Запись `set_mutable_bone_axes` · Чтение `are_bone_axes_mutable` · По умолчанию `true`

Если `true`, решатель извлекает ось кости из положения кости каждый кадр.
Если `false`, решатель извлекает ось кости из состояния покоя кости и кэширует её, что немного повышает производительность, но изменения положения кости, внесённые до обработки этого [IKModifier3D](type-IKModifier3D.md), игнорируются.

## Дополнительные методы в дампе Windows

<a id="entry-33bf601690450d"></a>

### `set_mutable_bone_axes(enabled: bool) → void`

[ik_modifier_3d.cpp, строка 160](../source/scene/af627d2f44b68a.html#f16)

Записывает значение свойства `mutable_bone_axes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c17447cbfa7c80"></a>

### `are_bone_axes_mutable() → bool`

[ik_modifier_3d.cpp, строка 170](../source/scene/af627d2f44b68a.html#f17)

Возвращает значение свойства `mutable_bone_axes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/ik_modifier_3d.cpp](../source/scene/af627d2f44b68a.html)
- [scene/3d/ik_modifier_3d.h](../source/scene/91afe1c7d9f55b.html)

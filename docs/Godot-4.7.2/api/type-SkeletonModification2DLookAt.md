# SkeletonModification2DLookAt

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DLookAt.xml)

Модификация, которая вращает узел [Bone2D](type-Bone2D.md) для обзора цели.

Этот [SkeletonModification2D](type-SkeletonModification2D.md) вращает кость, чтобы посмотреть на цель. Это чрезвычайно полезно для перемещения головы персонажа, чтобы посмотреть на игрока, вращения башни, чтобы посмотреть на цель, или любого другого случая, когда вы хотите заставить кость быстро и легко вращаться в сторону чего-то.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7a8ac259fd2621"></a>

### `get_additional_rotation() → float`

[skeleton_modification_2d_lookat.cpp, строка 293](../source/scene/45417431671187.html#f14)

Модификаторы `const`

Возвращает величину дополнительного поворота, применяемого после выполнения модификации LookAt.

<a id="entry-a8bb08f6100231"></a>

### `get_constraint_angle_invert() → bool`

[skeleton_modification_2d_lookat.cpp, строка 350](../source/scene/45417431671187.html#f23)

Модификаторы `const`

Возвращает, инвертированы ли ограничения для этой модификации или нет.

<a id="entry-eace3ef63ba565"></a>

### `get_constraint_angle_max() → float`

[skeleton_modification_2d_lookat.cpp, строка 337](../source/scene/45417431671187.html#f21)

Модификаторы `const`

Возвращает максимально допустимый угол ограничения.

<a id="entry-40b18dff1369a0"></a>

### `get_constraint_angle_min() → float`

[skeleton_modification_2d_lookat.cpp, строка 324](../source/scene/45417431671187.html#f19)

Модификаторы `const`

Возвращает минимально допустимый угол ограничения.

<a id="entry-0bebc985692897"></a>

### `get_enable_constraint() → bool`

[skeleton_modification_2d_lookat.cpp, строка 311](../source/scene/45417431671187.html#f17)

Модификаторы `const`

Возвращает `true`, если модификация LookAt использует ограничения.

<a id="entry-cfa628383147b6"></a>

### `set_additional_rotation(rotation: float) → void`

[skeleton_modification_2d_lookat.cpp, строка 297](../source/scene/45417431671187.html#f15)

Устанавливает величину дополнительного вращения, которое должно быть применено после выполнения модификации. Это позволяет смещать результаты на введенную величину вращения.

<a id="entry-bf5722471144f6"></a>

### `set_constraint_angle_invert(invert: bool) → void`

[skeleton_modification_2d_lookat.cpp, строка 341](../source/scene/45417431671187.html#f22)

Когда `true`, модификация будет использовать инвертированное ограничение сустава.
Инвертированное ограничение сустава ограничивает [Bone2D](type-Bone2D.md) только углами *вне* введенных минимальных и максимальных углов. По этой причине оно называется инвертированным ограничением сустава, так как оно ограничивает сустав снаружи введенных значений.

<a id="entry-6602222ab1ddfa"></a>

### `set_constraint_angle_max(angle_max: float) → void`

[skeleton_modification_2d_lookat.cpp, строка 328](../source/scene/45417431671187.html#f20)

Устанавливает максимально допустимый угол ограничения.

<a id="entry-e6a6bc971774bb"></a>

### `set_constraint_angle_min(angle_min: float) → void`

[skeleton_modification_2d_lookat.cpp, строка 315](../source/scene/45417431671187.html#f18)

Устанавливает минимально допустимый угол ограничения.

<a id="entry-5cd02d5ec07a34"></a>

### `set_enable_constraint(enable_constraint: bool) → void`

[skeleton_modification_2d_lookat.cpp, строка 301](../source/scene/45417431671187.html#f16)

Устанавливает, будет ли эта модификация использовать ограничения или нет. Когда `true`, ограничения будут применены при решении модификации LookAt.

## Свойства

<a id="entry-143020e34a9619"></a>

### `bone2d_node`

Тип `NodePath` · Запись `set_bone2d_node` · Чтение `get_bone2d_node` · По умолчанию `NodePath("")`

Узел [Bone2D](type-Bone2D.md), на котором будет работать модификация.

<a id="entry-0072e38a5f5e5f"></a>

### `bone_index`

Тип `int` · Запись `set_bone_index` · Чтение `get_bone_index` · По умолчанию `-1`

Индекс узла [Bone2D](type-Bone2D.md), на котором будет действовать модификация.

<a id="entry-b7e05a6f1f80d0"></a>

### `target_nodepath`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

NodePath к узлу, который является целью модификации LookAt. Это узел, к которому модификация повернет [Bone2D](type-Bone2D.md).

## Дополнительные методы в дампе Windows

<a id="entry-1b9cfc155e72ef"></a>

### `set_bone2d_node(bone2d_nodepath: NodePath) → void`

[skeleton_modification_2d_lookat.cpp, строка 228](../source/scene/45417431671187.html#f7)

Записывает значение свойства `bone2d_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4d30c92a361cf"></a>

### `get_bone2d_node() → NodePath`

[skeleton_modification_2d_lookat.cpp, строка 233](../source/scene/45417431671187.html#f8)

Возвращает значение свойства `bone2d_node`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1cdedac62fd045"></a>

### `set_bone_index(bone_idx: int) → void`

[skeleton_modification_2d_lookat.cpp, строка 241](../source/scene/45417431671187.html#f10)

Записывает значение свойства `bone_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d6c404977c11c5"></a>

### `get_bone_index() → int`

[skeleton_modification_2d_lookat.cpp, строка 237](../source/scene/45417431671187.html#f9)

Возвращает значение свойства `bone_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-740171a312fb72"></a>

### `set_target_node(target_nodepath: NodePath) → void`

[skeleton_modification_2d_lookat.cpp, строка 284](../source/scene/45417431671187.html#f12)

Записывает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[skeleton_modification_2d_lookat.cpp, строка 289](../source/scene/45417431671187.html#f13)

Возвращает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_lookat.cpp](../source/scene/45417431671187.html)

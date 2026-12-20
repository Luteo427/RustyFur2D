# SkeletonModification2DCCDIK

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DCCDIK.xml)

Модификация, использующая CCDIK для манипулирования серией костей с целью достижения цели в 2D.

Этот [SkeletonModification2D](type-SkeletonModification2D.md) использует алгоритм, называемый Обратная кинематика циклического спуска по координатам (CCDIK), для управления цепочкой костей в [Skeleton2D](type-Skeleton2D.md) так, чтобы она достигла определенной цели.
CCDIK работает, вращая набор костей, обычно называемый «цепочкой костей», вокруг одной оси. Каждая кость поворачивается так, чтобы быть обращенной к цели с кончика (по умолчанию), что позволяет ей вращаться правильно, достигая цели, через цепочку костей. Поскольку кости вращаются только вокруг одной оси, CCDIK *может* выглядеть более роботизированным, чем другие решатели IK.
**Примечание:** Модификатор CCDIK имеет `ccdik_joints`, которые являются объектами данных, которые содержат данные для каждого сустава в цепочке CCDIK. Это отличается от кости! Суставы CCDIK содержат данные, необходимые для каждой кости в цепочке костей, используемой CCDIK.
CCDIK также полностью поддерживает угловые ограничения, что позволяет лучше контролировать выполнение решения.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5ece86c8a2343a"></a>

### `get_ccdik_joint_bone2d_node(joint_idx: int) → NodePath`

[skeleton_modification_2d_ccdik.cpp, строка 381](../source/scene/c793e074249a91.html#f17)

Модификаторы `const`

Возвращает узел [Bone2D](type-Bone2D.md), назначенный суставу CCDIK в `joint_idx`.

<a id="entry-7a1027fbc55e64"></a>

### `get_ccdik_joint_bone_index(joint_idx: int) → int`

[skeleton_modification_2d_ccdik.cpp, строка 407](../source/scene/c793e074249a91.html#f19)

Модификаторы `const`

Возвращает индекс узла [Bone2D](type-Bone2D.md), назначенного суставу CCDIK в `joint_idx`.

<a id="entry-2d692d588c91c4"></a>

### `get_ccdik_joint_constraint_angle_invert(joint_idx: int) → bool`

[skeleton_modification_2d_ccdik.cpp, строка 482](../source/scene/c793e074249a91.html#f29)

Модификаторы `const`

Возвращает, использует ли соединение CCDIK в `joint_idx` инвертированное ограничение соединения. Подробности см. в `set_ccdik_joint_constraint_angle_invert`.

<a id="entry-739ba7bcf64a69"></a>

### `get_ccdik_joint_constraint_angle_max(joint_idx: int) → float`

[skeleton_modification_2d_ccdik.cpp, строка 466](../source/scene/c793e074249a91.html#f27)

Модификаторы `const`

Возвращает максимальное ограничение угла для сочленения в `joint_idx`.

<a id="entry-fc02c6de1d7e81"></a>

### `get_ccdik_joint_constraint_angle_min(joint_idx: int) → float`

[skeleton_modification_2d_ccdik.cpp, строка 450](../source/scene/c793e074249a91.html#f25)

Модификаторы `const`

Возвращает минимальное ограничение угла для сочленения в `joint_idx`.

<a id="entry-9297617936c199"></a>

### `get_ccdik_joint_enable_constraint(joint_idx: int) → bool`

[skeleton_modification_2d_ccdik.cpp, строка 434](../source/scene/c793e074249a91.html#f23)

Модификаторы `const`

Возвращает информацию о том, включены ли ограничения угла для соединения CCDIK в `joint_idx`.

<a id="entry-900b6fd1dc9f76"></a>

### `get_ccdik_joint_rotate_from_joint(joint_idx: int) → bool`

[skeleton_modification_2d_ccdik.cpp, строка 417](../source/scene/c793e074249a91.html#f21)

Модификаторы `const`

Возвращает, установлено ли соединение в `joint_idx` для вращения от сочленения, `true`, или для вращения от кончика, `false`. По умолчанию вращение происходит от кончика.

<a id="entry-48ef55b415de1c"></a>

### `set_ccdik_joint_bone2d_node(joint_idx: int, bone2d_nodepath: NodePath) → void`

[skeleton_modification_2d_ccdik.cpp, строка 373](../source/scene/c793e074249a91.html#f16)

Устанавливает узел [Bone2D](type-Bone2D.md), назначенный суставу CCDIK в `joint_idx`.

<a id="entry-22b4cbb6da5c06"></a>

### `set_ccdik_joint_bone_index(joint_idx: int, bone_idx: int) → void`

[skeleton_modification_2d_ccdik.cpp, строка 386](../source/scene/c793e074249a91.html#f18)

Устанавливает индекс кости `bone_idx` сустава CCDIK в `joint_idx`. Когда это возможно, это также обновит `bone2d_node` сустава CCDIK на основе данных, предоставленных связанным скелетом.

<a id="entry-155f232c59e5dc"></a>

### `set_ccdik_joint_constraint_angle_invert(joint_idx: int, invert: bool) → void`

[skeleton_modification_2d_ccdik.cpp, строка 471](../source/scene/c793e074249a91.html#f28)

Устанавливает, использует ли соединение CCDIK в `joint_idx` инвертированное ограничение соединения.
Инвертированное ограничение соединения ограничивает соединение CCDIK только углами *вне* введенных минимальных и максимальных углов. По этой причине оно называется инвертированным ограничением соединения, так как оно ограничивает соединение снаружи введенных значений.

<a id="entry-68a38036caa66c"></a>

### `set_ccdik_joint_constraint_angle_max(joint_idx: int, angle_max: float) → void`

[skeleton_modification_2d_ccdik.cpp, строка 455](../source/scene/c793e074249a91.html#f26)

Устанавливает максимальное ограничение угла для сочленения в `joint_idx`.

<a id="entry-62c53c45aad8c1"></a>

### `set_ccdik_joint_constraint_angle_min(joint_idx: int, angle_min: float) → void`

[skeleton_modification_2d_ccdik.cpp, строка 439](../source/scene/c793e074249a91.html#f24)

Устанавливает минимальное ограничение угла для сочленения в `joint_idx`.

<a id="entry-a32a2742e4c124"></a>

### `set_ccdik_joint_enable_constraint(joint_idx: int, enable_constraint: bool) → void`

[skeleton_modification_2d_ccdik.cpp, строка 422](../source/scene/c793e074249a91.html#f22)

Определяет, включены ли ограничения угла на сочленении CCDIK в `joint_idx`. Когда `true`, ограничения будут включены и учтены при решении.

<a id="entry-557765c90a74cf"></a>

### `set_ccdik_joint_rotate_from_joint(joint_idx: int, rotate_from_joint: bool) → void`

[skeleton_modification_2d_ccdik.cpp, строка 412](../source/scene/c793e074249a91.html#f20)

Устанавливает, будет ли сочленение в `joint_idx` настроено на вращение от сочленения, `true`, или на вращение от кончика, `false`.

## Свойства

<a id="entry-1a51c49e2b8dd3"></a>

### `ccdik_data_chain_length`

Тип `int` · Запись `set_ccdik_data_chain_length` · Чтение `get_ccdik_data_chain_length` · По умолчанию `0`

Количество соединений CCDIK в модификации CCDIK.

<a id="entry-b7e05a6f1f80d0"></a>

### `target_nodepath`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

NodePath к узлу, который является целью модификации CCDIK. Это узел, к которому цепь CCDIK попытается повернуть цепочку костей.

<a id="entry-087580fa9ca85e"></a>

### `tip_nodepath`

Тип `NodePath` · Запись `set_tip_node` · Чтение `get_tip_node` · По умолчанию `NodePath("")`

Конечная позиция цепочки CCDIK. Обычно это должен быть дочерний узел [Bone2D](type-Bone2D.md), прикрепленный к конечному [Bone2D](type-Bone2D.md) в цепочке CCDIK.

## Дополнительные методы в дампе Windows

<a id="entry-740171a312fb72"></a>

### `set_target_node(target_nodepath: NodePath) → void`

[skeleton_modification_2d_ccdik.cpp, строка 346](../source/scene/c793e074249a91.html#f10)

Записывает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[skeleton_modification_2d_ccdik.cpp, строка 351](../source/scene/c793e074249a91.html#f11)

Возвращает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3ae3d456ddab33"></a>

### `set_tip_node(tip_nodepath: NodePath) → void`

[skeleton_modification_2d_ccdik.cpp, строка 355](../source/scene/c793e074249a91.html#f12)

Записывает значение свойства `tip_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d78a03a5f54a91"></a>

### `get_tip_node() → NodePath`

[skeleton_modification_2d_ccdik.cpp, строка 360](../source/scene/c793e074249a91.html#f13)

Возвращает значение свойства `tip_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4dee40ab1be523"></a>

### `set_ccdik_data_chain_length(length: int) → void`

[skeleton_modification_2d_ccdik.cpp, строка 364](../source/scene/c793e074249a91.html#f14)

Записывает значение свойства `ccdik_data_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-96daea574b0c04"></a>

### `get_ccdik_data_chain_length() → int`

[skeleton_modification_2d_ccdik.cpp, строка 369](../source/scene/c793e074249a91.html#f15)

Возвращает значение свойства `ccdik_data_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_ccdik.cpp](../source/scene/c793e074249a91.html)

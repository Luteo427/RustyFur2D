# SkeletonModification2DFABRIK

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DFABRIK.xml)

Модификация, использующая FABRIK для манипулирования серией узлов [Bone2D](type-Bone2D.md) для достижения цели.

В [SkeletonModification2D](type-SkeletonModification2D.md) используется алгоритм, называемый «обратной кинематикой прямого и обратного действия» (FABRIK), для поворота цепочки костей таким образом, чтобы она достигла цели.
FABRIK работает, зная положение и длину ряда костей, обычно называемых «цепочкой костей». Сначала выполняется прямой проход, который помещает последнюю кость в позицию цели. Затем все остальные кости перемещаются к конечной кости, оставаясь на заданном расстоянии. Затем выполняется обратный проход, в котором корневая/первая кость в цепочке FABRIK возвращается в начало координат. Затем все остальные кости перемещаются, оставаясь на заданном расстоянии. Это позволяет расположить цепочку костей таким образом, чтобы она достигла цели, когда это возможно, но при этом все кости остаются на правильном расстоянии друг от друга.
Благодаря особенностям работы FABRIK, он часто дает более естественные результаты, чем [SkeletonModification2DCCDIK](type-SkeletonModification2DCCDIK.md).
**Примечание:** Модификатор FABRIK содержит `fabrik_joints`, которые представляют собой объекты данных, хранящие данные для каждого сустава в цепочке FABRIK. Это отличается от узлов [Bone2D](type-Bone2D.md)! Суставы FABRIK содержат данные, необходимые для каждого [Bone2D](type-Bone2D.md) в цепочке костей, используемой FABRIK.
Чтобы контролировать движение суставов FABRIK, можно передать вектор магнита, который может подтолкнуть кости в определённом направлении перед решением, что даёт определённый уровень контроля над конечным результатом.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-810e816cfe97c5"></a>

### `get_fabrik_joint_bone2d_node(joint_idx: int) → NodePath`

[skeleton_modification_2d_fabrik.cpp, строка 380](../source/scene/3db1f05e18eaac.html#f14)

Модификаторы `const`

Возвращает узел [Bone2D](type-Bone2D.md), назначенный суставу FABRIK в `joint_idx`.

<a id="entry-981cf8935b9666"></a>

### `get_fabrik_joint_bone_index(joint_idx: int) → int`

[skeleton_modification_2d_fabrik.cpp, строка 406](../source/scene/3db1f05e18eaac.html#f16)

Модификаторы `const`

Возвращает индекс узла [Bone2D](type-Bone2D.md), назначенного суставу FABRIK в `joint_idx`.

<a id="entry-be7e58ac7139f0"></a>

### `get_fabrik_joint_magnet_position(joint_idx: int) → Vector2`

[skeleton_modification_2d_fabrik.cpp, строка 416](../source/scene/3db1f05e18eaac.html#f18)

Модификаторы `const`

Возвращает вектор положения магнита для сочленения в `joint_idx`.

<a id="entry-cf491348ebbaa2"></a>

### `get_fabrik_joint_use_target_rotation(joint_idx: int) → bool`

[skeleton_modification_2d_fabrik.cpp, строка 426](../source/scene/3db1f05e18eaac.html#f20)

Модификаторы `const`

Возвращает, использует ли сочленение вращение цели, а не позволяет FABRIK вращать сочленение. Эта опция применяется только к кончику/конечному сочленению в цепочке.

<a id="entry-15942a55ba51f1"></a>

### `set_fabrik_joint_bone2d_node(joint_idx: int, bone2d_nodepath: NodePath) → void`

[skeleton_modification_2d_fabrik.cpp, строка 372](../source/scene/3db1f05e18eaac.html#f13)

Устанавливает узел [Bone2D](type-Bone2D.md), назначенный суставу FABRIK, в `joint_idx`.

<a id="entry-9ef9297ba4ed47"></a>

### `set_fabrik_joint_bone_index(joint_idx: int, bone_idx: int) → void`

[skeleton_modification_2d_fabrik.cpp, строка 385](../source/scene/3db1f05e18eaac.html#f15)

Устанавливает индекс кости `bone_idx` сустава FABRIK в `joint_idx`. Когда это возможно, это также обновит `bone2d_node` сустава FABRIK на основе данных, предоставленных связанным скелетом.

<a id="entry-8aa8d112c857bf"></a>

### `set_fabrik_joint_magnet_position(joint_idx: int, magnet_position: Vector2) → void`

[skeleton_modification_2d_fabrik.cpp, строка 411](../source/scene/3db1f05e18eaac.html#f17)

Устанавливает вектор положения магнита для сочленения в `joint_idx`.

<a id="entry-5ec420c5054c1d"></a>

### `set_fabrik_joint_use_target_rotation(joint_idx: int, use_target_rotation: bool) → void`

[skeleton_modification_2d_fabrik.cpp, строка 421](../source/scene/3db1f05e18eaac.html#f19)

Устанавливает, будет ли соединение в `joint_idx` использовать вращение целевого узла вместо того, чтобы позволить FABRIK вращать узел.
**Примечание:** Эта опция работает только для конечного/последнего соединения в цепочке. Для всех остальных узлов эта опция будет игнорироваться.

## Свойства

<a id="entry-ea278ceff4f050"></a>

### `fabrik_data_chain_length`

Тип `int` · Запись `set_fabrik_data_chain_length` · Чтение `get_fabrik_data_chain_length` · По умолчанию `0`

Количество соединений FABRIK в модификации FABRIK.

<a id="entry-b7e05a6f1f80d0"></a>

### `target_nodepath`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

NodePath к узлу, который является целью модификации FABRIK. Этот узел — то, к чему цепь FABRIK попытается повернуть цепочку костей.

## Дополнительные методы в дампе Windows

<a id="entry-740171a312fb72"></a>

### `set_target_node(target_nodepath: NodePath) → void`

[skeleton_modification_2d_fabrik.cpp, строка 354](../source/scene/3db1f05e18eaac.html#f9)

Записывает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[skeleton_modification_2d_fabrik.cpp, строка 359](../source/scene/3db1f05e18eaac.html#f10)

Возвращает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0cdece52695f6e"></a>

### `set_fabrik_data_chain_length(length: int) → void`

[skeleton_modification_2d_fabrik.cpp, строка 363](../source/scene/3db1f05e18eaac.html#f11)

Записывает значение свойства `fabrik_data_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed9d50520712a6"></a>

### `get_fabrik_data_chain_length() → int`

[skeleton_modification_2d_fabrik.cpp, строка 368](../source/scene/3db1f05e18eaac.html#f12)

Возвращает значение свойства `fabrik_data_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_fabrik.cpp](../source/scene/3db1f05e18eaac.html)

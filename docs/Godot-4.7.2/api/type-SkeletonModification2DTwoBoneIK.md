# SkeletonModification2DTwoBoneIK

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DTwoBoneIK.xml)

Модификация, которая вращает две кости, используя закон косинусов, чтобы достичь цели.

Этот [SkeletonModification2D](type-SkeletonModification2D.md) использует алгоритм, обычно называемый TwoBoneIK. Этот алгоритм работает, используя закон косинусов и длины костей, чтобы выяснить, какое вращение имеют кости в данный момент, и какое вращение им нужно, чтобы составить полный треугольник, где первая кость, вторая кость и цель образуют три вершины треугольника. Поскольку алгоритм работает, создавая треугольник, он может работать только с двумя костями.
TwoBoneIK отлично подходит для рук, ног и любых суставов, которые можно представить всего двумя костями, которые сгибаются, чтобы достичь цели. Этот решатель более легкий, чем [SkeletonModification2DFABRIK](type-SkeletonModification2DFABRIK.md), но дает похожие, естественно выглядящие результаты.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-93084cd0822b29"></a>

### `get_joint_one_bone2d_node() → NodePath`

[skeleton_modification_2d_twoboneik.cpp, строка 401](../source/scene/27b0a806ef85e1.html#f18)

Модификаторы `const`

Возвращает узел [Bone2D](type-Bone2D.md), который используется в качестве первой кости в модификации TwoBoneIK.

<a id="entry-1656deef8301f5"></a>

### `get_joint_one_bone_idx() → int`

[skeleton_modification_2d_twoboneik.cpp, строка 435](../source/scene/27b0a806ef85e1.html#f22)

Модификаторы `const`

Возвращает индекс узла [Bone2D](type-Bone2D.md), который используется в качестве первой кости в модификации TwoBoneIK.

<a id="entry-f272992226d4d0"></a>

### `get_joint_two_bone2d_node() → NodePath`

[skeleton_modification_2d_twoboneik.cpp, строка 411](../source/scene/27b0a806ef85e1.html#f20)

Модификаторы `const`

Возвращает узел [Bone2D](type-Bone2D.md), который используется как вторая кость в модификации TwoBoneIK.

<a id="entry-3fbf8d47d6e724"></a>

### `get_joint_two_bone_idx() → int`

[skeleton_modification_2d_twoboneik.cpp, строка 459](../source/scene/27b0a806ef85e1.html#f24)

Модификаторы `const`

Возвращает индекс узла [Bone2D](type-Bone2D.md), который используется в качестве второй кости в модификации TwoBoneIK.

<a id="entry-528b67a48e1ae2"></a>

### `set_joint_one_bone2d_node(bone2d_node: NodePath) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 363](../source/scene/27b0a806ef85e1.html#f11)

Устанавливает узел [Bone2D](type-Bone2D.md), который используется в качестве первой кости в модификации TwoBoneIK.

<a id="entry-f78945c8cbdd40"></a>

### `set_joint_one_bone_idx(bone_idx: int) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 415](../source/scene/27b0a806ef85e1.html#f21)

Устанавливает индекс узла [Bone2D](type-Bone2D.md), который используется в качестве первой кости в модификации TwoBoneIK.

<a id="entry-846481d9649c82"></a>

### `set_joint_two_bone2d_node(bone2d_node: NodePath) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 405](../source/scene/27b0a806ef85e1.html#f19)

Устанавливает узел [Bone2D](type-Bone2D.md), который используется в качестве второй кости в модификации TwoBoneIK.

<a id="entry-db7aeb1eb38680"></a>

### `set_joint_two_bone_idx(bone_idx: int) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 439](../source/scene/27b0a806ef85e1.html#f23)

Устанавливает индекс узла [Bone2D](type-Bone2D.md), который используется в качестве второй кости в модификации TwoBoneIK.

## Свойства

<a id="entry-38c160f27bedda"></a>

### `flip_bend_direction`

Тип `bool` · Запись `set_flip_bend_direction` · Чтение `get_flip_bend_direction` · По умолчанию `false`

Если `true`, кости в модификации будут изгибаться наружу, а не внутрь при сокращении. Если `false`, кости будут изгибаться внутрь при сокращении.

<a id="entry-69776180219a13"></a>

### `target_maximum_distance`

Тип `float` · Запись `set_target_maximum_distance` · Чтение `get_target_maximum_distance` · По умолчанию `0.0`

Максимальное расстояние, на котором может находиться цель. Если цель находится дальше этого расстояния, модификация будет решаться так, как будто она находится на этом максимальном расстоянии. Если установлено значение `0`, модификация будет решаться без ограничений по расстоянию.

<a id="entry-036171d1f2c597"></a>

### `target_minimum_distance`

Тип `float` · Запись `set_target_minimum_distance` · Чтение `get_target_minimum_distance` · По умолчанию `0.0`

Минимальное расстояние, на котором может находиться цель. Если цель находится ближе этого расстояния, модификация будет решаться так, как будто она находится на этом минимальном расстоянии. Если установлено значение `0`, модификация будет решаться без ограничений по расстоянию.

<a id="entry-b7e05a6f1f80d0"></a>

### `target_nodepath`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

NodePath к узлу, который является целью модификации TwoBoneIK. Этот узел будет использоваться модификацией при изгибе узлов [Bone2D](type-Bone2D.md).

## Дополнительные методы в дампе Windows

<a id="entry-740171a312fb72"></a>

### `set_target_node(target_nodepath: NodePath) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 354](../source/scene/27b0a806ef85e1.html#f9)

Записывает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[skeleton_modification_2d_twoboneik.cpp, строка 359](../source/scene/27b0a806ef85e1.html#f10)

Возвращает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a8cb4b162426a8"></a>

### `set_target_minimum_distance(minimum_distance: float) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 369](../source/scene/27b0a806ef85e1.html#f12)

Записывает значение свойства `target_minimum_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83ce7ceff60235"></a>

### `get_target_minimum_distance() → float`

[skeleton_modification_2d_twoboneik.cpp, строка 374](../source/scene/27b0a806ef85e1.html#f13)

Возвращает значение свойства `target_minimum_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-88f077686a1274"></a>

### `set_target_maximum_distance(maximum_distance: float) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 378](../source/scene/27b0a806ef85e1.html#f14)

Записывает значение свойства `target_maximum_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34f43fed7c6cc8"></a>

### `get_target_maximum_distance() → float`

[skeleton_modification_2d_twoboneik.cpp, строка 383](../source/scene/27b0a806ef85e1.html#f15)

Возвращает значение свойства `target_maximum_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1920684426b5bf"></a>

### `set_flip_bend_direction(flip_direction: bool) → void`

[skeleton_modification_2d_twoboneik.cpp, строка 387](../source/scene/27b0a806ef85e1.html#f16)

Записывает значение свойства `flip_bend_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-671abd8a2acfc1"></a>

### `get_flip_bend_direction() → bool`

[skeleton_modification_2d_twoboneik.cpp, строка 397](../source/scene/27b0a806ef85e1.html#f17)

Возвращает значение свойства `flip_bend_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_twoboneik.cpp](../source/scene/27b0a806ef85e1.html)

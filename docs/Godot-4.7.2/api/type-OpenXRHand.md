# OpenXRHand

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRHand.xml)

Узел, поддерживающий отслеживание рук и пальцев в OpenXR.

Этот узел включает функцию отслеживания рук OpenXR. Узел должен быть дочерним узлом узла [XROrigin3D](type-XROrigin3D.md), отслеживание обновит его положение в соответствии с отслеживаемым положением сустава ладони руки игрока (центр пястной кости среднего пальца). Этот узел также обновляет скелет правильно скинированной руки или модели аватара.
Если скелет — это рука (одна из костей руки — корневой узел скелета), то скелет будет размещен относительно положения ладони руки, а сетка руки и скелет должны быть дочерними узлами OpenXRHand.
Если кости руки являются частью полного скелета, то корень руки сохранит свое местоположение с предположением, что для позиционирования руки и руки используется IK.
По умолчанию кости скелета руки изменяются в соответствии с размером отслеживаемой руки. Чтобы сохранить смоделированные размеры костей, измените `bone_update` на применение только вращения.

**deprecated** Вместо этого используйте [XRHandModifier3D](type-XRHandModifier3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-5f5630ed04ddf4"></a>

### `bone_update`

Тип `int` · Запись `set_bone_update` · Чтение `get_bone_update` · Перечисление `OpenXRHand.BoneUpdate` · По умолчанию `0`

Укажите тип обновлений, которые необходимо выполнить для кости.

<a id="entry-0ec96991ae4b3c"></a>

### `hand`

Тип `int` · Запись `set_hand` · Чтение `get_hand` · Перечисление `OpenXRHand.Hands` · По умолчанию `0`

Указывает, отслеживает ли этот узел левую или правую руку игрока.

<a id="entry-f690d14f102c84"></a>

### `hand_skeleton`

Тип `NodePath` · Запись `set_hand_skeleton` · Чтение `get_hand_skeleton` · По умолчанию `NodePath("")`

Установите узел [Skeleton3D](type-Skeleton3D.md), для которого будут обновлены положения поз.

<a id="entry-470f14c61a0f97"></a>

### `motion_range`

Тип `int` · Запись `set_motion_range` · Чтение `get_motion_range` · Перечисление `OpenXRHand.MotionRange` · По умолчанию `0`

Установите диапазон движения (если поддерживается), ограничивающий движение руки.

<a id="entry-bff25388251b33"></a>

### `skeleton_rig`

Тип `int` · Запись `set_skeleton_rig` · Чтение `get_skeleton_rig` · Перечисление `OpenXRHand.SkeletonRig` · По умолчанию `0`

Установите тип скелетной оснастки, с которой совместим `hand_skeleton`.

## Константы и перечисления

<a id="entry-9bf314beaa5775"></a>

### `HAND_LEFT`

Значение `0` · Перечисление `Hands`

Отслеживание левой руки игрока.

<a id="entry-0f1ae67b281f7d"></a>

### `HAND_RIGHT`

Значение `1` · Перечисление `Hands`

Отслеживание правой руки игрока.

<a id="entry-9a030251d85e4a"></a>

### `HAND_MAX`

Значение `2` · Перечисление `Hands`

Максимально поддерживаемые руки.

<a id="entry-0dbaed982eb3d8"></a>

### `MOTION_RANGE_UNOBSTRUCTED`

Значение `0` · Перечисление `MotionRange`

При захвате скелет руки игрока сформирует полный кулак.

<a id="entry-738bb8081fe3db"></a>

### `MOTION_RANGE_CONFORM_TO_CONTROLLER`

Значение `1` · Перечисление `MotionRange`

Когда игрок держит контроллер, скелет руки принимает форму контроллера, который он держит.

<a id="entry-027473e4784e43"></a>

### `MOTION_RANGE_MAX`

Значение `2` · Перечисление `MotionRange`

Максимально поддерживаемые диапазоны движения.

<a id="entry-4db3763669f439"></a>

### `SKELETON_RIG_OPENXR`

Значение `0` · Перечисление `SkeletonRig`

Скелет, совместимый с OpenXR.

<a id="entry-d58bcba142c3f0"></a>

### `SKELETON_RIG_HUMANOID`

Значение `1` · Перечисление `SkeletonRig`

Скелет, соответствующий [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md).

<a id="entry-6b5a7e1b09c007"></a>

### `SKELETON_RIG_MAX`

Значение `2` · Перечисление `SkeletonRig`

Максимально поддерживаемые руки.

<a id="entry-0f74a556e78c7a"></a>

### `BONE_UPDATE_FULL`

Значение `0` · Перечисление `BoneUpdate`

Кости скелета полностью обновлены (как положение, так и поворот) для соответствия отслеживаемым костям.

<a id="entry-b8a1f792241228"></a>

### `BONE_UPDATE_ROTATION_ONLY`

Значение `1` · Перечисление `BoneUpdate`

Кости скелета поворачиваются только для того, чтобы выровняться с отслеживаемыми костями, сохраняя длину костей.

<a id="entry-a48ab2b3464241"></a>

### `BONE_UPDATE_MAX`

Значение `2` · Перечисление `BoneUpdate`

Максимально поддерживаемый режим обновления костей.

## Дополнительные методы в дампе Windows

<a id="entry-575a119890d3f9"></a>

### `set_hand(hand: enum::OpenXRHand.Hands) → void`

[openxr_hand.cpp, строка 84](../source/modules/fd7da2b93dc7b6.html#f2)

Записывает значение свойства `hand`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6f29e5d58b08f4"></a>

### `get_hand() → enum::OpenXRHand.Hands`

[openxr_hand.cpp, строка 90](../source/modules/fd7da2b93dc7b6.html#f3)

Возвращает значение свойства `hand`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9f60652edf4f8f"></a>

### `set_hand_skeleton(hand_skeleton: NodePath) → void`

[openxr_hand.cpp, строка 94](../source/modules/fd7da2b93dc7b6.html#f4)

Записывает значение свойства `hand_skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0decb7994477ac"></a>

### `get_hand_skeleton() → NodePath`

[openxr_hand.cpp, строка 111](../source/modules/fd7da2b93dc7b6.html#f7)

Возвращает значение свойства `hand_skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33112d146b1808"></a>

### `set_motion_range(motion_range: enum::OpenXRHand.MotionRange) → void`

[openxr_hand.cpp, строка 100](../source/modules/fd7da2b93dc7b6.html#f5)

Записывает значение свойства `motion_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4ef906de82d29c"></a>

### `get_motion_range() → enum::OpenXRHand.MotionRange`

[openxr_hand.cpp, строка 107](../source/modules/fd7da2b93dc7b6.html#f6)

Возвращает значение свойства `motion_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c270b5e1b44865"></a>

### `set_skeleton_rig(skeleton_rig: enum::OpenXRHand.SkeletonRig) → void`

[openxr_hand.cpp, строка 136](../source/modules/fd7da2b93dc7b6.html#f9)

Записывает значение свойства `skeleton_rig`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f0ef5e1fb1f20"></a>

### `get_skeleton_rig() → enum::OpenXRHand.SkeletonRig`

[openxr_hand.cpp, строка 142](../source/modules/fd7da2b93dc7b6.html#f10)

Возвращает значение свойства `skeleton_rig`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-36686150a9bb08"></a>

### `set_bone_update(bone_update: enum::OpenXRHand.BoneUpdate) → void`

[openxr_hand.cpp, строка 146](../source/modules/fd7da2b93dc7b6.html#f11)

Записывает значение свойства `bone_update`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-07b2e0da316c10"></a>

### `get_bone_update() → enum::OpenXRHand.BoneUpdate`

[openxr_hand.cpp, строка 152](../source/modules/fd7da2b93dc7b6.html#f12)

Возвращает значение свойства `bone_update`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/scene/openxr_hand.cpp](../source/modules/fd7da2b93dc7b6.html)

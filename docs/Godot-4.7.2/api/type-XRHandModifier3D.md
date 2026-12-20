# XRHandModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRHandModifier3D.xml)

Узел для управления ручными сетками на основе данных [XRHandTracker](type-XRHandTracker.md).

Этот узел использует данные отслеживания руки из [XRHandTracker](type-XRHandTracker.md) для позиционирования скелета сетки руки.
Позиционирование рук выполняется путем создания предка [XRNode3D](type-XRNode3D.md) сетки руки, управляемого тем же [XRHandTracker](type-XRHandTracker.md).
Данные о положении отслеживания руки масштабируются `Skeleton3D.motion_scale` при применении к скелету, что может использоваться для настройки отслеживаемой руки в соответствии с масштабом модели руки.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Свойства

<a id="entry-5f5630ed04ddf4"></a>

### `bone_update`

Тип `int` · Запись `set_bone_update` · Чтение `get_bone_update` · Перечисление `XRHandModifier3D.BoneUpdate` · По умолчанию `0`

Указывает тип обновлений, которые следует выполнять для костей.

<a id="entry-9b1d8cb28866bb"></a>

### `hand_tracker`

Тип `StringName` · Запись `set_hand_tracker` · Чтение `get_hand_tracker` · По умолчанию `&"/user/hand_tracker/left"`

Имя [XRHandTracker](type-XRHandTracker.md), зарегистрированное на [XRServer](type-XRServer.md), для получения данных отслеживания рук.

## Константы и перечисления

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

Представляет размер перечисления `BoneUpdate`.

## Дополнительные методы в дампе Windows

<a id="entry-209735c65c38e2"></a>

### `set_hand_tracker(tracker_name: StringName) → void`

[xr_hand_modifier_3d.cpp, строка 53](../source/scene/c8cb2238fa9b40.html#f1)

Записывает значение свойства `hand_tracker`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94534e72aa9710"></a>

### `get_hand_tracker() → StringName`

[xr_hand_modifier_3d.cpp, строка 61](../source/scene/c8cb2238fa9b40.html#f2)

Возвращает значение свойства `hand_tracker`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b57f714406d588"></a>

### `set_bone_update(bone_update: enum::XRHandModifier3D.BoneUpdate) → void`

[xr_hand_modifier_3d.cpp, строка 65](../source/scene/c8cb2238fa9b40.html#f3)

Записывает значение свойства `bone_update`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-955d29cd4f6e1a"></a>

### `get_bone_update() → enum::XRHandModifier3D.BoneUpdate`

[xr_hand_modifier_3d.cpp, строка 70](../source/scene/c8cb2238fa9b40.html#f4)

Возвращает значение свойства `bone_update`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/xr/xr_hand_modifier_3d.cpp](../source/scene/c8cb2238fa9b40.html)

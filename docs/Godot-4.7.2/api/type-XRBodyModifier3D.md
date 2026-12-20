# XRBodyModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRBodyModifier3D.xml)

Узел для управления сетками тел на основе данных [XRBodyTracker](type-XRBodyTracker.md).

Этот узел использует данные отслеживания тела из [XRBodyTracker](type-XRBodyTracker.md) для позиционирования скелета сетки тела.
Позиционирование тела выполняется путем создания предка [XRNode3D](type-XRNode3D.md) сетки тела, управляемой тем же [XRBodyTracker](type-XRBodyTracker.md).
Данные о положении отслеживания тела масштабируются `Skeleton3D.motion_scale` при применении к скелету, что может использоваться для настройки отслеживаемого тела в соответствии с масштабом модели тела.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Свойства

<a id="entry-82b78a9f79c523"></a>

### `body_tracker`

Тип `StringName` · Запись `set_body_tracker` · Чтение `get_body_tracker` · По умолчанию `&"/user/body_tracker"`

Имя [XRBodyTracker](type-XRBodyTracker.md), зарегистрированное на [XRServer](type-XRServer.md), для получения данных отслеживания тела.

<a id="entry-d5d3cd771828e3"></a>

### `body_update`

Тип `int` · Запись `set_body_update` · Чтение `get_body_update` · Перечисление `XRBodyModifier3D.BodyUpdate` · Битовая маска `true` · По умолчанию `7`

Указывает части тела для обновления.

<a id="entry-5f5630ed04ddf4"></a>

### `bone_update`

Тип `int` · Запись `set_bone_update` · Чтение `get_bone_update` · Перечисление `XRBodyModifier3D.BoneUpdate` · По умолчанию `0`

Указывает тип обновлений, которые следует выполнять для костей.

## Константы и перечисления

<a id="entry-c2e696350ac79c"></a>

### `BODY_UPDATE_UPPER_BODY`

Значение `1` · Перечисление `BodyUpdate` · Битовая маска `true`

Обновить суставы верхней части тела скелета.

<a id="entry-2024849f714f9f"></a>

### `BODY_UPDATE_LOWER_BODY`

Значение `2` · Перечисление `BodyUpdate` · Битовая маска `true`

Обновить суставы нижней части тела скелета.

<a id="entry-4ca78116deecd4"></a>

### `BODY_UPDATE_HANDS`

Значение `4` · Перечисление `BodyUpdate` · Битовая маска `true`

Обновить суставы рук скелета.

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

<a id="entry-d163e22960718c"></a>

### `set_body_tracker(tracker_name: StringName) → void`

[xr_body_modifier_3d.cpp, строка 61](../source/scene/e55c4ee310f96a.html#f1)

Записывает значение свойства `body_tracker`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce81eea86fd3c0"></a>

### `get_body_tracker() → StringName`

[xr_body_modifier_3d.cpp, строка 65](../source/scene/e55c4ee310f96a.html#f2)

Возвращает значение свойства `body_tracker`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c7cb906f6472f"></a>

### `set_body_update(body_update: bitfield::XRBodyModifier3D.BodyUpdate) → void`

[xr_body_modifier_3d.cpp, строка 69](../source/scene/e55c4ee310f96a.html#f3)

Записывает значение свойства `body_update`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1138ef886a951"></a>

### `get_body_update() → bitfield::XRBodyModifier3D.BodyUpdate`

[xr_body_modifier_3d.cpp, строка 77](../source/scene/e55c4ee310f96a.html#f4)

Возвращает значение свойства `body_update`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-96598ec81fb02f"></a>

### `set_bone_update(bone_update: enum::XRBodyModifier3D.BoneUpdate) → void`

[xr_body_modifier_3d.cpp, строка 81](../source/scene/e55c4ee310f96a.html#f5)

Записывает значение свойства `bone_update`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c48a61ddbb094"></a>

### `get_bone_update() → enum::XRBodyModifier3D.BoneUpdate`

[xr_body_modifier_3d.cpp, строка 86](../source/scene/e55c4ee310f96a.html#f6)

Возвращает значение свойства `bone_update`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/xr/xr_body_modifier_3d.cpp](../source/scene/e55c4ee310f96a.html)

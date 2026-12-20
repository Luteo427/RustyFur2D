# SkeletonModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModifier3D.xml)

Узел, который может модифицировать кости Skeleton3D.

[SkeletonModifier3D](type-SkeletonModifier3D.md) извлекает целевой [Skeleton3D](type-Skeleton3D.md), имея родителя [Skeleton3D](type-Skeleton3D.md).
Если есть [AnimationMixer](type-AnimationMixer.md), модификация всегда выполняется после процесса воспроизведения [AnimationMixer](type-AnimationMixer.md).
Этот узел следует использовать для реализации пользовательских решателей IK, ограничений или физики скелета.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Design of the Skeleton Modifier 3D](https://godotengine.org/article/design-of-the-skeleton-modifier-3d/)

## Методы

<a id="entry-c0f658a144682f"></a>

### `_process_modification() → void`

[skeleton_modifier_3d.cpp, строка 134](../source/scene/4acbda10a85f7e.html#f14)

Модификаторы `virtual`

Переопределите этот виртуальный метод, чтобы реализовать пользовательский модификатор скелета. Вам следует сделать что-то вроде получения текущей позы [Skeleton3D](type-Skeleton3D.md) и применить позу здесь.
`_process_modification` не должен применять `influence` к позам костей, поскольку [Skeleton3D](type-Skeleton3D.md) автоматически применяет влияние ко всем позам костей, заданным модификатором.

**deprecated** Вместо этого используйте `_process_modification_with_delta`.

<a id="entry-2ca4c82c270b05"></a>

### `_process_modification_with_delta(delta: float) → void`

Модификаторы `virtual`

Переопределите этот виртуальный метод, чтобы реализовать пользовательский модификатор скелета. Вам следует получить текущую позу [Skeleton3D](type-Skeleton3D.md) и применить её здесь.
Метод `_process_modification_with_delta` не должен применять `influence` к позам костей, поскольку [Skeleton3D](type-Skeleton3D.md) автоматически применяет влияние ко всем позам костей, заданным модификатором.
`delta` передаётся от родительского [Skeleton3D](type-Skeleton3D.md). См. также `Skeleton3D.advance`.
**Примечание:** Этот метод может быть вызван вне `Node._process` и `Node._physics_process` с `delta` равным `0.0`, поскольку модификация должна быть обработана сразу после инициализации [Skeleton3D](type-Skeleton3D.md).

<a id="entry-39c37bd0f2e912"></a>

### `_skeleton_changed(old_skeleton: Skeleton3D, new_skeleton: Skeleton3D) → void`

[skeleton_modifier_3d.cpp, строка 76](../source/scene/4acbda10a85f7e.html#f4)

Модификаторы `virtual`

Вызывается при изменении скелета.

<a id="entry-e54ad55f72c0bc"></a>

### `_validate_bone_names() → void`

[skeleton_modifier_3d.cpp, строка 80](../source/scene/4acbda10a85f7e.html#f5)

Модификаторы `virtual`

Вызывается, когда необходимо проверить имена и индексы костей, например, при входе в дерево сцены или изменении скелета.

<a id="entry-0a480107172a60"></a>

### `get_skeleton() → Skeleton3D`

[skeleton_modifier_3d.cpp, строка 46](../source/scene/4acbda10a85f7e.html#f1)

Модификаторы `const`

Возвращает родительский узел [Skeleton3D](type-Skeleton3D.md), если он существует. В противном случае возвращает `null`.

## Свойства

<a id="entry-f5841686c20400"></a>

### `active`

Тип `bool` · Запись `set_active` · Чтение `is_active` · По умолчанию `true`

Если `true`, то [SkeletonModifier3D](type-SkeletonModifier3D.md) будет обработан.

<a id="entry-1c5c6d690dedf0"></a>

### `influence`

Тип `float` · Запись `set_influence` · Чтение `get_influence` · По умолчанию `1.0`

Устанавливает влияние модификации.
**Примечание:** Это значение используется [Skeleton3D](type-Skeleton3D.md) для смешивания, поэтому [SkeletonModifier3D](type-SkeletonModifier3D.md) всегда должен применять только 100% результата без интерполяции.

## Сигналы

<a id="entry-dbef0814167638"></a>

### `modification_processed()`

Уведомляет о завершении модификации.
**Примечание:** Если вы хотите получить измененную позу кости модификатором, вы должны использовать `Skeleton3D.get_bone_pose` или `Skeleton3D.get_bone_global_pose` в момент срабатывания этого сигнала.

## Константы и перечисления

<a id="entry-b7acdb35120306"></a>

### `BONE_AXIS_PLUS_X`

Значение `0` · Перечисление `BoneAxis`

Перечисленное значение для оси +X.

<a id="entry-b4aa6845800b35"></a>

### `BONE_AXIS_MINUS_X`

Значение `1` · Перечисление `BoneAxis`

Перечисленное значение для оси -X.

<a id="entry-bb097ac562b537"></a>

### `BONE_AXIS_PLUS_Y`

Значение `2` · Перечисление `BoneAxis`

Перечисленное значение для оси +Y.

<a id="entry-e0f10079cb2b7b"></a>

### `BONE_AXIS_MINUS_Y`

Значение `3` · Перечисление `BoneAxis`

Перечисленное значение для оси -Y.

<a id="entry-9e312965dcaa7f"></a>

### `BONE_AXIS_PLUS_Z`

Значение `4` · Перечисление `BoneAxis`

Перечисленное значение для оси +Z.

<a id="entry-dacf61e7ba037c"></a>

### `BONE_AXIS_MINUS_Z`

Значение `5` · Перечисление `BoneAxis`

Перечисленное значение для оси -Z.

<a id="entry-7e79021889836f"></a>

### `BONE_DIRECTION_PLUS_X`

Значение `0` · Перечисление `BoneDirection`

Перечисленное значение для оси +X.

<a id="entry-ca33fd37a62a0a"></a>

### `BONE_DIRECTION_MINUS_X`

Значение `1` · Перечисление `BoneDirection`

Перечисленное значение для оси -X.

<a id="entry-0d658bbfafe4da"></a>

### `BONE_DIRECTION_PLUS_Y`

Значение `2` · Перечисление `BoneDirection`

Перечисленное значение для оси +Y.

<a id="entry-7b2258af1fd42a"></a>

### `BONE_DIRECTION_MINUS_Y`

Значение `3` · Перечисление `BoneDirection`

Перечисленное значение для оси -Y.

<a id="entry-cf9640c93970a4"></a>

### `BONE_DIRECTION_PLUS_Z`

Значение `4` · Перечисление `BoneDirection`

Перечисленное значение для оси +Z.

<a id="entry-3947ed6768f0bf"></a>

### `BONE_DIRECTION_MINUS_Z`

Значение `5` · Перечисление `BoneDirection`

Перечисленное значение для оси -Z.

<a id="entry-4a53a722710519"></a>

### `BONE_DIRECTION_FROM_PARENT`

Значение `6` · Перечисление `BoneDirection`

Перечисленное значение для оси от родительской кости до дочерней кости.

<a id="entry-846d19a1f2374b"></a>

### `SECONDARY_DIRECTION_NONE`

Значение `0` · Перечисление `SecondaryDirection`

Перечисляемое значение для случая, когда ось не определена.

<a id="entry-29f6a18cce139b"></a>

### `SECONDARY_DIRECTION_PLUS_X`

Значение `1` · Перечисление `SecondaryDirection`

Перечисленное значение для оси +X.

<a id="entry-543a14ae580bbd"></a>

### `SECONDARY_DIRECTION_MINUS_X`

Значение `2` · Перечисление `SecondaryDirection`

Перечисленное значение для оси -X.

<a id="entry-8e119b51aaae1f"></a>

### `SECONDARY_DIRECTION_PLUS_Y`

Значение `3` · Перечисление `SecondaryDirection`

Перечисленное значение для оси +Y.

<a id="entry-85de112768a23e"></a>

### `SECONDARY_DIRECTION_MINUS_Y`

Значение `4` · Перечисление `SecondaryDirection`

Перечисленное значение для оси -Y.

<a id="entry-98bad16225ea3f"></a>

### `SECONDARY_DIRECTION_PLUS_Z`

Значение `5` · Перечисление `SecondaryDirection`

Перечисленное значение для оси +Z.

<a id="entry-cce2b4c4d330e8"></a>

### `SECONDARY_DIRECTION_MINUS_Z`

Значение `6` · Перечисление `SecondaryDirection`

Перечисленное значение для оси -Z.

<a id="entry-513016d7e3350c"></a>

### `SECONDARY_DIRECTION_CUSTOM`

Значение `7` · Перечисление `SecondaryDirection`

Перечисляемое значение для необязательной оси.

<a id="entry-72479044a896dc"></a>

### `ROTATION_AXIS_X`

Значение `0` · Перечисление `RotationAxis`

Перечисленное значение для вращения оси X.

<a id="entry-ee54e5b18e5bb7"></a>

### `ROTATION_AXIS_Y`

Значение `1` · Перечисление `RotationAxis`

Перечисленное значение для вращения оси Y.

<a id="entry-0704d139bdc0a3"></a>

### `ROTATION_AXIS_Z`

Значение `2` · Перечисление `RotationAxis`

Перечисленное значение для вращения оси Z.

<a id="entry-76230063b1b6b7"></a>

### `ROTATION_AXIS_ALL`

Значение `3` · Перечисление `RotationAxis`

Перечисленное значение для неограниченного вращения.

<a id="entry-1bc92fdfee1fa5"></a>

### `ROTATION_AXIS_CUSTOM`

Значение `4` · Перечисление `RotationAxis`

Перечисляемое значение для необязательной оси вращения.

## Дополнительные методы в дампе Windows

<a id="entry-9734aa98e35242"></a>

### `set_active(active: bool) → void`

[skeleton_modifier_3d.cpp, строка 101](../source/scene/4acbda10a85f7e.html#f8)

Записывает значение свойства `active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8972ae2c09f62a"></a>

### `is_active() → bool`

[skeleton_modifier_3d.cpp, строка 110](../source/scene/4acbda10a85f7e.html#f9)

Возвращает значение свойства `active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ffb2cb2a87e26c"></a>

### `set_influence(influence: float) → void`

[skeleton_modifier_3d.cpp, строка 118](../source/scene/4acbda10a85f7e.html#f11)

Записывает значение свойства `influence`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40060b94cbada1"></a>

### `get_influence() → float`

[skeleton_modifier_3d.cpp, строка 122](../source/scene/4acbda10a85f7e.html#f12)

Возвращает значение свойства `influence`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/skeleton_modifier_3d.cpp](../source/scene/4acbda10a85f7e.html)
- [scene/3d/skeleton_modifier_3d.h](../source/scene/10475d7b67404a.html)

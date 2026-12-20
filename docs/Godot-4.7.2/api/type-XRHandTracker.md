# XRHandTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRHandTracker.xml)

Отслеживаемая рука в XR.

Система отслеживания рук создаст экземпляр этого объекта и добавит его в [XRServer](type-XRServer.md). Затем эта система отслеживания получит данные скелета, преобразует их в скелет руки гуманоида Godot и сохранит эти данные в объекте [XRHandTracker](type-XRHandTracker.md). 
Используйте [XRHandModifier3D](type-XRHandModifier3D.md) для анимации сетки руки с использованием данных отслеживания рук.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-47f5ad84368194"></a>

### `get_hand_joint_angular_velocity(joint: int) → Vector3`

[xr_hand_tracker.cpp, строка 172](../source/servers/4137049b9a1a32.html#f16)

Модификаторы `const`

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Возвращает угловую скорость для заданного сустава руки.

<a id="entry-212f285af2f47d"></a>

### `get_hand_joint_flags(joint: int) → int`

[xr_hand_tracker.cpp, строка 132](../source/servers/4137049b9a1a32.html#f8)

Модификаторы `const`

Перечисление результата `XRHandTracker.HandJointFlags`

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Возвращает флаги о достоверности данных отслеживания для указанного сустава руки.

<a id="entry-3b69e58ba85907"></a>

### `get_hand_joint_linear_velocity(joint: int) → Vector3`

[xr_hand_tracker.cpp, строка 162](../source/servers/4137049b9a1a32.html#f14)

Модификаторы `const`

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Возвращает линейную скорость для заданного сустава руки.

<a id="entry-6a8fa56fc64878"></a>

### `get_hand_joint_radius(joint: int) → float`

[xr_hand_tracker.cpp, строка 152](../source/servers/4137049b9a1a32.html#f12)

Модификаторы `const`

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Возвращает радиус указанного сустава руки.

<a id="entry-47abfba2e8285e"></a>

### `get_hand_joint_transform(joint: int) → Transform3D`

[xr_hand_tracker.cpp, строка 142](../source/servers/4137049b9a1a32.html#f10)

Модификаторы `const`

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Возвращает преобразование для заданного сустава руки.

<a id="entry-e7830cc66c3e40"></a>

### `set_hand_joint_angular_velocity(joint: int, angular_velocity: Vector3) → void`

[xr_hand_tracker.cpp, строка 167](../source/servers/4137049b9a1a32.html#f15)

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Устанавливает угловую скорость для данного сустава руки.

<a id="entry-48e618de0090e4"></a>

### `set_hand_joint_flags(joint: int, flags: int) → void`

[xr_hand_tracker.cpp, строка 127](../source/servers/4137049b9a1a32.html#f7)

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Аргумент `flags` · Перечисление `XRHandTracker.HandJointFlags` · Битовая маска `true`

Устанавливает флаги о достоверности данных отслеживания для данного сустава руки.

<a id="entry-1932cba10a7580"></a>

### `set_hand_joint_linear_velocity(joint: int, linear_velocity: Vector3) → void`

[xr_hand_tracker.cpp, строка 157](../source/servers/4137049b9a1a32.html#f13)

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Устанавливает линейную скорость для данного сустава руки.

<a id="entry-e0b08b99c68345"></a>

### `set_hand_joint_radius(joint: int, radius: float) → void`

[xr_hand_tracker.cpp, строка 147](../source/servers/4137049b9a1a32.html#f11)

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Устанавливает радиус указанного сустава руки.

<a id="entry-610b8a75b71e1e"></a>

### `set_hand_joint_transform(joint: int, transform: Transform3D) → void`

[xr_hand_tracker.cpp, строка 137](../source/servers/4137049b9a1a32.html#f9)

Аргумент `joint` · Перечисление `XRHandTracker.HandJoint`

Устанавливает преобразование для указанного сустава руки.

## Свойства

<a id="entry-0ec96991ae4b3c"></a>

### `hand`

Тип `int` · Запись `set_tracker_hand` · Чтение `get_tracker_hand` · Переопределяет `XRPositionalTracker` · Перечисление `XRPositionalTracker.TrackerHand` · По умолчанию `1`

Свойство унаследовано от [XRPositionalTracker](type-XRPositionalTracker.md). Здесь приведено значение для XRHandTracker.

Определяет, к какой руке относится этот трекер.

<a id="entry-889993926cf99f"></a>

### `hand_tracking_source`

Тип `int` · Запись `set_hand_tracking_source` · Чтение `get_hand_tracking_source` · Перечисление `XRHandTracker.HandTrackingSource` · По умолчанию `0`

Источник данных отслеживания рук.

<a id="entry-43a906fffe1322"></a>

### `has_tracking_data`

Тип `bool` · Запись `set_has_tracking_data` · Чтение `get_has_tracking_data` · По умолчанию `false`

Если `true`, данные отслеживания руки действительны.

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_tracker_type` · Чтение `get_tracker_type` · Переопределяет `XRTracker` · Перечисление `XRServer.TrackerType` · По умолчанию `16`

Свойство унаследовано от [XRTracker](type-XRTracker.md). Здесь приведено значение для XRHandTracker.

Тип трекера.

## Константы и перечисления

<a id="entry-f34978611bbce0"></a>

### `HAND_TRACKING_SOURCE_UNKNOWN`

Значение `0` · Перечисление `HandTrackingSource`

Источник данных отслеживания рук неизвестен.

<a id="entry-cc5ad4895303b9"></a>

### `HAND_TRACKING_SOURCE_UNOBSTRUCTED`

Значение `1` · Перечисление `HandTrackingSource`

Источник данных отслеживания рук не имеет препятствий, что означает, что используется точный метод отслеживания рук. К ним относятся оптическое отслеживание рук, перчатки с данными и т. д.

<a id="entry-dc1f414d69a5a8"></a>

### `HAND_TRACKING_SOURCE_CONTROLLER`

Значение `2` · Перечисление `HandTrackingSource`

Источником данных отслеживания рук является контроллер, то есть положения суставов определяются на основе входных данных контроллера.

<a id="entry-e4ce141ec6f71d"></a>

### `HAND_TRACKING_SOURCE_NOT_TRACKED`

Значение `3` · Перечисление `HandTrackingSource`

Данные отслеживания руки не отслеживаются. Это означает, что рука закрыта, контроллер выключен или отслеживание не поддерживается для текущего типа ввода.

<a id="entry-a35cc8b0400d98"></a>

### `HAND_TRACKING_SOURCE_MAX`

Значение `4` · Перечисление `HandTrackingSource`

Представляет размер перечисления `HandTrackingSource`.

<a id="entry-eaa41e11393719"></a>

### `HAND_JOINT_PALM`

Значение `0` · Перечисление `HandJoint`

Ладонный сустав.

<a id="entry-e5b36712072283"></a>

### `HAND_JOINT_WRIST`

Значение `1` · Перечисление `HandJoint`

Лучезапястный сустав.

<a id="entry-77836b2d70fee1"></a>

### `HAND_JOINT_THUMB_METACARPAL`

Значение `2` · Перечисление `HandJoint`

Пястно-запястный сустав большого пальца.

<a id="entry-6911796ddc95c7"></a>

### `HAND_JOINT_THUMB_PHALANX_PROXIMAL`

Значение `3` · Перечисление `HandJoint`

Проксимальный сустав фаланги большого пальца.

<a id="entry-719cf58a60e1f8"></a>

### `HAND_JOINT_THUMB_PHALANX_DISTAL`

Значение `4` · Перечисление `HandJoint`

Дистальный сустав фаланги большого пальца.

<a id="entry-685fff1d4eb48b"></a>

### `HAND_JOINT_THUMB_TIP`

Значение `5` · Перечисление `HandJoint`

Сустав кончика большого пальца.

<a id="entry-777c0a884d77a2"></a>

### `HAND_JOINT_INDEX_FINGER_METACARPAL`

Значение `6` · Перечисление `HandJoint`

Пястно-запястный сустав указательного пальца.

<a id="entry-c966669c92e68c"></a>

### `HAND_JOINT_INDEX_FINGER_PHALANX_PROXIMAL`

Значение `7` · Перечисление `HandJoint`

Проксимальный сустав фаланги указательного пальца.

<a id="entry-e7fe5cfb44444c"></a>

### `HAND_JOINT_INDEX_FINGER_PHALANX_INTERMEDIATE`

Значение `8` · Перечисление `HandJoint`

Промежуточный сустав фаланги указательного пальца.

<a id="entry-054f7ecbf81e99"></a>

### `HAND_JOINT_INDEX_FINGER_PHALANX_DISTAL`

Значение `9` · Перечисление `HandJoint`

Дистальный сустав фаланги указательного пальца.

<a id="entry-0ab0cd90a7425a"></a>

### `HAND_JOINT_INDEX_FINGER_TIP`

Значение `10` · Перечисление `HandJoint`

Кончик указательного пальца.

<a id="entry-51a524cd4803c9"></a>

### `HAND_JOINT_MIDDLE_FINGER_METACARPAL`

Значение `11` · Перечисление `HandJoint`

Пястно-запястный сустав среднего пальца.

<a id="entry-e51d2647bd1cd9"></a>

### `HAND_JOINT_MIDDLE_FINGER_PHALANX_PROXIMAL`

Значение `12` · Перечисление `HandJoint`

Проксимальный сустав фаланги среднего пальца.

<a id="entry-12dc1f36bf20a1"></a>

### `HAND_JOINT_MIDDLE_FINGER_PHALANX_INTERMEDIATE`

Значение `13` · Перечисление `HandJoint`

Промежуточный сустав фаланги среднего пальца.

<a id="entry-db0cb0bd125eb1"></a>

### `HAND_JOINT_MIDDLE_FINGER_PHALANX_DISTAL`

Значение `14` · Перечисление `HandJoint`

Дистальный сустав фаланги среднего пальца.

<a id="entry-9a0f2e303e7cca"></a>

### `HAND_JOINT_MIDDLE_FINGER_TIP`

Значение `15` · Перечисление `HandJoint`

Кончик среднего пальца.

<a id="entry-52d325929a1743"></a>

### `HAND_JOINT_RING_FINGER_METACARPAL`

Значение `16` · Перечисление `HandJoint`

Пястно-запястный сустав безымянного пальца.

<a id="entry-676bea2dc8fcb7"></a>

### `HAND_JOINT_RING_FINGER_PHALANX_PROXIMAL`

Значение `17` · Перечисление `HandJoint`

Проксимальный сустав фаланги безымянного пальца.

<a id="entry-e878535778e7fd"></a>

### `HAND_JOINT_RING_FINGER_PHALANX_INTERMEDIATE`

Значение `18` · Перечисление `HandJoint`

Промежуточный сустав фаланги безымянного пальца.

<a id="entry-90f59fbda6d27c"></a>

### `HAND_JOINT_RING_FINGER_PHALANX_DISTAL`

Значение `19` · Перечисление `HandJoint`

Дистальный сустав фаланги безымянного пальца.

<a id="entry-e20136d2a52afd"></a>

### `HAND_JOINT_RING_FINGER_TIP`

Значение `20` · Перечисление `HandJoint`

Сустав кончика безымянного пальца.

<a id="entry-38bcab5bbc9c7f"></a>

### `HAND_JOINT_PINKY_FINGER_METACARPAL`

Значение `21` · Перечисление `HandJoint`

Пястно-запястный сустав мизинца.

<a id="entry-238401f0d56a8b"></a>

### `HAND_JOINT_PINKY_FINGER_PHALANX_PROXIMAL`

Значение `22` · Перечисление `HandJoint`

Проксимальный сустав фаланги мизинца.

<a id="entry-4a1a3e64589583"></a>

### `HAND_JOINT_PINKY_FINGER_PHALANX_INTERMEDIATE`

Значение `23` · Перечисление `HandJoint`

Промежуточный сустав фаланги мизинца.

<a id="entry-7af46bde4893c5"></a>

### `HAND_JOINT_PINKY_FINGER_PHALANX_DISTAL`

Значение `24` · Перечисление `HandJoint`

Дистальный сустав фаланги мизинца.

<a id="entry-90ddb851b6d32d"></a>

### `HAND_JOINT_PINKY_FINGER_TIP`

Значение `25` · Перечисление `HandJoint`

Сустав кончика мизинца.

<a id="entry-cd846a4d8a29ec"></a>

### `HAND_JOINT_MAX`

Значение `26` · Перечисление `HandJoint`

Представляет размер перечисления `HandJoint`.

<a id="entry-f026391721a84b"></a>

### `HAND_JOINT_FLAG_ORIENTATION_VALID`

Значение `1` · Перечисление `HandJointFlags` · Битовая маска `true`

Данные об ориентации сустава кисти достоверны.

<a id="entry-b1a6ce3509309c"></a>

### `HAND_JOINT_FLAG_ORIENTATION_TRACKED`

Значение `2` · Перечисление `HandJointFlags` · Битовая маска `true`

Ориентация сустава руки активно отслеживается. Не может быть установлена, если отслеживание временно потеряно.

<a id="entry-b9cae950f15b0f"></a>

### `HAND_JOINT_FLAG_POSITION_VALID`

Значение `4` · Перечисление `HandJointFlags` · Битовая маска `true`

Данные о положении сустава кисти достоверны.

<a id="entry-8c7e2d5b44471a"></a>

### `HAND_JOINT_FLAG_POSITION_TRACKED`

Значение `8` · Перечисление `HandJointFlags` · Битовая маска `true`

Положение сустава руки активно отслеживается. Не может быть установлено, если отслеживание временно потеряно.

<a id="entry-f14bcb418ea726"></a>

### `HAND_JOINT_FLAG_LINEAR_VELOCITY_VALID`

Значение `16` · Перечисление `HandJointFlags` · Битовая маска `true`

Данные о линейной скорости сустава кисти достоверны.

<a id="entry-6131518487c367"></a>

### `HAND_JOINT_FLAG_ANGULAR_VELOCITY_VALID`

Значение `32` · Перечисление `HandJointFlags` · Битовая маска `true`

Данные об угловой скорости сустава кисти достоверны.

## Дополнительные методы в дампе Windows

<a id="entry-70ce8ba1da8ca5"></a>

### `set_has_tracking_data(has_data: bool) → void`

[xr_hand_tracker.cpp, строка 111](../source/servers/4137049b9a1a32.html#f3)

Записывает значение свойства `has_tracking_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3fca0078af25d2"></a>

### `get_has_tracking_data() → bool`

[xr_hand_tracker.cpp, строка 115](../source/servers/4137049b9a1a32.html#f4)

Возвращает значение свойства `has_tracking_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-db7f979d054d6c"></a>

### `set_hand_tracking_source(source: enum::XRHandTracker.HandTrackingSource) → void`

[xr_hand_tracker.cpp, строка 119](../source/servers/4137049b9a1a32.html#f5)

Записывает значение свойства `hand_tracking_source`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c599ea0e432286"></a>

### `get_hand_tracking_source() → enum::XRHandTracker.HandTrackingSource`

[xr_hand_tracker.cpp, строка 123](../source/servers/4137049b9a1a32.html#f6)

Возвращает значение свойства `hand_tracking_source`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/xr/xr_hand_tracker.cpp](../source/servers/4137049b9a1a32.html)

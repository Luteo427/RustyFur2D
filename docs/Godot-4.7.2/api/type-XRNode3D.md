# XRNode3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRNode3D.xml)

3D-узел, положение которого автоматически обновляется [XRServer](type-XRServer.md).

Этот узел можно привязать к определённой позе [XRPositionalTracker](type-XRPositionalTracker.md), и его `Node3D.transform` будет автоматически обновляться [XRServer](type-XRServer.md). Узлы этого типа должны быть добавлены как дочерние элементы узла [XROrigin3D](type-XROrigin3D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-3b39e621e21d5f"></a>

### `get_has_tracking_data() → bool`

[xr_nodes.cpp, строка 353](../source/scene/61d666374e6d43.html#f23)

Модификаторы `const`

Возвращает `true`, если `tracker` имеет текущие данные отслеживания для отслеживаемой `pose`.

<a id="entry-bb3c4611538aab"></a>

### `get_is_active() → bool`

[xr_nodes.cpp, строка 343](../source/scene/61d666374e6d43.html#f22)

Модификаторы `const`

Возвращает `true`, если `tracker` зарегистрирован и `pose` отслеживается.

<a id="entry-9821ec3f2347ad"></a>

### `get_pose() → XRPose`

[xr_nodes.cpp, строка 369](../source/scene/61d666374e6d43.html#f25)

Возвращает [XRPose](type-XRPose.md), содержащий текущее состояние отслеживаемой позы. Это дает доступ к дополнительным свойствам этой позы.

<a id="entry-a0a1e701e694f9"></a>

### `trigger_haptic_pulse(action_name: String, frequency: float, amplitude: float, duration_sec: float, delay_sec: float) → void`

[xr_nodes.cpp, строка 357](../source/scene/61d666374e6d43.html#f24)

Запускает тактильный импульс на устройстве, связанном с этим интерфейсом.
`action_name` — имя действия для этого импульса.
`frequency` — частота импульса, установлена на `0.0`, чтобы система использовала частоту по умолчанию.
`amplitude` — амплитуда импульса между `0.0` и `1.0`.
`duration_sec` — длительность импульса в секундах.
`delay_sec` — задержка в секундах перед подачей импульса.

## Свойства

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для XRNode3D.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-044ecb152146f4"></a>

### `pose`

Тип `StringName` · Запись `set_pose_name` · Чтение `get_pose_name` · По умолчанию `&"default"`

Имя позы, к которой мы привязаны. Какие позы поддерживает трекер, неизвестно во время проектирования.
Godot определяет ряд стандартных имен поз, таких как `aim` и `grip`, но другие могут быть настроены в заданном [XRInterface](type-XRInterface.md).

<a id="entry-6bd38173ff4a5d"></a>

### `show_when_tracked`

Тип `bool` · Запись `set_show_when_tracked` · Чтение `get_show_when_tracked` · По умолчанию `false`

Позволяет отображать узел при начале отслеживания и скрывать узел при потере отслеживания.

<a id="entry-27b9ba7da93358"></a>

### `tracker`

Тип `StringName` · Запись `set_tracker` · Чтение `get_tracker` · По умолчанию `&""`

Имя трекера, к которому мы привязаны. Какие трекеры доступны, неизвестно во время проектирования.
Godot определяет ряд стандартных трекеров, таких как `left_hand` и `right_hand`, но другие могут быть настроены в заданном [XRInterface](type-XRInterface.md).

## Сигналы

<a id="entry-6a23f4d19ebc76"></a>

### `tracking_changed(tracking: bool)`

Выдается, когда `tracker` начинает или прекращает получать обновленные данные отслеживания для отслеживаемой `pose`. Аргумент `tracking` указывает, получает ли трекер обновленные данные отслеживания.

## Дополнительные методы в дампе Windows

<a id="entry-d5acd4ecd527d3"></a>

### `set_tracker(tracker_name: StringName) → void`

[xr_nodes.cpp, строка 295](../source/scene/61d666374e6d43.html#f16)

Записывает значение свойства `tracker`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1aeb358c813aae"></a>

### `get_tracker() → StringName`

[xr_nodes.cpp, строка 315](../source/scene/61d666374e6d43.html#f17)

Возвращает значение свойства `tracker`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6ff538e5075e8d"></a>

### `set_pose_name(pose: StringName) → void`

[xr_nodes.cpp, строка 319](../source/scene/61d666374e6d43.html#f18)

Записывает значение свойства `pose`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6571baa3d1ca10"></a>

### `get_pose_name() → StringName`

[xr_nodes.cpp, строка 329](../source/scene/61d666374e6d43.html#f19)

Возвращает значение свойства `pose`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad58bbf1bd118c"></a>

### `set_show_when_tracked(show: bool) → void`

[xr_nodes.cpp, строка 333](../source/scene/61d666374e6d43.html#f20)

Записывает значение свойства `show_when_tracked`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bfbd1854c3a7da"></a>

### `get_show_when_tracked() → bool`

[xr_nodes.cpp, строка 339](../source/scene/61d666374e6d43.html#f21)

Возвращает значение свойства `show_when_tracked`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/xr/xr_nodes.cpp](../source/scene/61d666374e6d43.html)

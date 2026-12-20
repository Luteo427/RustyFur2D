# XRPositionalTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRPositionalTracker.xml)

Отслеживаемый объект.

Экземпляр этого объекта представляет отслеживаемое устройство, например контроллер или опорную точку. HMD здесь не представлены, так как они обрабатываются внутри.
Поскольку контроллеры включены и [XRInterface](type-XRInterface.md) обнаруживает их, экземпляры этого объекта автоматически добавляются в этот список активных объектов отслеживания, доступных через [XRServer](type-XRServer.md).
[XRNode3D](type-XRNode3D.md) и [XRAnchor3D](type-XRAnchor3D.md) оба потребляют объекты этого типа и должны использоваться в вашем проекте. Позиционные трекеры — это просто внутренние объекты, которые заставляют все это работать. Они в основном открыты, чтобы интерфейсы на основе GDExtension могли взаимодействовать с ними.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-e117fdab398dc3"></a>

### `get_input(name: StringName) → Variant`

[xr_positional_tracker.cpp, строка 134](../source/servers/2b79e3ba8fdbd9.html#f9)

Модификаторы `const`

Возвращает входные данные для этого трекера. Он может возвращать логическое значение, значение с плавающей точкой или значение [Vector2](type-Vector2.md) в зависимости от того, является ли входные данные кнопкой, триггером или джойстиком/кнопочной панелью.

**deprecated** Использовать через [XRControllerTracker](type-XRControllerTracker.md).

<a id="entry-d4b689f9ead1c9"></a>

### `get_pose(name: StringName) → XRPose`

[xr_positional_tracker.cpp, строка 91](../source/servers/2b79e3ba8fdbd9.html#f6)

Модификаторы `const`

Возвращает текущий объект состояния [XRPose](type-XRPose.md) для привязанной позы `name`.

<a id="entry-5fdb420676b6a8"></a>

### `has_pose(name: StringName) → bool`

[xr_positional_tracker.cpp, строка 87](../source/servers/2b79e3ba8fdbd9.html#f5)

Модификаторы `const`

Возвращает `true`, если трекер доступен и в данный момент отслеживает привязанную позу `name`.

<a id="entry-bcd3cf0632c28f"></a>

### `invalidate_pose(name: StringName) → void`

[xr_positional_tracker.cpp, строка 101](../source/servers/2b79e3ba8fdbd9.html#f7)

Отмечает эту позу как недействительную, мы не очищаем последнее сообщенное состояние, но позволяет пользователям решать, следует ли скрывать трекеры, если мы теряем отслеживание, или просто оставаться в их последнем известном положении.

<a id="entry-bc78ef210d66d4"></a>

### `set_input(name: StringName, value: Variant) → void`

[xr_positional_tracker.cpp, строка 147](../source/servers/2b79e3ba8fdbd9.html#f10)

Изменяет значение указанного входного параметра. Этот метод вызывается реализацией [XRInterface](type-XRInterface.md) и не должен использоваться напрямую.

**deprecated** Использовать через [XRControllerTracker](type-XRControllerTracker.md).

<a id="entry-5c96b2546884a5"></a>

### `set_pose(name: StringName, transform: Transform3D, linear_velocity: Vector3, angular_velocity: Vector3, tracking_confidence: int) → void`

[xr_positional_tracker.cpp, строка 112](../source/servers/2b79e3ba8fdbd9.html#f8)

Аргумент `tracking_confidence` · Перечисление `XRPose.TrackingConfidence`

Задаёт преобразование, линейную и угловую скорость, а также уровень достоверности отслеживания для заданной позы. Этот метод вызывается реализацией [XRInterface](type-XRInterface.md) и не должен использоваться напрямую.

## Свойства

<a id="entry-0ec96991ae4b3c"></a>

### `hand`

Тип `int` · Запись `set_tracker_hand` · Чтение `get_tracker_hand` · Перечисление `XRPositionalTracker.TrackerHand` · По умолчанию `0`

Определяет, к какой руке относится этот трекер.

<a id="entry-320c744c7f07a9"></a>

### `profile`

Тип `String` · Запись `set_tracker_profile` · Чтение `get_tracker_profile` · По умолчанию `""`

Профиль, связанный с этим трекером, зависит от интерфейса, но будет указывать тип отслеживаемого контроллера.

## Сигналы

<a id="entry-1c1b1c8492fa4d"></a>

### `button_pressed(action_name: String)`

Вызывается при нажатии кнопки на этом трекере. Обратите внимание, что многие среды выполнения XR позволяют сопоставлять другие входы с кнопками.

<a id="entry-1ffd095c2eddf7"></a>

### `button_released(action_name: String)`

Издается, когда кнопка на этом трекере отпускается.

<a id="entry-6b0c1bb76fc919"></a>

### `input_float_changed(action_name: String, value: float)`

Выдается, когда триггер или аналогичный вход на этом трекере изменяет значение.

<a id="entry-93d4de65a8391f"></a>

### `input_vector2_changed(action_name: String, vector: Vector2)`

Издается при перемещении джойстика или панели управления на этом трекере.

<a id="entry-4d1e2a36b799c3"></a>

### `pose_changed(pose: XRPose)`

Выдается при изменении состояния позы, отслеживаемой этим трекером.

<a id="entry-068b1a0b024aa9"></a>

### `pose_lost_tracking(pose: XRPose)`

Генерируется, когда поза, отслеживаемая этим трекером, перестает получать обновленные данные отслеживания.

<a id="entry-ddab0922c0468d"></a>

### `profile_changed(role: String)`

Выдается при изменении профиля нашего трекера.

## Константы и перечисления

<a id="entry-f11da54bb373c9"></a>

### `TRACKER_HAND_UNKNOWN`

Значение `0` · Перечисление `TrackerHand`

Рука, в которой находится этот трекер, неизвестна или неприменима.

<a id="entry-9a9233c6b9f6bf"></a>

### `TRACKER_HAND_LEFT`

Значение `1` · Перечисление `TrackerHand`

Этот трекер — левый контроллер.

<a id="entry-60c2e060260125"></a>

### `TRACKER_HAND_RIGHT`

Значение `2` · Перечисление `TrackerHand`

Этот трекер является правым контроллером.

<a id="entry-97e058c3ed01c4"></a>

### `TRACKER_HAND_MAX`

Значение `3` · Перечисление `TrackerHand`

Представляет размер перечисления `TrackerHand`.

## Дополнительные методы в дампе Windows

<a id="entry-e3ad01b3601fc8"></a>

### `get_tracker_profile() → String`

[xr_positional_tracker.cpp, строка 74](../source/servers/2b79e3ba8fdbd9.html#f2)

Возвращает значение свойства `profile`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3cb9ca6467d838"></a>

### `set_tracker_profile(profile: String) → void`

[xr_positional_tracker.cpp, строка 66](../source/servers/2b79e3ba8fdbd9.html#f1)

Записывает значение свойства `profile`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c62d082b8766a"></a>

### `get_tracker_hand() → enum::XRPositionalTracker.TrackerHand`

[xr_positional_tracker.cpp, строка 78](../source/servers/2b79e3ba8fdbd9.html#f3)

Возвращает значение свойства `hand`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85ef10d5c0c709"></a>

### `set_tracker_hand(hand: enum::XRPositionalTracker.TrackerHand) → void`

[xr_positional_tracker.cpp, строка 82](../source/servers/2b79e3ba8fdbd9.html#f4)

Записывает значение свойства `hand`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/xr/xr_positional_tracker.cpp](../source/servers/2b79e3ba8fdbd9.html)

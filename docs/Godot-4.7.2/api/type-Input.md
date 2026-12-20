# Input

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Input.xml)

Синглтон для обработки входных данных.

Синглтон [Input](type-Input.md) обрабатывает нажатия клавиш, кнопки мыши и движение, геймпады и действия ввода. Действия и их события можно задать на вкладке **Input Map** в **Project > Project Settings** или с помощью класса [InputMap](type-InputMap.md).
**Примечание:** Методы [Input](type-Input.md) отражают глобальное состояние ввода и не зависят от `Control.accept_event` или `Viewport.set_input_as_handled`, поскольку эти методы имеют дело только со способом распространения ввода в [SceneTree](type-SceneTree.md).

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Inputs documentation index](../manual/tutorials/inputs/index.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Методы

<a id="entry-c9609af793f106"></a>

### `action_press(action: StringName, strength: float = 1.0) → void`

[input.cpp, строка 1410](../source/core/36bce23b89cedd.html#f81)

Это сымитирует нажатие указанного действия.
Силу можно использовать для небулевых действий, она находится в диапазоне от 0 до 1, представляя интенсивность данного действия.
**Примечание:** Этот метод не вызовет никаких вызовов `Node._input`. Он предназначен для использования с `is_action_pressed` и `is_action_just_pressed`. Если вы хотите симулировать `_input`, используйте вместо этого `parse_input_event`.

<a id="entry-d64ff5c1d2cb70"></a>

### `action_release(action: StringName) → void`

[input.cpp, строка 1428](../source/core/36bce23b89cedd.html#f82)

Если указанное действие уже нажато, это отменит его.

<a id="entry-4c7fca71c6513a"></a>

### `add_joy_mapping(mapping: String, update_existing: bool = false) → void`

[input.cpp, строка 2167](../source/core/36bce23b89cedd.html#f115)

Добавляет новую запись сопоставления (в формате SDL2) в базу данных сопоставления. При желании можно обновить уже подключенные устройства.

<a id="entry-651c3621511c3d"></a>

### `clear_joy_motion_sensors_calibration(device: int) → void`

[input.cpp, строка 1215](../source/core/36bce23b89cedd.html#f59)

Очищает информацию о калибровке датчиков движения указанного геймпада, если таковые имеются и были ли они откалиброваны.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки геймпада в играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-d01b5cdea1f510"></a>

### `flush_buffered_events() → void`

[input.cpp, строка 1568](../source/core/36bce23b89cedd.html#f94)

Отправляет все события ввода, которые находятся в текущем буфере, в игровой цикл. Эти события могли быть буферизованы в результате накопленного ввода (`use_accumulated_input`) или гибкой очистки ввода (`ProjectSettings.input_devices/buffering/agile_event_flushing`).
Движок уже сделает это сам в ключевых точках выполнения (по крайней мере один раз за кадр). Однако это может быть полезно в сложных случаях, когда вам нужен точный контроль над временем обработки событий.

<a id="entry-bb432540b0c794"></a>

### `get_accelerometer() → Vector3`

[input.cpp, строка 765](../source/core/36bce23b89cedd.html#f42)

Модификаторы `const`

Возвращает ускорение в м/с² акселерометрического датчика устройства, если он есть. В противном случае метод возвращает `Vector3.ZERO`.
Обратите внимание, что этот метод возвращает пустой [Vector3](type-Vector3.md) при запуске из редактора, даже если на вашем устройстве есть акселерометр. Вам необходимо экспортировать свой проект на поддерживаемое устройство, чтобы считать значения с акселерометра.
**Примечание:** Этот метод работает только на Android и iOS. На других платформах он всегда возвращает `Vector3.ZERO`.
**Примечание:** Для Android необходимо включить `ProjectSettings.input_devices/sensors/enable_accelerometer`.

<a id="entry-018571ea1dbd2a"></a>

### `get_action_raw_strength(action: StringName, exact_match: bool = false) → float`

[input.cpp, строка 552](../source/core/36bce23b89cedd.html#f28)

Модификаторы `const`

Возвращает значение от 0 до 1, представляющее собой необработанную интенсивность данного действия, игнорируя мертвую зону действия. В большинстве случаев вместо этого следует использовать `get_action_strength`.
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-7ed771757a8fc2"></a>

### `get_action_strength(action: StringName, exact_match: bool = false) → float`

[input.cpp, строка 533](../source/core/36bce23b89cedd.html#f27)

Модификаторы `const`

Возвращает значение от 0 до 1, представляющее интенсивность данного действия. Например, в джойстике, чем дальше ось (аналоговые джойстики или триггеры L2, R2) от мертвой зоны, тем ближе значение будет к 1. Если действие сопоставлено с элементом управления, не имеющим оси, например клавиатурой, возвращаемое значение будет равно 0 или 1.
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-d91182a4fe21ee"></a>

### `get_axis(negative_action: StringName, positive_action: StringName) → float`

[input.cpp, строка 571](../source/core/36bce23b89cedd.html#f29)

Модификаторы `const`

Получите входные данные оси, указав два действия, одно отрицательное и одно положительное.
Это сокращение для записи `Input.get_action_strength("positive_action") - Input.get_action_strength("negative_action")`.

<a id="entry-8c811921ed68f9"></a>

### `get_connected_joypads() → int[]`

[input.cpp, строка 2291](../source/core/36bce23b89cedd.html#f123)

Возвращает массив, содержащий идентификаторы всех подключенных в данный момент джойстиков.
**Примечание:** Порядок подключенных джойстиков не может быть гарантированно сохранен после перезапуска проекта и/или редактора, поскольку Godot не сохраняет порядок подключения джойстиков. Джойстики регистрируются в том порядке, в котором они были обнаружены Godot.

<a id="entry-4c304d71419168"></a>

### `get_current_cursor_shape() → int`

[input.cpp, строка 1505](../source/core/36bce23b89cedd.html#f90)

Модификаторы `const`

Перечисление результата `Input.CursorShape`

Возвращает текущую назначенную форму курсора.

<a id="entry-0373018653fd0a"></a>

### `get_gravity() → Vector3`

[input.cpp, строка 753](../source/core/36bce23b89cedd.html#f41)

Модификаторы `const`

Возвращает силу тяжести (gravity) в м/с² акселерометрического датчика устройства, если он есть. В противном случае метод возвращает `Vector3.ZERO`.
**Примечание:** Этот метод работает только на Android и iOS. На других платформах он всегда возвращает `Vector3.ZERO`.
**Примечание:** Для Android необходимо включить `ProjectSettings.input_devices/sensors/enable_gravity`.

<a id="entry-bfb1fd1bdc0ff3"></a>

### `get_gyroscope() → Vector3`

[input.cpp, строка 789](../source/core/36bce23b89cedd.html#f44)

Модификаторы `const`

Возвращает скорость вращения в рад/с вокруг осей X, Y и Z устройства датчика гироскопа, если устройство имеет таковой. В противном случае метод возвращает `Vector3.ZERO`.
**Примечание:** Этот метод работает только на Android и iOS. На других платформах он всегда возвращает `Vector3.ZERO`.
**Примечание:** Для Android `ProjectSettings.input_devices/sensors/enable_gyroscope` должен быть включен.

<a id="entry-bde3db30f7efc6"></a>

### `get_joy_accelerometer(device: int) → Vector3`

[input.cpp, строка 1087](../source/core/36bce23b89cedd.html#f50)

Модификаторы `const`

Возвращает ускорение, включая силу тяжести, в м/с², измеренное акселерометром джойстика, если джойстик имеет такой датчик и он в данный момент включен. В противном случае метод возвращает `Vector3.ZERO`. См. также `get_joy_gravity` и `set_joy_motion_sensors_enabled`.
Для джойстика, удерживаемого перед вами, возвращаемые оси определяются следующим образом:
+X ... -X: влево ... вправо;
+Y ... -Y: вниз ... вверх;
+Z ... -Z: дальше ... ближе.
Значение гравитации измеряется как вектор длиной `9.8` от центра Земли, что соответствует отрицательному значению Y.
**Примечание:** Эта функция поддерживается только в Windows, Linux и macOS. На iOS считывание данных с акселерометра джойстика не поддерживается из-за ограничений ОС.

**experimental** 

<a id="entry-12fe31b54031fe"></a>

### `get_joy_axis(device: int, axis: int) → float`

[input.cpp, строка 601](../source/core/36bce23b89cedd.html#f31)

Модификаторы `const`

Аргумент `axis` · Перечисление `JoyAxis`

Возвращает текущее значение оси джойстика по индексу `axis`.

<a id="entry-31b7016472c054"></a>

### `get_joy_gravity(device: int) → Vector3`

[input.cpp, строка 1110](../source/core/36bce23b89cedd.html#f51)

Модификаторы `const`

Возвращает значение силы тяжести в м/с², полученное с помощью акселерометра джойстика, если джойстик им оснащен и в данный момент включен. В противном случае метод возвращает `Vector3.ZERO`. См. также `get_joy_accelerometer` и `set_joy_motion_sensors_enabled`.
Для джойстика, удерживаемого перед вами, возвращаемые оси определяются следующим образом:
+X ... -X: влево ... вправо;
+Y ... -Y: вниз ... вверх;
+Z ... -Z: дальше ... ближе.
Значение силы тяжести измеряется как вектор длиной `9.8` от центра Земли, что соответствует отрицательному значению Y.
**Примечание:** Эта функция поддерживается только в Windows, Linux и macOS. На iOS считывание данных с акселерометра джойстика не поддерживается из-за ограничений ОС.

**experimental** 

<a id="entry-9fc7a18a557708"></a>

### `get_joy_guid(device: int) → String`

[input.cpp, строка 2276](../source/core/36bce23b89cedd.html#f120)

Модификаторы `const`

Возвращает GUID устройства, совместимого с SDL, на платформах, использующих переназначение кнопок геймпада, например, `030000004c050000c405000000010000`. Возвращает пустую строку, если устройство не найдено. Godot использует внутренние сопоставления SDL, дополненные сопоставлениями, предоставленными сообществом, для определения имен и сопоставлений геймпадов на основе этого GUID.
В Windows все GUID геймпадов XInput будут переопределены Godot на `__XINPUT_DEVICE__`, поскольку их сопоставления одинаковы.

<a id="entry-ccfef712586f6b"></a>

### `get_joy_gyroscope(device: int) → Vector3`

[input.cpp, строка 1129](../source/core/36bce23b89cedd.html#f52)

Модификаторы `const`

Возвращает скорость вращения в рад/с вокруг осей X, Y и Z датчика гироскопа джойстика, если джойстик имеет датчик и он в данный момент включен. В противном случае метод возвращает `Vector3.ZERO`. См. метод `set_joy_motion_sensors_enabled`.
Вращение положительное и направлено против часовой стрелки.
Для джойстика, удерживаемого перед вами, возвращаемые оси определяются следующим образом:
X: Угловая скорость вокруг оси X (тангаж);
Y: Угловая скорость вокруг оси Y (рыскание);
Z: Угловая скорость вокруг оси Z (крен).
См. `start_joy_motion_sensors_calibration` для примера использования гироскопа джойстика и калибровки гироскопа в ваших играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-92ea17a2728e68"></a>

### `get_joy_info(device: int) → Dictionary`

[input.cpp, строка 2281](../source/core/36bce23b89cedd.html#f121)

Модификаторы `const`

Возвращает словарь с дополнительной информацией об устройстве, специфичной для платформы, например, исходное имя геймпада из ОС или индекс Steam Input.
В Windows, Linux, macOS и iOS словарь содержит следующие поля:
`raw_name`: имя контроллера, как оно было получено из ОС до переименования в базе данных контроллеров.
`vendor_id`: идентификатор производителя USB-устройства.
`product_id`: идентификатор продукта USB-устройства.
`serial_number`: серийный номер устройства. Этот ключ будет отсутствовать, если серийный номер недоступен.
Словарь также может включать следующие поля для выбранных платформ:
`steam_input_index`: индекс геймпада Steam Input (только для Windows, Linux и macOS). Если устройство не является устройством Steam Input, этот ключ будет отсутствовать.
`xinput_index`: Индекс контроллера в системе XInput (только для Windows). Этот ключ будет отсутствовать для устройств, не обрабатываемых XInput.
**Примечание:** Возвращаемый словарь всегда пуст на Android и в веб-версии.

<a id="entry-f781f41bf6adf6"></a>

### `get_joy_motion_sensors_calibration(device: int) → Dictionary`

[input.cpp, строка 1228](../source/core/36bce23b89cedd.html#f60)

Модификаторы `const`

Возвращает информацию о калибровке датчиков движения указанного джойстика в виде [Dictionary](type-Dictionary.md), если таковые имеются и если они были откалиброваны; в противном случае возвращает пустой [Dictionary](type-Dictionary.md).
Словарь содержит следующие поля:
`gyroscope_offset`: среднее смещение значений гироскопа относительно `Vector2.ZERO` в рад/с.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки джойстика в ваших играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-74bf0620d689d3"></a>

### `get_joy_motion_sensors_rate(device: int) → float`

[input.cpp, строка 1173](../source/core/36bce23b89cedd.html#f56)

Модификаторы `const`

Возвращает частоту срабатывания датчика движения геймпада в Гц, если геймпад оснащен датчиками движения и они в данный момент включены. См. также `set_joy_motion_sensors_enabled`.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-d3a1a719104e83"></a>

### `get_joy_name(device: int) → String`

[input.cpp, строка 616](../source/core/36bce23b89cedd.html#f32)

Возвращает имя джойстика по указанному индексу устройства, например, `PS4 Controller`. Godot использует [Базу данных игровых контроллеров SDL2](https://github.com/gabomdq/SDL_GameControllerDB) для определения имен геймпадов.

<a id="entry-d30305c315723d"></a>

### `get_joy_vibration_duration(device: int) → float`

[input.cpp, строка 637](../source/core/36bce23b89cedd.html#f35)

Возвращает длительность текущего эффекта вибрации в секундах.
**Примечание:** Этот метод возвращает то же значение, которое было передано в `start_joy_vibration`, и это значение **не** изменяется после окончания вибрации джойстика, оно сбрасывается только после вызова `stop_joy_vibration`.
Если вы хотите проверить, продолжает ли вибрировать джойстик, используйте вместо этого `is_joy_vibrating`.

<a id="entry-20fdbec35398fd"></a>

### `get_joy_vibration_remaining_duration(device: int) → float`

[input.cpp, строка 645](../source/core/36bce23b89cedd.html#f36)

Возвращает оставшуюся продолжительность текущего вибрационного эффекта в секундах.

**experimental** 

<a id="entry-523c42b955d328"></a>

### `get_joy_vibration_strength(device: int) → Vector2`

[input.cpp, строка 621](../source/core/36bce23b89cedd.html#f33)

Возвращает силу вибрации джойстика: x — сила слабого двигателя, а y — сила сильного двигателя.
**Примечание:** Этот метод возвращает те же значения, которые были переданы в `start_joy_vibration`, и эти значения **не** изменяются, когда вибрация джойстика заканчивается, они сбрасываются только после вызова `stop_joy_vibration`.
Если вы хотите проверить, продолжает ли вибрировать джойстик, используйте вместо этого `is_joy_vibrating`.

<a id="entry-e1cd3757e5c115"></a>

### `get_last_mouse_screen_velocity() → Vector2`

[input.cpp, строка 1372](../source/core/36bce23b89cedd.html#f77)

Возвращает последнюю скорость мыши в координатах экрана. Чтобы обеспечить точную и свободную от дрожания скорость, скорость мыши вычисляется только каждые 0,1 с. Поэтому скорость мыши будет отставать от движений мыши.

<a id="entry-e47498ee937fdb"></a>

### `get_last_mouse_velocity() → Vector2`

[input.cpp, строка 1367](../source/core/36bce23b89cedd.html#f76)

Возвращает последнюю скорость мыши. Чтобы обеспечить точную и свободную от дрожания скорость, скорость мыши вычисляется только каждые 0,1 с. Поэтому скорость мыши будет отставать от движений мыши.

<a id="entry-f27ab28b33935f"></a>

### `get_magnetometer() → Vector3`

[input.cpp, строка 777](../source/core/36bce23b89cedd.html#f43)

Модификаторы `const`

Возвращает напряженность магнитного поля в микротеслах для всех осей датчика магнитометра устройства, если он есть. В противном случае метод возвращает `Vector3.ZERO`.
**Примечание:** Этот метод работает только на Android и iOS. На других платформах он всегда возвращает `Vector3.ZERO`.
**Примечание:** Для Android необходимо включить `ProjectSettings.input_devices/sensors/enable_magnetometer`.

<a id="entry-7adb6c9d01e478"></a>

### `get_mouse_button_mask() → int`

[input.cpp, строка 1377](../source/core/36bce23b89cedd.html#f78)

Модификаторы `const`

Перечисление результата `MouseButtonMask`

Возвращает кнопки мыши как битовую маску. Если одновременно нажато несколько кнопок мыши, биты суммируются. Эквивалентно `DisplayServer.mouse_get_button_state`.

<a id="entry-4132300e3a1aaa"></a>

### `get_vector(negative_x: StringName, positive_x: StringName, negative_y: StringName, positive_y: StringName, deadzone: float = -1.0) → Vector2`

[input.cpp, строка 575](../source/core/36bce23b89cedd.html#f30)

Модификаторы `const`

Получает входной вектор, указывая четыре действия для положительных и отрицательных осей X и Y.
Этот метод полезен при получении векторного ввода, например, с джойстика, навигационной панели, стрелок или WASD. Длина вектора ограничена 1, и он имеет круговую мертвую зону, что полезно для использования векторного ввода в качестве движения.
По умолчанию мертвая зона автоматически рассчитывается из среднего значения мертвых зон действий. Однако вы можете переопределить мертвую зону, чтобы она была любой, которую вы хотите (в диапазоне от 0 до 1).

<a id="entry-80b6a7789a0aaf"></a>

### `has_joy_light(device: int) → bool`

[input.cpp, строка 1082](../source/core/36bce23b89cedd.html#f49)

Модификаторы `const`

Возвращает `true`, если геймпад имеет светодиодную подсветку, которая может менять цвет и/или яркость. См. также `set_joy_light`.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

<a id="entry-2d9d1d49051f1c"></a>

### `has_joy_motion_sensors(device: int) → bool`

[input.cpp, строка 1168](../source/core/36bce23b89cedd.html#f55)

Модификаторы `const`

Возвращает `true`, если геймпад оснащен датчиками движения (акселерометром и гироскопом).
**Примечание:** На iOS считывание данных с акселерометра геймпада не поддерживается из-за ограничений операционной системы.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-f0a267a9235f14"></a>

### `has_joy_vibration(device: int) → bool`

[input.cpp, строка 666](../source/core/36bce23b89cedd.html#f38)

Модификаторы `const`

Возвращает `true`, если геймпад поддерживает вибрацию. См. также `start_joy_vibration`.
**Примечание:** Для macOS вибрация поддерживается только в macOS 11 и более поздних версиях. При подключении через USB вибрация поддерживается только для контроллеров основных производителей (кроме контроллеров Xbox One и Xbox Series X/S) из-за ограничений macOS.

<a id="entry-4fa8a36f79b6ab"></a>

### `is_action_just_pressed(action: StringName, exact_match: bool = false) → bool`

[input.cpp, строка 419](../source/core/36bce23b89cedd.html#f23)

Модификаторы `const`

Возвращает `true`, когда пользователь *начал* нажатие кнопки действия в текущем кадре или тике физики. Возвращает `true` только в том кадре или тике, когда пользователь нажал кнопку.
Это полезно для кода, который должен выполняться только один раз при нажатии кнопки действия, а не каждый кадр, пока она нажата.
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
**Примечание:** Возврат `true` не означает, что действие *всё ещё* нажато. Действие можно быстро нажать и отпустить, и `true` всё равно будет возвращён, чтобы не пропустить ввод.
**Примечание:** Из-за эффекта фантомного нажатия клавиатуры, `is_action_just_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Подробнее см. в разделе [Примеры ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.
**Примечание:** При обработке ввода (например, `Node._input`) используйте `InputEvent.is_action_pressed` для запроса состояния действия текущего события. См. также `is_action_just_pressed_by_event`.

<a id="entry-4290893e2d4ee6"></a>

### `is_action_just_pressed_by_event(action: StringName, event: InputEvent, exact_match: bool = false) → bool`

[input.cpp, строка 445](../source/core/36bce23b89cedd.html#f24)

Модификаторы `const`

Возвращает `true`, когда пользователь *начал* нажатие кнопки действия в текущем кадре или такте физики, и первым событием, вызвавшим нажатие кнопки действия в текущем кадре/такте физики, было `event`. Возвращает `true` только в том кадре или такте, когда пользователь нажал кнопку.
Это полезно для кода, который должен выполняться только один раз при нажатии кнопки действия, и действие обрабатывается во время обработки ввода (например, `Node._input`).
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
**Примечание:** Возврат `true` не означает, что действие *всё ещё* нажато. Действие можно быстро нажать и отпустить, и при этом `true` всё равно будет возвращён, чтобы не пропустить ввод.
**Примечание:** Из-за эффекта фантомного нажатия клавиатуры `is_action_just_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Подробнее см. [Примеры ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.

<a id="entry-5aaeee3e9f3221"></a>

### `is_action_just_released(action: StringName, exact_match: bool = false) → bool`

[input.cpp, строка 476](../source/core/36bce23b89cedd.html#f25)

Модификаторы `const`

Возвращает `true`, когда пользователь *прекращает* нажатие на событие действия в текущем кадре или такте физики. Возвращает `true` только в том кадре или такте, когда пользователь отпускает кнопку.
**Примечание:** Возвращение `true` не означает, что действие *ещё* не нажато. Действие можно быстро отпустить и снова нажать, и `true` всё равно будет возвращено, чтобы не пропустить ввод.
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
**Примечание:** Во время обработки входных данных (например, `Node._input`) используйте `InputEvent.is_action_released` для запроса состояния действия текущего события. См. также `is_action_just_released_by_event`.

<a id="entry-5bb3b725fa283d"></a>

### `is_action_just_released_by_event(action: StringName, event: InputEvent, exact_match: bool = false) → bool`

[input.cpp, строка 502](../source/core/36bce23b89cedd.html#f26)

Модификаторы `const`

Возвращает `true`, когда пользователь *прекращает* нажатие кнопки действия в текущем кадре или такте физики, и первым событием, вызвавшим отпускание кнопки в текущем кадре/такте физики, было `event`. Возвращает `true` только в том кадре или такте, когда пользователь отпускает кнопку.
Это полезно, когда действие обрабатывается во время обработки ввода (например, `Node._input`).
**Примечание:** Возврат `true` не означает, что действие *ещё* не нажато. Действие можно быстро отпустить и снова нажать, и `true` всё равно будет возвращён, чтобы не пропустить ввод. 
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-b57a9cf9b4f231"></a>

### `is_action_pressed(action: StringName, exact_match: bool = false) → bool`

[input.cpp, строка 404](../source/core/36bce23b89cedd.html#f22)

Модификаторы `const`

Возвращает `true`, если вы нажимаете событие действия.
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
**Примечание:** Из-за эффекта фантомного нажатия клавиатуры `is_action_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Для получения дополнительной информации см. [Примеры ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.

<a id="entry-fb8463c807cdf1"></a>

### `is_anything_pressed() → bool`

[input.cpp, строка 312](../source/core/36bce23b89cedd.html#f12)

Модификаторы `const`

Возвращает `true`, если нажато какое-либо действие, клавиша, кнопка джойстика или кнопка мыши. Это также вернет `true`, если какое-либо действие имитируется через код путем вызова `action_press`.

<a id="entry-709b0438acdb86"></a>

### `is_joy_button_pressed(device: int, button: int) → bool`

[input.cpp, строка 394](../source/core/36bce23b89cedd.html#f21)

Модификаторы `const` · keywords `is_gamepad_button_pressed, is_controller_button_pressed`

Аргумент `button` · Перечисление `JoyButton`

Возвращает `true`, если вы нажимаете кнопку джойстика по индексу `button`.
**Примечание:** Если вы хотите проверить, была ли только что нажата кнопка джойстика, используйте систему действий ввода Godot с помощью `is_action_just_pressed` или используйте метод `Node._input` следующим образом:



```gdscript
func _input(event):
	if event is InputEventJoypadButton and event.is_pressed() and event.button_index == JOY_BUTTON_A:
		pass # Ваш код здесь.
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventJoypadButton eventButton && eventButton.Pressed && eventButton.ButtonIndex == JoyButton.A)
	{
		// Ваш код здесь.
	}
}
```

<a id="entry-bdab0af37386b3"></a>

### `is_joy_known(device: int) → bool`

[input.cpp, строка 2272](../source/core/36bce23b89cedd.html#f119)

keywords `is_gamepad_known, is_controller_known`

Возвращает `true`, если система знает указанное устройство. Это означает, что она устанавливает все индексы кнопок и осей. Неизвестные джойстики не должны соответствовать этим константам, но вы все равно можете извлекать из них события.

<a id="entry-ac47187609dccd"></a>

### `is_joy_motion_sensors_calibrated(device: int) → bool`

[input.cpp, строка 1273](../source/core/36bce23b89cedd.html#f63)

Модификаторы `const`

Возвращает `true`, если датчики движения геймпада откалиброваны.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки геймпада в играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-dabf799f0d5327"></a>

### `is_joy_motion_sensors_calibrating(device: int) → bool`

[input.cpp, строка 1264](../source/core/36bce23b89cedd.html#f62)

Модификаторы `const`

Возвращает `true`, если датчики движения геймпада в данный момент калибруются.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки геймпада в ваших играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-513488b7d85e59"></a>

### `is_joy_motion_sensors_enabled(device: int) → bool`

[input.cpp, строка 1162](../source/core/36bce23b89cedd.html#f54)

Модификаторы `const`

Возвращает `true`, если запрошенный геймпад имеет датчики движения (акселерометр и гироскоп) и они в данный момент включены. См. также `set_joy_motion_sensors_enabled` и `has_joy_motion_sensors`.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки геймпада в ваших играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-a7db62fef89edc"></a>

### `is_joy_vibrating(device: int) → bool`

[input.cpp, строка 662](../source/core/36bce23b89cedd.html#f37)

Возвращает `true`, если джойстик продолжает вибрировать после вызова `start_joy_vibration`.
В отличие от `get_joy_vibration_strength` и `get_joy_vibration_duration`, этот метод возвращает `false` после того, как вибрация джойстика прекращается.

**experimental** 

<a id="entry-ef7215874cd959"></a>

### `is_key_label_pressed(keycode: int) → bool`

[input.cpp, строка 362](../source/core/36bce23b89cedd.html#f16)

Модификаторы `const`

Аргумент `keycode` · Перечисление `Key`

Возвращает `true`, если вы нажимаете клавишу с напечатанным на ней `keycode`. Вы можете передать константу `Key` или любой код символа Unicode.
**Примечание:** Если вы хотите проверить, была ли только что нажата клавиша, используя её метку, используйте систему действий ввода Godot с помощью `is_action_just_pressed` или используйте метод `Node._input` следующим образом:



```gdscript
func _input(event):
	if event is InputEventKey and not event.is_echo() and event.is_pressed() and event.key_label == KEY_SPACE:
		pass # Ваш код здесь.
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventKey eventKey && !eventKey.IsEcho() && eventKey.Pressed && eventKey.KeyLabel == Key.Space)
	{
		// Ваш код здесь.
	}
}
```

<a id="entry-7faf960b4923c8"></a>

### `is_key_pressed(keycode: int) → bool`

[input.cpp, строка 342](../source/core/36bce23b89cedd.html#f14)

Модификаторы `const`

Аргумент `keycode` · Перечисление `Key`

Возвращает `true`, если вы нажимаете латинскую клавишу в текущей раскладке клавиатуры. Вы можете передать константу `Key`.
`is_key_pressed` рекомендуется использовать вместо `is_physical_key_pressed` только в приложениях, не связанных с играми. Это гарантирует, что сочетания клавиш будут работать должным образом в зависимости от раскладки клавиатуры пользователя, поскольку сочетания клавиш обычно зависят от раскладки клавиатуры в приложениях, не связанных с играми. В случае сомнений используйте `is_physical_key_pressed`.
**Примечание:** Из-за эффекта «фантомных нажатий» клавиш `is_key_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Дополнительную информацию см. в [примерах ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.
**Примечание:** Если вы хотите проверить, была ли нажата клавиша, используя ее код, воспользуйтесь системой действий ввода Godot с помощью метода `is_action_just_pressed` или используйте метод `Node._input` следующим образом:



```gdscript
func _input(event):
	if event is InputEventKey and not event.is_echo() and event.is_pressed() and event.keycode == KEY_SPACE:
		pass # Ваш код здесь.
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventKey eventKey && !eventKey.IsEcho() && eventKey.Pressed && eventKey.Keycode == Key.Space)
	{
		// Ваш код здесь.
	}
}
```

<a id="entry-dad79d766d0fc0"></a>

### `is_mouse_button_pressed(button: int) → bool`

[input.cpp, строка 372](../source/core/36bce23b89cedd.html#f17)

Модификаторы `const`

Аргумент `button` · Перечисление `MouseButton`

Возвращает `true`, если вы нажимаете кнопку мыши, указанную в `MouseButton`.
**Примечание:** Если вы хотите проверить, была ли только что нажата кнопка мыши, используйте систему действий ввода Godot с помощью `is_action_just_pressed` или используйте метод `Node._input` следующим образом:



```gdscript
func _input(event):
	if event is InputEventMouseButton and event.is_pressed() and event.button_index == MOUSE_BUTTON_LEFT:
		pass # Здесь ваш код.
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventMouseButton eventMouseButton && eventMouseButton.Pressed && eventMouseButton.ButtonIndex == MouseButton.Left)
	{
		// Здесь ваш код.
	}
}
```

<a id="entry-c58e3a4004c092"></a>

### `is_physical_key_pressed(keycode: int) → bool`

[input.cpp, строка 352](../source/core/36bce23b89cedd.html#f15)

Модификаторы `const`

Аргумент `keycode` · Перечисление `Key`

Возвращает `true`, если вы нажимаете клавишу в физическом положении на 101/102-клавишной американской QWERTY-клавиатуре. Вы можете передать константу `Key`.
Метод `is_physical_key_pressed` рекомендуется использовать вместо `is_key_pressed` для действий в игре, так как он обеспечит работу раскладок `W`/`A`/`S`/`D` независимо от раскладки клавиатуры пользователя. `is_physical_key_pressed` также гарантирует работу цифровых клавиш верхнего ряда на любой раскладке клавиатуры. В случае сомнений используйте `is_physical_key_pressed`.
**Примечание:** Из-за эффекта "фантомного нажатия клавиши" метод `is_physical_key_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Дополнительную информацию см. в [Примерах ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.
**Примечание:** Если вы хотите проверить, была ли только что нажата клавиша, используя ее физический код, используйте систему действий ввода Godot с методом `is_action_just_pressed` или используйте метод `Node._input` следующим образом:



```gdscript
func _input(event):
	if event is InputEventKey and not event.is_echo() and event.is_pressed() and event.physical_keycode == KEY_SPACE:
		pass # Ваш код здесь.
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventKey eventKey && !eventKey.IsEcho() && eventKey.Pressed && eventKey.PhysicalKeycode == Key.Space)
	{
		// Ваш код здесь.
	}
}
```

<a id="entry-60dfaf94b2ac04"></a>

### `parse_input_event(event: InputEvent) → void`

[input.cpp, строка 1519](../source/core/36bce23b89cedd.html#f92)

Подает [InputEvent](type-InputEvent.md) в игру. Может использоваться для искусственного запуска событий ввода из кода. Также генерирует вызовы `Node._input`.



```gdscript
var cancel_event = InputEventAction.new()
cancel_event.action = "ui_cancel"
cancel_event.pressed = true
Input.parse_input_event(cancel_event)
```




```csharp
var cancelEvent = new InputEventAction();
cancelEvent.Action = "ui_cancel";
cancelEvent.Pressed = true;
Input.ParseInputEvent(cancelEvent);
```



**Примечание:** Вызов этой функции не влияет на операционную систему. Так, например, отправка [InputEventMouseMotion](type-InputEventMouseMotion.md) не переместит курсор мыши ОС в указанную позицию (используйте вместо этого `warp_mouse`), а отправка `Alt/Cmd + Tab` в качестве [InputEventKey](type-InputEventKey.md) не будет переключать между активными окнами.

<a id="entry-b66dfa5582d9d5"></a>

### `remove_joy_mapping(guid: String) → void`

[input.cpp, строка 2180](../source/core/36bce23b89cedd.html#f116)

Удаляет все сопоставления из внутренней базы данных, которые соответствуют данному GUID. Все подключенные в данный момент джойпады, которые используют этот GUID, станут не сопоставленными.
На Android Godot будет сопоставлен с внутренним резервным сопоставлением.

<a id="entry-0f3e98e50c14e8"></a>

### `set_accelerometer(value: Vector3) → void`

[input.cpp, строка 1341](../source/core/36bce23b89cedd.html#f71)

Устанавливает значение ускорения акселерометрического датчика. Может использоваться для отладки на устройствах без аппаратного датчика, например, в редакторе на ПК.
**Примечание:** Это значение может быть немедленно перезаписано значением аппаратного датчика на Android и iOS.

<a id="entry-d3170d1dffd829"></a>

### `set_custom_mouse_cursor(image: Resource, shape: int = 0, hotspot: Vector2 = Vector2(0, 0)) → void`

[input.cpp, строка 1509](../source/core/36bce23b89cedd.html#f91)

Аргумент `shape` · Перечисление `Input.CursorShape`

Устанавливает пользовательское изображение курсора мыши, которое отображается только внутри игрового окна для заданной мыши `shape`. Также можно указать горячую точку. Передача `null` в параметр image сбрасывает его до системного курсора.
`image` может быть либо [Texture2D](type-Texture2D.md), либо [Image](type-Image.md), а его размер должен быть меньше или равен 256×256. Чтобы избежать проблем с рендерингом, рекомендуются размеры меньше или равны 128×128.
`hotspot` должен быть в пределах размера `image`.
**Примечание:** [AnimatedTexture](type-AnimatedTexture.md) не поддерживаются в качестве пользовательских курсоров мыши. При использовании [AnimatedTexture](type-AnimatedTexture.md) будет отображаться только первый кадр.
**Примечание:** Рекомендуются режимы сжатия **Lossless**, **Lossy** или **Uncompressed**. Режим сжатия **Video RAM** может использоваться, но он будет распакован на ЦП, что означает замедление времени загрузки и отсутствие экономии памяти по сравнению с режимами без потерь.
**Примечание:** На веб-платформе максимально допустимый размер изображения курсора составляет 128×128. Изображения курсора размером более 32×32 также будут отображаться только в том случае, если изображение курсора мыши полностью расположено на странице по [соображениям безопасности](https://chromestatus.com/feature/5825971391299584).

<a id="entry-cf4f4485739158"></a>

### `set_default_cursor_shape(shape: int = 0) → void`

[input.cpp, строка 1489](../source/core/36bce23b89cedd.html#f89)

Аргумент `shape` · Перечисление `Input.CursorShape`

Устанавливает форму курсора по умолчанию для использования в области просмотра вместо `CURSOR_ARROW`.
**Примечание:** Если вы хотите изменить форму курсора по умолчанию для узлов [Control](type-Control.md), используйте вместо этого `Control.mouse_default_cursor_shape`.
**Примечание:** Этот метод генерирует [InputEventMouseMotion](type-InputEventMouseMotion.md) для немедленного обновления курсора.

<a id="entry-7d049194b9c0a6"></a>

### `set_gravity(value: Vector3) → void`

[input.cpp, строка 1335](../source/core/36bce23b89cedd.html#f70)

Устанавливает значение силы тяжести (gravity) акселерометрического датчика. Может использоваться для отладки на устройствах без аппаратного датчика, например, в редакторе на ПК.
**Примечание:** Это значение может быть немедленно перезаписано значением аппаратного датчика на Android и iOS.

<a id="entry-4dfe463981850c"></a>

### `set_gyroscope(value: Vector3) → void`

[input.cpp, строка 1353](../source/core/36bce23b89cedd.html#f73)

Устанавливает значение скорости вращения датчика гироскопа. Может использоваться для отладки на устройствах без аппаратного датчика, например в редакторе на ПК.
**Примечание:** Это значение может быть немедленно перезаписано значением аппаратного датчика на Android и iOS.

<a id="entry-dc7cf304f0d091"></a>

### `set_joy_light(device: int, color: Color) → void`

[input.cpp, строка 1067](../source/core/36bce23b89cedd.html#f48)

Устанавливает цвет светодиода джойстика (если он есть). См. также `has_joy_light`.
**Примечание:** Получить цвет подсветки джойстика невозможно. Если вам необходимо знать назначенный цвет, сохраните его отдельно.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

<a id="entry-1602b9d099c5e6"></a>

### `set_joy_motion_sensors_calibration(device: int, calibration_info: Dictionary) → void`

[input.cpp, строка 1248](../source/core/36bce23b89cedd.html#f61)

Задает информацию о калибровке указанного джойстика. См. также `get_joy_motion_sensors_calibration`.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки джойстика в играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-b872c6e6a443ab"></a>

### `set_joy_motion_sensors_enabled(device: int, enable: bool) → void`

[input.cpp, строка 1148](../source/core/36bce23b89cedd.html#f53)

Включает или отключает датчики движения (акселерометр и гироскоп), если они доступны, на указанном джойстике.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки джойстика в играх.
Рекомендуется отключать датчики движения, когда они больше не используются, так как в противном случае это может быстрее разрядить батарею контроллера.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-8642b73628d3a9"></a>

### `set_magnetometer(value: Vector3) → void`

[input.cpp, строка 1347](../source/core/36bce23b89cedd.html#f72)

Устанавливает значение магнитного поля датчика магнитометра. Может использоваться для отладки на устройствах без аппаратного датчика, например в редакторе на ПК.
**Примечание:** Это значение может быть немедленно перезаписано значением аппаратного датчика на Android и iOS.

<a id="entry-b25b20d10b2c19"></a>

### `should_ignore_device(vendor_id: int, product_id: int) → bool`

[input.cpp, строка 2286](../source/core/36bce23b89cedd.html#f122)

Модификаторы `const`

Запрашивает, следует ли игнорировать устройство ввода или нет. Устройства можно игнорировать, установив переменную среды `SDL_GAMECONTROLLER_IGNORE_DEVICES`. Прочтите [документацию SDL](https://wiki.libsdl.org/SDL2) для получения дополнительной информации.
**Примечание:** Некоторые сторонние инструменты могут вносить свой вклад в список игнорируемых устройств. Например, *SteamInput* создает виртуальные устройства из физических устройств для целей переназначения. Чтобы избежать обработки одного и того же устройства ввода дважды, исходное устройство добавляется в список игнорируемых.

<a id="entry-b2f7ca9f2f2eec"></a>

### `start_joy_motion_sensors_calibration(device: int) → void`

[input.cpp, строка 1182](../source/core/36bce23b89cedd.html#f57)

Запускает процесс калибровки гироскопа указанного геймпада, если он есть.
После правильной калибровки гироскопа геймпада (например, когда он неподвижно лежит на столе без вращения) `get_joy_gyroscope` будет возвращать значения, близкие или равные `Vector3.ZERO`, когда геймпад не вращается.
Вот пример использования гироскопа геймпада и его калибровки в ваших играх:



```gdscript
const GYRO_SENSITIVITY = 10.0

func _ready():
	# В этом примере мы используем только первый подключенный геймпад (id 0).
	if 0 not in Input.get_connected_joypads():
		return

	if not Input.has_joy_motion_sensors(0):
		return

	# Перед использованием датчиков движения их необходимо включить.
	Input.set_joy_motion_sensors_enabled(0, true)

	# (Сообщите пользователям, что им нужно положить геймпады на ровную поверхность и дождаться подтверждения.)

	# Запуск процесса калибровки.
	calibrate_motion()

func _process(delta):
	# Перемещаем объект, только если датчики движения геймпада откалиброваны.
	if Input.is_joy_motion_sensors_calibrated(0):
		move_object(delta)

func calibrate_motion():
	Input.start_joy_motion_sensors_calibration(0)

	# Ждём некоторое время.
	await get_tree().create_timer(1.0).timeout

	Input.stop_joy_motion_sensors_calibration(0)
	# Геймпад теперь откалиброван.

func move_object(delta):
	var node: Node3D = ... # Поместите сюда ваш узел.

	var gyro := Input.get_joy_gyroscope(0)
	node.rotation.x -= -gyro.y * GYRO_SENSITIVITY * delta # Здесь используется вращение вокруг оси Y (рыскание).
	node.rotation.y += -gyro.x * GYRO_SENSITIVITY * delta # Здесь используется вращение вокруг оси X (тангаж).
```




```csharp
private const float GyroSensitivity = 10.0;

public override void _Ready()
{
	// В этом примере мы используем только первый подключенный геймпад (id 0).
	if (!Input.GetConnectedJoypads().Contains(0))
	{
		return;
	}

	if (!Input.HasJoyMotionSensors(0))
	{
		return;
	}

	// Перед использованием акселерометра и гироскопа их необходимо включить.
	Input.SetJoyMotionSensorsEnabled(0, true);

	// (Сообщите пользователям, что им нужно положить геймпады на ровную поверхность и дождаться подтверждения.)

	// Запуск процесса калибровки.
	CalibrateMotion();
}

public override void _Process(double delta)
{
	// Перемещаем объект, только если датчики движения геймпада откалиброваны.
	if (Input.IsJoyMotionSensorsCalibrated(0))
	{
		MoveObject(delta);
	}
}

private async Task CalibrateMotion()
{
	Input.StartJoyMotionSensorsCalibration(0);

	// Ждём некоторое время.
	await ToSignal(GetTree().CreateTimer(1.0), SceneTreeTimer.SignalName.Timeout);

	Input.StopJoyMotionSensorsCalibration(0);
	// Геймпад теперь откалиброван.
}

private void MoveObject(double delta)
{
	Node3D node = ... ; // Поместите сюда ваш объект.
	Vector3 gyro = Input.GetJoyGyroscope(0);
	Vector3 rotation = node.Rotation;
	rotation.X -= -gyro.Y * GyroSensitivity * (float)delta; // Здесь используется вращение вокруг оси Y (рыскание).
	rotation.Y += -gyro.X * GyroSensitivity * (float)delta; // Здесь используется вращение вокруг оси X (тангаж).
	node.Rotation = rotation;
}
```



**Примечание:** Акселерометр обычно не требует калибровки.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-e178ff97d3f1cd"></a>

### `start_joy_vibration(device: int, weak_magnitude: float, strong_magnitude: float, duration: float = 0) → void`

[input.cpp, строка 1292](../source/core/36bce23b89cedd.html#f65)

Запускает вибрацию джойстика. См. также `has_joy_vibration` и `is_joy_vibrating`.
Джойстики обычно оснащены двумя вибромоторами: мощным и слабым.
`weak_magnitude` — мощность слабого мотора (от `0.0` до `1.0`).
`strong_magnitude` — мощность мощного мотора (от `0.0` до `1.0`).
`duration` — длительность эффекта в секундах (длительность `0.0` означает, что вибрация будет воспроизводиться как можно дольше, примерно 65 секунд).
Вибрацию можно остановить раньше, вызвав `stop_joy_vibration`.
См. также `get_joy_vibration_strength` и `get_joy_vibration_duration`.
**Примечание:** Для macOS вибрация поддерживается только в macOS 11 и более поздних версиях. При подключении через USB, вибрация поддерживается только для контроллеров основных производителей (кроме контроллеров Xbox One и Xbox Series X/S) из-за ограничений macOS.

<a id="entry-e064204660f21e"></a>

### `stop_joy_motion_sensors_calibration(device: int) → void`

[input.cpp, строка 1199](../source/core/36bce23b89cedd.html#f58)

Останавливает процесс калибровки датчиков движения указанного геймпада.
См. `start_joy_motion_sensors_calibration` для примера использования датчиков движения и калибровки геймпада в играх.
**Примечание:** Эта функция поддерживается только в Windows, Linux, macOS и iOS.

**experimental** 

<a id="entry-48c7a597ef3cf4"></a>

### `stop_joy_vibration(device: int) → void`

[input.cpp, строка 1310](../source/core/36bce23b89cedd.html#f66)

Останавливает вибрацию джойстика, запущенную с помощью `start_joy_vibration`.

<a id="entry-51943e563a2ce2"></a>

### `vibrate_handheld(duration_ms: int = 500, amplitude: float = -1.0) → void`

[input.cpp, строка 1320](../source/core/36bce23b89cedd.html#f67)

Вибрировать портативное устройство в течение указанного времени в миллисекундах.
`amplitude` — это сила вибрации, значение которой находится в диапазоне от `0.0` до `1.0`. Если установлено значение `-1.0`, используется сила вибрации устройства по умолчанию.
**Примечание:** Этот метод реализован на Android, iOS и Web. Он не оказывает влияния на другие платформы.
**Примечание:** Для Android метод `vibrate_handheld` требует включения разрешения `VIBRATE` в настройках экспорта. В противном случае метод `vibrate_handheld` не будет иметь никакого эффекта.
**Примечание:** Для iOS указание длительности поддерживается только в iOS 13 и более поздних версиях.
**Примечание:** Для Web амплитуду изменить нельзя.
**Примечание:** Некоторые веб-браузеры, такие как Safari и Firefox для Android, не поддерживают `vibrate_handheld`.
**Примечание:** Настройки устройства, такие как включение/выключение вибрации, режим «не беспокоить» или включение/выключение определенной тактильной обратной связи, могут препятствовать работе `vibrate_handheld`.

<a id="entry-08dd02fc676650"></a>

### `warp_mouse(position: Vector2) → void`

[input.cpp, строка 1381](../source/core/36bce23b89cedd.html#f79)

Устанавливает положение мыши на указанный вектор, указанный в пикселях и относительно начала координат в верхнем левом углу текущего окна игры диспетчера окон.
Положение мыши обрезается до границ разрешения экрана или до границ окна игры, если `MouseMode` установлен на `MOUSE_MODE_CONFINED` или `MOUSE_MODE_CONFINED_HIDDEN`.
**Примечание:** `warp_mouse` поддерживается только в Windows, macOS и Linux. Он не действует на Android, iOS и Web.

## Свойства

<a id="entry-274d5665ef8ce2"></a>

### `emulate_mouse_from_touch`

Тип `bool` · Запись `set_emulate_mouse_from_touch` · Чтение `is_emulating_mouse_from_touch`

Если `true`, отправляет события ввода мыши при нажатии или пролистывании на сенсорном экране. См. также `ProjectSettings.input_devices/pointing/emulate_mouse_from_touch`.

<a id="entry-f81c1a094af4fa"></a>

### `emulate_touch_from_mouse`

Тип `bool` · Запись `set_emulate_touch_from_mouse` · Чтение `is_emulating_touch_from_mouse`

Если `true`, отправляет события сенсорного ввода при щелчке или перетаскивании мыши. См. также `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse`.

<a id="entry-5980da2d26e831"></a>

### `ignore_joypad_on_unfocused_application`

Тип `bool` · Запись `set_ignore_joypad_on_unfocused_application` · Чтение `is_ignoring_joypad_on_unfocused_application`

Если `true`, ввод с геймпада (включая датчики движения) и изменения светодиодной индикации будут игнорироваться, а вибрация геймпада будет прекращена, когда приложение не находится в фокусе.

<a id="entry-20980ba59c3ca2"></a>

### `mouse_mode`

Тип `int` · Запись `set_mouse_mode` · Чтение `get_mouse_mode` · Перечисление `Input.MouseMode`

Управляет режимом мыши.

<a id="entry-0c6c58aaaa8836"></a>

### `use_accumulated_input`

Тип `bool` · Запись `set_use_accumulated_input` · Чтение `is_using_accumulated_input`

Если `true`, накапливаются похожие события ввода, отправленные операционной системой. Когда накопление ввода включено, все события ввода, сгенерированные во время кадра, будут объединены и отправлены, когда кадр завершит рендеринг. Таким образом, это ограничивает количество вызовов методов ввода в секунду до FPS рендеринга.
Накопление ввода можно отключить, чтобы получить немного более точный/реактивный ввод за счет увеличения загрузки ЦП. В приложениях, где требуется рисовать линии от руки, накопление ввода обычно следует отключать, пока пользователь рисует линию, чтобы получить результаты, которые точно соответствуют фактическому вводу.
**Примечание:** Накопление ввода *включено* по умолчанию.

## Сигналы

<a id="entry-0ff8d2aa9b3147"></a>

### `joy_connection_changed(device: int, connected: bool)`

[input.cpp, строка 683](../source/core/36bce23b89cedd.html#f40)

Издается при подключении или отключении джойстика.

## Константы и перечисления

<a id="entry-75b61615b3cc4e"></a>

### `MOUSE_MODE_VISIBLE`

Значение `0` · Перечисление `MouseMode`

Делает курсор мыши видимым, если он скрыт.

<a id="entry-73026cbb7cb0f9"></a>

### `MOUSE_MODE_HIDDEN`

Значение `1` · Перечисление `MouseMode`

Делает курсор мыши скрытым, если он виден.

<a id="entry-a3397364dbb063"></a>

### `MOUSE_MODE_CAPTURED`

Значение `2` · Перечисление `MouseMode`

Захватывает мышь. Мышь будет скрыта, а ее положение зафиксировано в центре окна менеджера окон.
**Примечание:** Если вы хотите обрабатывать движение мыши в этом режиме, вам нужно использовать `InputEventMouseMotion.relative`.

<a id="entry-8f59f21c0b7714"></a>

### `MOUSE_MODE_CONFINED`

Значение `3` · Перечисление `MouseMode`

Ограничивает курсор мыши окном игры и делает его видимым.

<a id="entry-b5fe44f20f06bc"></a>

### `MOUSE_MODE_CONFINED_HIDDEN`

Значение `4` · Перечисление `MouseMode`

Ограничивает курсор мыши окном игры и делает его скрытым.

<a id="entry-671f2c520f8199"></a>

### `MOUSE_MODE_MAX`

Значение `5` · Перечисление `MouseMode`

Максимальное значение `MouseMode`.

<a id="entry-62cee24ca3b15b"></a>

### `CURSOR_ARROW`

Значение `0` · Перечисление `CursorShape`

Курсор-стрелка. Стандартный, указывающий курсор по умолчанию.

<a id="entry-8a6938ad659011"></a>

### `CURSOR_IBEAM`

Значение `1` · Перечисление `CursorShape`

Курсор в виде I-образной линии. Обычно используется для указания того, где появится текстовый курсор при щелчке мыши.

<a id="entry-6ad2da280f1e0b"></a>

### `CURSOR_POINTING_HAND`

Значение `2` · Перечисление `CursorShape`

Курсор в виде указывающей руки. Обычно используется для обозначения того, что указатель находится над ссылкой или другим интерактивным элементом.

<a id="entry-429292f1c5e7e1"></a>

### `CURSOR_CROSS`

Значение `3` · Перечисление `CursorShape`

Перекрестный курсор. Обычно появляется над областями, в которых можно выполнить операцию рисования или для выделения.

<a id="entry-8cd0e9ad257691"></a>

### `CURSOR_WAIT`

Значение `4` · Перечисление `CursorShape`

Курсор ожидания. Указывает, что приложение занято выполнением операции и что оно не может быть использовано во время операции (например, что-то блокирует его основной поток).

<a id="entry-41ba345d96029e"></a>

### `CURSOR_BUSY`

Значение `5` · Перечисление `CursorShape`

Занятый курсор. Указывает, что приложение занято выполнением операции и что оно все еще может использоваться во время операции.

<a id="entry-1637da5347e233"></a>

### `CURSOR_DRAG`

Значение `6` · Перечисление `CursorShape`

Курсор перетаскивания. Обычно отображается при перетаскивании чего-либо.
**Примечание:** В Windows отсутствует курсор перетаскивания, поэтому `CURSOR_DRAG` совпадает с `CURSOR_MOVE` для этой платформы.

<a id="entry-ee6df80f317665"></a>

### `CURSOR_CAN_DROP`

Значение `7` · Перечисление `CursorShape`

Можно отпустить курсор. Обычно отображается при перетаскивании чего-либо, чтобы указать, что его можно отпустить в текущей позиции.

<a id="entry-f0112ba2517ed0"></a>

### `CURSOR_FORBIDDEN`

Значение `8` · Перечисление `CursorShape`

Запрещенный курсор. Указывает, что текущее действие запрещено (например, при перетаскивании чего-либо) или что элемент управления в позиции отключен.

<a id="entry-28ebfffe7ed75f"></a>

### `CURSOR_VSIZE`

Значение `9` · Перечисление `CursorShape`

Вертикальное изменение размера курсора мыши. Двунаправленная вертикальная стрелка. Сообщает пользователю, что он может изменять размер окна или панели по вертикали.

<a id="entry-9f6c0d9c26452e"></a>

### `CURSOR_HSIZE`

Значение `10` · Перечисление `CursorShape`

Курсор мыши для изменения размера по горизонтали. Двунаправленная горизонтальная стрелка. Сообщает пользователю, что он может изменять размер окна или панели по горизонтали.

<a id="entry-f4484dceeb1f9d"></a>

### `CURSOR_BDIAGSIZE`

Значение `11` · Перечисление `CursorShape`

Курсор мыши для изменения размера окна. Курсор представляет собой двунаправленную стрелку, которая идет из нижнего левого угла в верхний правый угол. Он сообщает пользователю, что он может изменять размер окна или панели как по горизонтали, так и по вертикали.

<a id="entry-464313268ae307"></a>

### `CURSOR_FDIAGSIZE`

Значение `12` · Перечисление `CursorShape`

Курсор мыши для изменения размера окна. Курсор — это двунаправленная стрелка, которая идет из верхнего левого угла в нижний правый угол, противоположность `CURSOR_BDIAGSIZE`. Он сообщает пользователю, что он может изменять размер окна или панели как по горизонтали, так и по вертикали.

<a id="entry-a52c59ac91a9b5"></a>

### `CURSOR_MOVE`

Значение `13` · Перечисление `CursorShape`

Переместить курсор. Указывает, что что-то можно переместить.

<a id="entry-bce44004d8f2a5"></a>

### `CURSOR_VSPLIT`

Значение `14` · Перечисление `CursorShape`

Вертикальный разделенный курсор мыши. В Windows это то же самое, что `CURSOR_VSIZE`.

<a id="entry-56435ab3f8c17b"></a>

### `CURSOR_HSPLIT`

Значение `15` · Перечисление `CursorShape`

Горизонтальный разделенный курсор мыши. В Windows это то же самое, что `CURSOR_HSIZE`.

<a id="entry-e626df33995fe0"></a>

### `CURSOR_HELP`

Значение `16` · Перечисление `CursorShape`

Курсор помощи. Обычно вопросительный знак.

## Дополнительные методы в дампе Windows

<a id="entry-8c931a548c3203"></a>

### `set_ignore_joypad_on_unfocused_application(enable: bool) → void`

[input.cpp, строка 1324](../source/core/36bce23b89cedd.html#f68)

Записывает значение свойства `ignore_joypad_on_unfocused_application`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20d348895db76f"></a>

### `is_ignoring_joypad_on_unfocused_application() → bool`

[input.cpp, строка 1331](../source/core/36bce23b89cedd.html#f69)

Возвращает значение свойства `ignore_joypad_on_unfocused_application`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-891bfe05a55c4c"></a>

### `set_mouse_mode(mode: enum::Input.MouseMode) → void`

[input.cpp, строка 101](../source/core/36bce23b89cedd.html#f1)

Записывает значение свойства `mouse_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba1650e80e97eb"></a>

### `get_mouse_mode() → enum::Input.MouseMode`

[input.cpp, строка 106](../source/core/36bce23b89cedd.html#f2)

Возвращает значение свойства `mouse_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-451701950a05ed"></a>

### `set_use_accumulated_input(enable: bool) → void`

[input.cpp, строка 1592](../source/core/36bce23b89cedd.html#f97)

Записывает значение свойства `use_accumulated_input`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d9662b867054e"></a>

### `is_using_accumulated_input() → bool`

[input.cpp, строка 1596](../source/core/36bce23b89cedd.html#f98)

Возвращает значение свойства `use_accumulated_input`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a8b754eaa2ce8f"></a>

### `set_emulate_mouse_from_touch(enable: bool) → void`

[input.cpp, строка 1477](../source/core/36bce23b89cedd.html#f86)

Записывает значение свойства `emulate_mouse_from_touch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-017e3c4663ab84"></a>

### `is_emulating_mouse_from_touch() → bool`

[input.cpp, строка 1481](../source/core/36bce23b89cedd.html#f87)

Возвращает значение свойства `emulate_mouse_from_touch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0d3c4fc5267a6e"></a>

### `set_emulate_touch_from_mouse(enable: bool) → void`

[input.cpp, строка 1446](../source/core/36bce23b89cedd.html#f83)

Записывает значение свойства `emulate_touch_from_mouse`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c99abcb4c3c3cb"></a>

### `is_emulating_touch_from_mouse() → bool`

[input.cpp, строка 1450](../source/core/36bce23b89cedd.html#f84)

Возвращает значение свойства `emulate_touch_from_mouse`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input.compat.inc](../source/core/5ca2293cab0b25.html)
- [core/input/input.cpp](../source/core/36bce23b89cedd.html)

# OpenXRInterface

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRInterface](type-XRInterface.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRInterface.xml)

Интерфейс OpenXR.

Интерфейс OpenXR позволяет Godot взаимодействовать со средами выполнения OpenXR и создавать игры и приложения XR.
Из-за потребностей OpenXR этот интерфейс работает немного иначе, чем другие XR-интерфейсы на основе плагинов. Его необходимо инициализировать при запуске Godot. Вам необходимо включить OpenXR, настройки для этого можно найти в настройках вашего игрового проекта под заголовком XR. Вам необходимо отметить область просмотра для использования с XR, чтобы Godot знал, какой результат рендеринга следует выводить на гарнитуру.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Setting up XR](../manual/tutorials/xr/setting_up_xr.html)

## Методы

<a id="entry-f55cc2e430b34e"></a>

### `get_action_sets() → Array`

[openxr_interface.cpp, строка 951](../source/modules/9d81dc95f35db9.html#f34)

Модификаторы `const`

Возвращает список наборов действий, зарегистрированных в Godot (загружаемых из карты действий во время выполнения).

<a id="entry-7cc3eb16341616"></a>

### `get_available_display_refresh_rates() → Array`

[openxr_interface.cpp, строка 874](../source/modules/9d81dc95f35db9.html#f28)

Модификаторы `const`

Возвращает список частот обновления дисплея, поддерживаемых текущим HMD. Возвращается только в том случае, если эта функция поддерживается средой выполнения OpenXR и после инициализации интерфейса.

<a id="entry-cc4bbd983ad50d"></a>

### `get_hand_joint_angular_velocity(hand: int, joint: int) → Vector3`

[openxr_interface.cpp, строка 1636](../source/modules/9d81dc95f35db9.html#f93)

Модификаторы `const`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `joint` · Перечисление `OpenXRInterface.HandJoints`

Если включено отслеживание рук, возвращает угловую скорость сустава (`joint`) руки (`hand`), как предоставлено OpenXR. Это относительно [XROrigin3D](type-XROrigin3D.md)!

**deprecated** Вместо этого используйте `XRHandTracker.get_hand_joint_angular_velocity`, полученный из `XRServer.get_tracker`.

<a id="entry-bd591c47e96790"></a>

### `get_hand_joint_flags(hand: int, joint: int) → int`

[openxr_interface.cpp, строка 1569](../source/modules/9d81dc95f35db9.html#f88)

Модификаторы `const`

Перечисление результата `OpenXRInterface.HandJointFlags`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `joint` · Перечисление `OpenXRInterface.HandJoints`

Если ручное отслеживание включено, возвращает флаги, информирующие нас о достоверности данных отслеживания.

**deprecated** Вместо этого используйте `XRHandTracker.get_hand_joint_flags`, полученный из `XRServer.get_tracker`.

<a id="entry-b0a706dff5f53f"></a>

### `get_hand_joint_linear_velocity(hand: int, joint: int) → Vector3`

[openxr_interface.cpp, строка 1627](../source/modules/9d81dc95f35db9.html#f92)

Модификаторы `const`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `joint` · Перечисление `OpenXRInterface.HandJoints`

Если включено отслеживание рук, возвращает линейную скорость сустава (`joint`) руки (`hand`), как предоставлено OpenXR. Это относительно [XROrigin3D](type-XROrigin3D.md) без применения мирового масштаба!

**deprecated** Вместо этого используйте `XRHandTracker.get_hand_joint_linear_velocity`, полученный из `XRServer.get_tracker`.

<a id="entry-3bbd588178d550"></a>

### `get_hand_joint_position(hand: int, joint: int) → Vector3`

[openxr_interface.cpp, строка 1609](../source/modules/9d81dc95f35db9.html#f90)

Модификаторы `const`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `joint` · Перечисление `OpenXRInterface.HandJoints`

Если включено отслеживание рук, возвращает положение сустава (`joint`) руки (`hand`), как указано в OpenXR. Это относительно [XROrigin3D](type-XROrigin3D.md) без применения мирового масштаба!

**deprecated** Вместо этого используйте `XRHandTracker.get_hand_joint_transform`, полученный из `XRServer.get_tracker`.

<a id="entry-9bbb588895ba68"></a>

### `get_hand_joint_radius(hand: int, joint: int) → float`

[openxr_interface.cpp, строка 1618](../source/modules/9d81dc95f35db9.html#f91)

Модификаторы `const`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `joint` · Перечисление `OpenXRInterface.HandJoints`

Если включено отслеживание рук, возвращает радиус сочленения (`joint`) руки (`hand`), как предоставлено OpenXR. Это без применения мирового масштаба!

**deprecated** Вместо этого используйте `XRHandTracker.get_hand_joint_radius`, полученный из `XRServer.get_tracker`.

<a id="entry-302e978eb59cfa"></a>

### `get_hand_joint_rotation(hand: int, joint: int) → Quaternion`

[openxr_interface.cpp, строка 1600](../source/modules/9d81dc95f35db9.html#f89)

Модификаторы `const`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `joint` · Перечисление `OpenXRInterface.HandJoints`

Если отслеживание рук включено, возвращает вращение сустава (`joint`) руки (`hand`), как предусмотрено OpenXR.

**deprecated** Вместо этого используйте `XRHandTracker.get_hand_joint_transform`, полученный из `XRServer.get_tracker`.

<a id="entry-a30f9bebc82fa5"></a>

### `get_hand_tracking_source(hand: int) → int`

[openxr_interface.cpp, строка 1547](../source/modules/9d81dc95f35db9.html#f87)

Модификаторы `const`

Перечисление результата `OpenXRInterface.HandTrackedSource`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Если отслеживание рук включено и поддерживается источник отслеживания рук, получает источник данных отслеживания рук для `hand`.

**deprecated** Вместо этого используйте `XRHandTracker.hand_tracking_source`, полученный из `XRServer.get_tracker`.

<a id="entry-e4cb113fb160f7"></a>

### `get_motion_range(hand: int) → int`

[openxr_interface.cpp, строка 1527](../source/modules/9d81dc95f35db9.html#f86)

Модификаторы `const`

Перечисление результата `OpenXRInterface.HandMotionRange`

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Если отслеживание рук включено и поддерживается диапазон движения, получает текущий настроенный диапазон движения для `hand`.

<a id="entry-3a55a208b872d2"></a>

### `get_session_state() → int`

[openxr_interface.cpp, строка 1474](../source/modules/9d81dc95f35db9.html#f82)

Перечисление результата `OpenXRInterface.SessionState`

Возвращает текущее состояние нашего сеанса OpenXR.

<a id="entry-83e1e13e2cec82"></a>

### `is_action_set_active(name: String) → bool`

[openxr_interface.cpp, строка 929](../source/modules/9d81dc95f35db9.html#f32)

Модификаторы `const`

Возвращает `true`, если указанный набор действий активен.

<a id="entry-cbf34c9de81441"></a>

### `is_eye_gaze_interaction_supported() → bool`

[openxr_interface.cpp, строка 914](../source/modules/9d81dc95f35db9.html#f31)

Возвращает возможности расширения взаимодействия взгляда.
**Примечание:** Это возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-d48dda8d182bff"></a>

### `is_foveation_supported() → bool`

[openxr_interface.cpp, строка 993](../source/modules/9d81dc95f35db9.html#f41)

Модификаторы `const`

Возвращает `true`, если поддерживается расширение фовеации OpenXR. Интерфейс должен быть инициализирован, прежде чем функция вернет допустимое значение.
**Примечание:** При использовании драйвера рендеринга Vulkan для поддержки фовеации необходимо установить `Viewport.vrs_mode` в значение `Viewport.VRS_XR`.

<a id="entry-d9d32798e89b00"></a>

### `is_hand_interaction_supported() → bool`

[openxr_interface.cpp, строка 899](../source/modules/9d81dc95f35db9.html#f30)

Модификаторы `const`

Возвращает `true`, если профиль взаимодействия рук OpenXR поддерживается и включен.
**Примечание:** Это возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-7b1293b2a77e46"></a>

### `is_hand_tracking_supported() → bool`

[openxr_interface.cpp, строка 884](../source/modules/9d81dc95f35db9.html#f29)

Возвращает `true`, если отслеживание рук OpenXR поддерживается и включено.
**Примечание:** Это возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-b9a0393e113812"></a>

### `is_user_presence_supported() → bool`

[openxr_interface.cpp, строка 1483](../source/modules/9d81dc95f35db9.html#f83)

Модификаторы `const`

Возвращает `true`, если расширение присутствия пользователя OpenXR поддерживается и включено.
**Примечание:** Это возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-c3cab42e614d38"></a>

### `is_user_present() → bool`

[openxr_interface.cpp, строка 1492](../source/modules/9d81dc95f35db9.html#f84)

Модификаторы `const`

Возвращает `true`, если система обнаружила присутствие пользователя в среде XR.

<a id="entry-cd6921ddbf88f8"></a>

### `set_action_set_active(name: String, active: bool) → void`

[openxr_interface.cpp, строка 940](../source/modules/9d81dc95f35db9.html#f33)

Устанавливает заданный набор действий как активный или неактивный.

<a id="entry-72ea8d767d989f"></a>

### `set_cpu_level(level: int) → void`

[openxr_interface.cpp, строка 1683](../source/modules/9d81dc95f35db9.html#f96)

Аргумент `level` · Перечисление `OpenXRInterface.PerfSettingsLevel`

Устанавливает уровень производительности ЦП устройства OpenXR.

<a id="entry-f78f71ef61d7cc"></a>

### `set_gpu_level(level: int) → void`

[openxr_interface.cpp, строка 1690](../source/modules/9d81dc95f35db9.html#f97)

Аргумент `level` · Перечисление `OpenXRInterface.PerfSettingsLevel`

Устанавливает уровень производительности графического процессора (GPU) устройства OpenXR.

<a id="entry-baa7a6c3019838"></a>

### `set_motion_range(hand: int, motion_range: int) → void`

[openxr_interface.cpp, строка 1503](../source/modules/9d81dc95f35db9.html#f85)

Аргумент `hand` · Перечисление `OpenXRInterface.Hand`

Аргумент `motion_range` · Перечисление `OpenXRInterface.HandMotionRange`

Если отслеживание рук включено и поддерживается диапазон движения, устанавливает текущий настроенный диапазон движения для `hand` на `motion_range`.

## Свойства

<a id="entry-c55f09e0e121c1"></a>

### `display_refresh_rate`

Тип `float` · Запись `set_display_refresh_rate` · Чтение `get_display_refresh_rate` · По умолчанию `0.0`

Частота обновления дисплея для текущего HMD. Работает только в том случае, если эта функция поддерживается средой выполнения OpenXR и после инициализации интерфейса.

<a id="entry-5a7710a2775250"></a>

### `foveation_dynamic`

Тип `bool` · Запись `set_foveation_dynamic` · Чтение `get_foveation_dynamic` · По умолчанию `false`

Если `true`, включается динамическая регулировка фокусировки. Интерфейс должен быть инициализирован, прежде чем эта функция станет доступна. Если включено, фокусировка будет автоматически регулироваться в диапазоне от низкого до `foveation_level`.

<a id="entry-dd6815bedea7cb"></a>

### `foveation_level`

Тип `int` · Запись `set_foveation_level` · Чтение `get_foveation_level` · По умолчанию `0`

Уровень фокусировки, от `0` (выкл.) до `3` (высокий). Интерфейс должен быть инициализирован, прежде чем эта функция станет доступна.

<a id="entry-ffb897bfe45898"></a>

### `foveation_with_subsampled_images`

Тип `bool` · Запись `set_foveation_with_subsampled_images` · Чтение `get_foveation_with_subsampled_images` · По умолчанию `false`

Если `true`, включается субдискретизация изображений с фовеацией, что может повысить производительность в Vulkan.

<a id="entry-18265bd7d855fd"></a>

### `render_target_size_multiplier`

Тип `float` · Запись `set_render_target_size_multiplier` · Чтение `get_render_target_size_multiplier` · По умолчанию `1.0`

Множитель размера рендера для текущего HMD. Должен быть установлен до инициализации интерфейса.

<a id="entry-ef9a90ba88e8c2"></a>

### `vrs_min_radius`

Тип `float` · Запись `set_vrs_min_radius` · Чтение `get_vrs_min_radius` · По умолчанию `20.0`

Минимальный радиус вокруг точки фокусировки, где гарантируется полное качество, если VRS используется как процент от размера экрана.
**Примечание:** Только для Mobile и Forward+ рендереров. Требуется, чтобы `Viewport.vrs_mode` был установлен на `Viewport.VRS_XR`.

<a id="entry-dd1e791f855697"></a>

### `vrs_strength`

Тип `float` · Запись `set_vrs_strength` · Чтение `get_vrs_strength` · По умолчанию `1.0`

Сила, используемая для расчета карты плотности VRS. Чем больше это значение, тем заметнее VRS. Это повышает производительность за счет качества.
**Примечание:** Только для Mobile и Forward+ рендереров. Требуется, чтобы `Viewport.vrs_mode` был установлен на `Viewport.VRS_XR`.

## Сигналы

<a id="entry-16f97071556e0b"></a>

### `cpu_level_changed(sub_domain: int, from_level: int, to_level: int)`

Информирует об изменении уровня производительности CPU устройства в указанном поддомене (subdomain).

<a id="entry-0b90089cf0031e"></a>

### `gpu_level_changed(sub_domain: int, from_level: int, to_level: int)`

Информирует об изменении уровня производительности графического процессора устройства в указанном поддомене (subdomain).

<a id="entry-c2fa9062cd8ea9"></a>

### `instance_exiting()`

Сообщает, что наш экземпляр OpenXR завершает работу.

<a id="entry-dde4c57817a897"></a>

### `pose_recentered()`

Информирует пользователя, находящегося в очереди, о положении игрока.

<a id="entry-dfe00c987bf97c"></a>

### `refresh_rate_changed(refresh_rate: float)`

Сообщает пользователю об изменении частоты обновления HMD.
**Примечание:** Выдается только в том случае, если среда выполнения XR поддерживает расширение частоты обновления.

<a id="entry-b250a3c098fb23"></a>

### `session_begun()`

Сообщает о начале сеанса OpenXR.

<a id="entry-5ef77afa990038"></a>

### `session_focussed()`

Информирует, что сеанс OpenXR теперь имеет фокус, например, выходные данные отправляются на HMD, и мы получаем входные данные XR.

<a id="entry-04bbf2ef0c1667"></a>

### `session_loss_pending()`

Сообщает, что наш сеанс OpenXR находится в процессе потери.

<a id="entry-f1db670d1c40a5"></a>

### `session_stopping()`

Сообщает, что наш сеанс OpenXR останавливается.

<a id="entry-714cd31c45cae1"></a>

### `session_synchronized()`

Сообщает, что наш сеанс OpenXR синхронизирован.

<a id="entry-4b49d0d50d1e2e"></a>

### `session_visible()`

Сообщает, что наш сеанс OpenXR теперь виден, например, выходные данные отправляются на HMD, но мы не получаем входные данные XR.

<a id="entry-d24ba5c2d2d4c4"></a>

### `user_presence_changed(is_user_present: bool)`

Сигнал, генерируемый при изменении значения присутствия пользователя.
**Примечание:** Этот сигнал не будет генерироваться при запуске и завершении работы приложения. Разработчикам следует исходить из того, что присутствие пользователя определяется при запуске и теряется при завершении работы.

## Константы и перечисления

<a id="entry-7ecb95fd00563f"></a>

### `SESSION_STATE_UNKNOWN`

Значение `0` · Перечисление `SessionState`

Состояние сеанса неизвестно, мы еще не пробовали настраивать OpenXR.

<a id="entry-c7a70f0f6c6ab8"></a>

### `SESSION_STATE_IDLE`

Значение `1` · Перечисление `SessionState`

Начальное состояние после создания сеанса OpenXR или после его уничтожения.

<a id="entry-5e369315feed21"></a>

### `SESSION_STATE_READY`

Значение `2` · Перечисление `SessionState`

OpenXR готов начать наш сеанс. Сигнал `session_begun` испускается, когда мы переходим в это состояние.

<a id="entry-dd73c3c95901c1"></a>

### `SESSION_STATE_SYNCHRONIZED`

Значение `3` · Перечисление `SessionState`

Приложение синхронизировало свой цикл кадров со средой выполнения, но мы ничего не отображаем. `session_synchronized` испускается, когда мы переходим в это состояние.

<a id="entry-82cbc1888db602"></a>

### `SESSION_STATE_VISIBLE`

Значение `4` · Перечисление `SessionState`

Приложение синхронизировало свой цикл кадров со временем выполнения, и мы рендерируем вывод пользователю, однако мы не получаем пользовательского ввода. `session_visible` испускается при переходе на это состояние.
** Примечание: ** Это текущее состояние непосредственно перед тем, как мы получим сфокусированное состояние, всякий раз, когда пользователь открывает меню системы, переключается на другое приложение или снимает их гарнитуру.

<a id="entry-8b7b52c0fcbe35"></a>

### `SESSION_STATE_FOCUSED`

Значение `5` · Перечисление `SessionState`

Приложение синхронизировало свой цикл кадров со временем выполнения, мы рендерируем вывод пользователю и получаем вход XR. `session_focussed` испускается при переходе на это состояние.
** Примечание: ** Это состояние OpenXR, когда пользователь может полностью взаимодействовать с вашей игрой.

<a id="entry-d04b95e802569e"></a>

### `SESSION_STATE_STOPPING`

Значение `6` · Перечисление `SessionState`

Наш сеанс останавливается. `session_stopping` испускается, когда мы переходим в это состояние.

<a id="entry-a0f601867bb4e1"></a>

### `SESSION_STATE_LOSS_PENDING`

Значение `7` · Перечисление `SessionState`

Сеанс скоро будет потерян. `session_loss_pending` испускается, когда мы переходим в это состояние.

<a id="entry-1dc3eb6b0c5ecf"></a>

### `SESSION_STATE_EXITING`

Значение `8` · Перечисление `SessionState`

Экземпляр OpenXR вот-вот будет уничтожен, и мы завершаем работу. При переходе в это состояние генерируется сигнал `instance_exiting`.

<a id="entry-9bf314beaa5775"></a>

### `HAND_LEFT`

Значение `0` · Перечисление `Hand`

Левая рука.

<a id="entry-0f1ae67b281f7d"></a>

### `HAND_RIGHT`

Значение `1` · Перечисление `Hand`

Правая рука.

<a id="entry-9a030251d85e4a"></a>

### `HAND_MAX`

Значение `2` · Перечисление `Hand`

Максимальное значение для перечисления рук.

<a id="entry-aefd5b05c621c7"></a>

### `HAND_MOTION_RANGE_UNOBSTRUCTED`

Значение `0` · Перечисление `HandMotionRange`

Полный диапазон рук, если пользователь сжимает руки в кулак, мы делаем полный кулак.

<a id="entry-ac41deca665e3f"></a>

### `HAND_MOTION_RANGE_CONFORM_TO_CONTROLLER`

Значение `1` · Перечисление `HandMotionRange`

Соответствует форме контроллера: если пользователь закрывает руки, отслеживаемые данные соответствуют форме контроллера.

<a id="entry-93957b26df52ed"></a>

### `HAND_MOTION_RANGE_MAX`

Значение `2` · Перечисление `HandMotionRange`

Максимальное значение для перечисления диапазона движения.

<a id="entry-3f53be5941bcc9"></a>

### `HAND_TRACKED_SOURCE_UNKNOWN`

Значение `0` · Перечисление `HandTrackedSource`

Источник данных отслеживания рук неизвестен (расширение, вероятно, не поддерживается).

<a id="entry-36b8e1420b481c"></a>

### `HAND_TRACKED_SOURCE_UNOBSTRUCTED`

Значение `1` · Перечисление `HandTrackedSource`

Источник отслеживания рук не имеет препятствий, это означает, что используется точный метод отслеживания рук, например, оптическое отслеживание рук, перчатки с данными и т. д.

<a id="entry-7431feb96a1bed"></a>

### `HAND_TRACKED_SOURCE_CONTROLLER`

Значение `2` · Перечисление `HandTrackedSource`

Источником отслеживания руки является контроллер, положения костей определяются на основе входных данных контроллера.

<a id="entry-fafb4309e559e1"></a>

### `HAND_TRACKED_SOURCE_MAX`

Значение `3` · Перечисление `HandTrackedSource`

Представляет размер перечисления `HandTrackedSource`.

<a id="entry-eaa41e11393719"></a>

### `HAND_JOINT_PALM`

Значение `0` · Перечисление `HandJoints`

Ладонный сустав.

<a id="entry-e5b36712072283"></a>

### `HAND_JOINT_WRIST`

Значение `1` · Перечисление `HandJoints`

Лучезапястный сустав.

<a id="entry-77836b2d70fee1"></a>

### `HAND_JOINT_THUMB_METACARPAL`

Значение `2` · Перечисление `HandJoints`

Пястно-запястный сустав большого пальца.

<a id="entry-3d834ad33bb147"></a>

### `HAND_JOINT_THUMB_PROXIMAL`

Значение `3` · Перечисление `HandJoints`

Проксимальный сустав большого пальца.

<a id="entry-b6edf32a765f18"></a>

### `HAND_JOINT_THUMB_DISTAL`

Значение `4` · Перечисление `HandJoints`

Дистальный сустав большого пальца.

<a id="entry-685fff1d4eb48b"></a>

### `HAND_JOINT_THUMB_TIP`

Значение `5` · Перечисление `HandJoints`

Сустав кончика большого пальца.

<a id="entry-84ce01cb462239"></a>

### `HAND_JOINT_INDEX_METACARPAL`

Значение `6` · Перечисление `HandJoints`

Пястно-запястный сустав указательного пальца.

<a id="entry-f8f0aad1c874bc"></a>

### `HAND_JOINT_INDEX_PROXIMAL`

Значение `7` · Перечисление `HandJoints`

Проксимальный сустав фаланги указательного пальца.

<a id="entry-e1e6e65a7708ef"></a>

### `HAND_JOINT_INDEX_INTERMEDIATE`

Значение `8` · Перечисление `HandJoints`

Промежуточный сустав фаланги указательного пальца.

<a id="entry-8cf480b48c9e27"></a>

### `HAND_JOINT_INDEX_DISTAL`

Значение `9` · Перечисление `HandJoints`

Дистальный сустав фаланги указательного пальца.

<a id="entry-b7aca20699f537"></a>

### `HAND_JOINT_INDEX_TIP`

Значение `10` · Перечисление `HandJoints`

Кончик указательного пальца.

<a id="entry-8f66607d64efb2"></a>

### `HAND_JOINT_MIDDLE_METACARPAL`

Значение `11` · Перечисление `HandJoints`

Пястно-запястный сустав среднего пальца.

<a id="entry-f958c829fa64fe"></a>

### `HAND_JOINT_MIDDLE_PROXIMAL`

Значение `12` · Перечисление `HandJoints`

Проксимальный сустав фаланги среднего пальца.

<a id="entry-637e77b41d7c24"></a>

### `HAND_JOINT_MIDDLE_INTERMEDIATE`

Значение `13` · Перечисление `HandJoints`

Промежуточный сустав фаланги среднего пальца.

<a id="entry-b86f8a3a57d292"></a>

### `HAND_JOINT_MIDDLE_DISTAL`

Значение `14` · Перечисление `HandJoints`

Дистальный сустав фаланги среднего пальца.

<a id="entry-7f66f13e712d7e"></a>

### `HAND_JOINT_MIDDLE_TIP`

Значение `15` · Перечисление `HandJoints`

Кончик среднего пальца.

<a id="entry-54aeca8164a4ba"></a>

### `HAND_JOINT_RING_METACARPAL`

Значение `16` · Перечисление `HandJoints`

Пястно-запястный сустав безымянного пальца.

<a id="entry-742cde362f19dd"></a>

### `HAND_JOINT_RING_PROXIMAL`

Значение `17` · Перечисление `HandJoints`

Проксимальный сустав фаланги безымянного пальца.

<a id="entry-4a1e04a3d11b3b"></a>

### `HAND_JOINT_RING_INTERMEDIATE`

Значение `18` · Перечисление `HandJoints`

Промежуточный сустав фаланги безымянного пальца.

<a id="entry-0c7e60c5aa36a4"></a>

### `HAND_JOINT_RING_DISTAL`

Значение `19` · Перечисление `HandJoints`

Дистальный сустав фаланги безымянного пальца.

<a id="entry-d63e1bb75be613"></a>

### `HAND_JOINT_RING_TIP`

Значение `20` · Перечисление `HandJoints`

Сустав кончика безымянного пальца.

<a id="entry-e27c7a2866c3fa"></a>

### `HAND_JOINT_LITTLE_METACARPAL`

Значение `21` · Перечисление `HandJoints`

Пястно-запястный сустав мизинца.

<a id="entry-7a872617d08dc9"></a>

### `HAND_JOINT_LITTLE_PROXIMAL`

Значение `22` · Перечисление `HandJoints`

Проксимальный сустав фаланги мизинца.

<a id="entry-3360cedf5f311c"></a>

### `HAND_JOINT_LITTLE_INTERMEDIATE`

Значение `23` · Перечисление `HandJoints`

Промежуточный сустав фаланги мизинца.

<a id="entry-8f5a8b91a46ab1"></a>

### `HAND_JOINT_LITTLE_DISTAL`

Значение `24` · Перечисление `HandJoints`

Дистальный сустав фаланги мизинца.

<a id="entry-1f23fecbfd1538"></a>

### `HAND_JOINT_LITTLE_TIP`

Значение `25` · Перечисление `HandJoints`

Сустав кончика мизинца.

<a id="entry-cd846a4d8a29ec"></a>

### `HAND_JOINT_MAX`

Значение `26` · Перечисление `HandJoints`

Представляет размер перечисления `HandJoints`.

<a id="entry-6edd24201efc98"></a>

### `PERF_SETTINGS_LEVEL_POWER_SAVINGS`

Значение `0` · Перечисление `PerfSettingsLevel`

Приложение вошло в раздел non-XR (head-locked / static screen), в течение которого приоритет отдается энергосбережению.

<a id="entry-473a5bbf384433"></a>

### `PERF_SETTINGS_LEVEL_SUSTAINED_LOW`

Значение `1` · Перечисление `PerfSettingsLevel`

Приложение вошло в стадию низкой и стабильной сложности, в течение которой снижение мощности важнее, чем случайные задержки рендеринга кадров.

<a id="entry-41d03b9a9fd052"></a>

### `PERF_SETTINGS_LEVEL_SUSTAINED_HIGH`

Значение `2` · Перечисление `PerfSettingsLevel`

Приложение вошло в раздел высокой или динамической сложности, в ходе которого XR Runtime стремится к последовательному XR-композитингу и рендерингу кадров в термически устойчивом диапазоне.

<a id="entry-ab82095b4be95c"></a>

### `PERF_SETTINGS_LEVEL_BOOST`

Значение `3` · Перечисление `PerfSettingsLevel`

Приложение вошло в раздел с очень высокой сложностью, в ходе которого XR Runtime может выйти за пределы термически устойчивого диапазона.

<a id="entry-58a3513ca68fce"></a>

### `PERF_SETTINGS_SUB_DOMAIN_COMPOSITING`

Значение `0` · Перечисление `PerfSettingsSubDomain`

Производительность compositing в среде выполнения достигла нового уровня.

<a id="entry-faca8ee9ac6075"></a>

### `PERF_SETTINGS_SUB_DOMAIN_RENDERING`

Значение `1` · Перечисление `PerfSettingsSubDomain`

Производительность рендеринга приложений вышла на новый уровень.

<a id="entry-e7128e2e154ba1"></a>

### `PERF_SETTINGS_SUB_DOMAIN_THERMAL`

Значение `2` · Перечисление `PerfSettingsSubDomain`

Температура устройства достигла нового уровня.

<a id="entry-4be51e56e36b7f"></a>

### `PERF_SETTINGS_NOTIF_LEVEL_NORMAL`

Значение `0` · Перечисление `PerfSettingsNotificationLevel`

Поддомен достиг уровня, на котором не требуется никаких дополнительных действий, кроме применяемых в настоящее время.

<a id="entry-6974b8d6f96e94"></a>

### `PERF_SETTINGS_NOTIF_LEVEL_WARNING`

Значение `1` · Перечисление `PerfSettingsNotificationLevel`

Поддомен достиг уровня раннего предупреждения, на котором приложение должно начать упреждающие действия по смягчению последствий.

<a id="entry-c6ca9983372557"></a>

### `PERF_SETTINGS_NOTIF_LEVEL_IMPAIRED`

Значение `2` · Перечисление `PerfSettingsNotificationLevel`

Sub-domain достиг критического уровня, при котором приложение должно начать радикальные действия по смягчению последствий.

<a id="entry-3bfcf62f454648"></a>

### `HAND_JOINT_NONE`

Значение `0` · Перечисление `HandJointFlags` · Битовая маска `true`

Флаги не установлены.

<a id="entry-f9e00667cbc256"></a>

### `HAND_JOINT_ORIENTATION_VALID`

Значение `1` · Перечисление `HandJointFlags` · Битовая маска `true`

Если установлено, данные об ориентации действительны, в противном случае данные об ориентации ненадежны и не должны использоваться.

<a id="entry-d3294f6fe78f26"></a>

### `HAND_JOINT_ORIENTATION_TRACKED`

Значение `2` · Перечисление `HandJointFlags` · Битовая маска `true`

Если установлено, данные об ориентации берутся из данных отслеживания, в противном случае данные об ориентации содержат прогнозируемые данные.

<a id="entry-a5b5bbb00d7711"></a>

### `HAND_JOINT_POSITION_VALID`

Значение `4` · Перечисление `HandJointFlags` · Битовая маска `true`

Если установлено, позиционные данные действительны, в противном случае позиционные данные ненадежны и не должны использоваться.

<a id="entry-4bb92fb5d9d658"></a>

### `HAND_JOINT_POSITION_TRACKED`

Значение `8` · Перечисление `HandJointFlags` · Битовая маска `true`

Если установлено, позиционные данные берутся из данных отслеживания, в противном случае позиционные данные содержат прогнозируемые данные.

<a id="entry-8d4d9f910618c9"></a>

### `HAND_JOINT_LINEAR_VELOCITY_VALID`

Значение `16` · Перечисление `HandJointFlags` · Битовая маска `true`

Если установлено, наши данные о линейной скорости действительны, в противном случае данные о линейной скорости ненадежны и не должны использоваться.

<a id="entry-344194b6695919"></a>

### `HAND_JOINT_ANGULAR_VELOCITY_VALID`

Значение `32` · Перечисление `HandJointFlags` · Битовая маска `true`

Если установлено, наши данные об угловой скорости действительны, в противном случае данные об угловой скорости ненадежны и не должны использоваться.

## Дополнительные методы в дампе Windows

<a id="entry-18ba5447a56f7e"></a>

### `get_display_refresh_rate() → float`

[openxr_interface.cpp, строка 854](../source/modules/9d81dc95f35db9.html#f26)

Возвращает значение свойства `display_refresh_rate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6dd000a236ce63"></a>

### `set_display_refresh_rate(refresh_rate: float) → void`

[openxr_interface.cpp, строка 864](../source/modules/9d81dc95f35db9.html#f27)

Записывает значение свойства `display_refresh_rate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-898b81766ac6b6"></a>

### `get_render_target_size_multiplier() → float`

[openxr_interface.cpp, строка 977](../source/modules/9d81dc95f35db9.html#f39)

Возвращает значение свойства `render_target_size_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b306a1abf2cc2b"></a>

### `set_render_target_size_multiplier(multiplier: float) → void`

[openxr_interface.cpp, строка 985](../source/modules/9d81dc95f35db9.html#f40)

Записывает значение свойства `render_target_size_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ee9f0b94921f7"></a>

### `get_foveation_level() → int`

[openxr_interface.cpp, строка 1001](../source/modules/9d81dc95f35db9.html#f42)

Возвращает значение свойства `foveation_level`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33f83e0a3be132"></a>

### `set_foveation_level(foveation_level: int) → void`

[openxr_interface.cpp, строка 1009](../source/modules/9d81dc95f35db9.html#f43)

Записывает значение свойства `foveation_level`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c7de0541f59c8"></a>

### `get_foveation_dynamic() → bool`

[openxr_interface.cpp, строка 1017](../source/modules/9d81dc95f35db9.html#f44)

Возвращает значение свойства `foveation_dynamic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc84aec2a755d1"></a>

### `set_foveation_dynamic(foveation_dynamic: bool) → void`

[openxr_interface.cpp, строка 1025](../source/modules/9d81dc95f35db9.html#f45)

Записывает значение свойства `foveation_dynamic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e72400fcac7b67"></a>

### `get_foveation_with_subsampled_images() → bool`

[openxr_interface.cpp, строка 1033](../source/modules/9d81dc95f35db9.html#f46)

Возвращает значение свойства `foveation_with_subsampled_images`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6cd545c6786e91"></a>

### `set_foveation_with_subsampled_images(enabled: bool) → void`

[openxr_interface.cpp, строка 1041](../source/modules/9d81dc95f35db9.html#f47)

Записывает значение свойства `foveation_with_subsampled_images`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-66275f5e8e2af4"></a>

### `get_vrs_min_radius() → float`

[openxr_interface.cpp, строка 961](../source/modules/9d81dc95f35db9.html#f35)

Возвращает значение свойства `vrs_min_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1648288a9791ea"></a>

### `set_vrs_min_radius(radius: float) → void`

[openxr_interface.cpp, строка 965](../source/modules/9d81dc95f35db9.html#f36)

Записывает значение свойства `vrs_min_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f32f4a70714844"></a>

### `get_vrs_strength() → float`

[openxr_interface.cpp, строка 969](../source/modules/9d81dc95f35db9.html#f37)

Возвращает значение свойства `vrs_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ac880d94e886d"></a>

### `set_vrs_strength(strength: float) → void`

[openxr_interface.cpp, строка 973](../source/modules/9d81dc95f35db9.html#f38)

Записывает значение свойства `vrs_strength`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/openxr/openxr_interface.cpp](../source/modules/9d81dc95f35db9.html)

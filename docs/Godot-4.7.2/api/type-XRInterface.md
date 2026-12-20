# XRInterface

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRInterface.xml)

Базовый класс для реализации интерфейса XR.

Этот класс необходимо реализовать, чтобы сделать платформу AR или VR доступной для Godot, и они должны быть реализованы как модули C++ или модули GDExtension. Часть интерфейса открыта для GDScript, чтобы вы могли обнаружить, включить и настроить платформу AR или VR.
Интерфейсы должны быть написаны таким образом, чтобы простое включение давало нам рабочую настройку. Вы можете запросить доступные интерфейсы через [XRServer](type-XRServer.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-2270b40ea52800"></a>

### `get_camera_feed_id() → int`

[xr_interface.cpp, строка 175](../source/servers/dcfe086e5cabce.html#f11)

Если это интерфейс дополненной реальности, требующий отображения потока камеры в качестве фона, этот метод возвращает идентификатор потока в [CameraServer](type-CameraServer.md) для этого интерфейса.

<a id="entry-d22de4d6f2f7d4"></a>

### `get_capabilities() → int`

Модификаторы `const`

Возвращает комбинацию флагов `Capabilities`, предоставляющих информацию о возможностях этого интерфейса.

<a id="entry-1a031186944685"></a>

### `get_name() → StringName`

Модификаторы `const`

Возвращает имя этого интерфейса (`"OpenXR"`, `"OpenVR"`, `"OpenHMD"`, `"ARKit"` и т. д.).

<a id="entry-301b4b49492bf7"></a>

### `get_play_area() → PackedVector3Array`

[xr_interface.cpp, строка 160](../source/servers/dcfe086e5cabce.html#f8)

Модификаторы `const`

Возвращает массив векторов, представляющих физическую игровую зону, сопоставленную с виртуальным пространством вокруг точки [XROrigin3D](type-XROrigin3D.md). Точки образуют выпуклый многоугольник, который можно использовать для реагирования на игровую зону или ее визуализации. Это возвращает пустой массив, если эта функция не поддерживается или если информация еще недоступна.

<a id="entry-bb7b62f36fa474"></a>

### `get_projection_for_view(view: int, aspect: float, near: float, far: float) → Projection`

Возвращает матрицу проекции для вида/глаза.

<a id="entry-75e2ed764ec06a"></a>

### `get_render_target_size() → Vector2`

Возвращает разрешение, с которым следует визуализировать промежуточные результаты, прежде чем VR-платформа применит такие эффекты, как искажение объектива.

<a id="entry-ab653b6a2b4d4f"></a>

### `get_supported_environment_blend_modes() → Array`

[xr_interface.cpp, строка 228](../source/servers/dcfe086e5cabce.html#f23)

Возвращает массив поддерживаемых режимов смешивания сред, см. `XRInterface.EnvironmentBlendMode`.

<a id="entry-67e3d08a254edf"></a>

### `get_system_info() → Dictionary`

Возвращает [Dictionary](type-Dictionary.md) с дополнительной системной информацией. Интерфейсы должны возвращать `XRRuntimeName` и `XRRuntimeVersion`, предоставляя информацию об используемой среде выполнения XR. Дополнительные записи могут быть предоставлены для конкретного интерфейса.
**Примечание:**Эта информация может быть доступна только после успешного вызова `initialize`.

<a id="entry-5347d171e3bb0f"></a>

### `get_tracking_status() → int`

[xr_interface.cpp, строка 221](../source/servers/dcfe086e5cabce.html#f21)

Модификаторы `const`

Перечисление результата `XRInterface.TrackingStatus`

Если поддерживается, возвращает статус нашего отслеживания. Это позволит вам предоставить пользователю обратную связь, если есть проблемы с позиционным отслеживанием.

<a id="entry-85f755921316b2"></a>

### `get_transform_for_view(view: int, cam_transform: Transform3D) → Transform3D`

Возвращает преобразование для вида/глаза.
`view` — индекс вида/глаза.
`cam_transform` — преобразование, которое сопоставляет координаты устройства с координатами сцены, обычно `Node3D.global_transform` текущего XROrigin3D.

<a id="entry-827a730cb977af"></a>

### `get_view_count() → int`

Возвращает количество видов, которые необходимо отобразить для этого устройства. 1 для Моноскопического, 2 для Стереоскопического.

<a id="entry-7fb7b3ad25e19a"></a>

### `initialize() → bool`

Вызовите это, чтобы инициализировать этот интерфейс. Первый инициализированный интерфейс определяется как основной интерфейс, и он будет использоваться для рендеринга вывода.
После инициализации интерфейса, который вы хотите использовать, вам необходимо включить режим AR/VR вьюпорта, и рендеринг должен начаться.
**Примечание:** Вы должны включить режим XR на главном вьюпорте для любого устройства, которое использует основной вывод Godot, например, для мобильного VR.
Если вы сделаете это для платформы, которая обрабатывает свой собственный вывод (например, OpenVR), Godot покажет только один глаз без искажений на экране. В качестве альтернативы вы можете добавить отдельный узел вьюпорта в свою сцену и включить AR/VR на этом вьюпорте. Он будет использоваться для вывода на HMD, что позволит вам делать все, что угодно в главном окне, например, использовать отдельную камеру в качестве камеры зрителя или рендерить что-то совершенно другое.
Хотя в настоящее время это не используется, вы можете активировать дополнительные интерфейсы. Вы можете сделать это, если хотите отслеживать контроллеры с других платформ. Однако на данный момент только один интерфейс может осуществлять рендеринг на HMD.

<a id="entry-cf762d65de5c15"></a>

### `is_initialized() → bool`

Модификаторы `const`

Возвращает `true`, если этот интерфейс был инициализирован.

<a id="entry-aedf7c52b77105"></a>

### `is_passthrough_enabled() → bool`

[xr_interface.h, строка 159](../source/servers/48687ba8b2855e.html#f4)

Возвращает `true`, если сквозная передача включена.

**deprecated** Вместо этого проверьте, является ли `environment_blend_mode` `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND`.

<a id="entry-ed461ed2c2d2da"></a>

### `is_passthrough_supported() → bool`

[xr_interface.h, строка 158](../source/servers/48687ba8b2855e.html#f3)

Возвращает `true`, если этот интерфейс поддерживает сквозную передачу.

**deprecated** Проверьте, поддерживается ли `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND` с помощью `get_supported_environment_blend_modes`.

<a id="entry-b932cf9d3704db"></a>

### `set_environment_blend_mode(mode: int) → bool`

[xr_interface.h, строка 166](../source/servers/48687ba8b2855e.html#f8)

Аргумент `mode` · Перечисление `XRInterface.EnvironmentBlendMode`

Устанавливает режим смешивания активной среды.
`mode` — это режим смешивания среды, начинающийся со следующего кадра.
**Примечание:** Не все среды выполнения поддерживают все режимы смешивания среды, поэтому важно проверить это при запуске. Например:


```
func _ready():
	var xr_interface = XRServer.find_interface("OpenXR")
	if xr_interface and xr_interface.is_initialized():
		var vp = get_viewport()
		vp.use_xr = true
		var acceptable_modes = [XRInterface.XR_ENV_BLEND_MODE_OPAQUE, XRInterface.XR_ENV_BLEND_MODE_ADDITIVE]
		var modes = xr_interface.get_supported_environment_blend_modes()
		for mode in acceptable_modes:
			if mode in modes:
				xr_interface.set_environment_blend_mode(mode)
				break
```

<a id="entry-7858f1875d0c95"></a>

### `set_play_area_mode(mode: int) → bool`

[xr_interface.cpp, строка 155](../source/servers/dcfe086e5cabce.html#f7)

Аргумент `mode` · Перечисление `XRInterface.PlayAreaMode`

Устанавливает режим активной игровой зоны, вернет `false`, если режим не может быть использован с этим интерфейсом.
**Примечание:** Изменение этого после того, как интерфейс уже инициализирован, может быть неприятным для игрока, поэтому рекомендуется выполнить центрирование на HMD с помощью `XRServer.center_on_hmd` (при переключении на `XRInterface.XR_PLAY_AREA_STAGE`) или выполнить переключение во время смены сцены.

<a id="entry-fb96d09824b393"></a>

### `start_passthrough() → bool`

[xr_interface.h, строка 160](../source/servers/48687ba8b2855e.html#f5)

Запускает сквозной просмотр, вернет `false`, если сквозной просмотр не может быть запущен.
**Примечание:** Область просмотра, используемая для XR, должна иметь прозрачный фон, в противном случае сквозной просмотр может отображаться неправильно.

**deprecated** Вместо этого установите `environment_blend_mode` на `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND`.

<a id="entry-efc8b8d7c2c859"></a>

### `stop_passthrough() → void`

[xr_interface.h, строка 161](../source/servers/48687ba8b2855e.html#f6)

Остановить прохождение.

**deprecated** Вместо этого установите `environment_blend_mode` на `XRInterface.XR_ENV_BLEND_MODE_OPAQUE`.

<a id="entry-2466f781109e77"></a>

### `supports_play_area_mode(mode: int) → bool`

[xr_interface.cpp, строка 145](../source/servers/dcfe086e5cabce.html#f5)

Аргумент `mode` · Перечисление `XRInterface.PlayAreaMode`

Вызовите этот метод, чтобы узнать, поддерживается ли данный режим игровой зоны данным интерфейсом.

<a id="entry-48d2b9bccceb16"></a>

### `trigger_haptic_pulse(action_name: String, tracker_name: StringName, frequency: float, amplitude: float, duration_sec: float, delay_sec: float) → void`

[xr_interface.cpp, строка 225](../source/servers/dcfe086e5cabce.html#f22)

Запускает тактильный импульс на устройстве, связанном с этим интерфейсом.
`action_name` — имя действия для этого импульса.
`tracker_name` необязателен и может использоваться для направления импульса на определенное устройство при условии, что устройство привязано к этому тактильному сигналу.
`frequency` — частота импульса, установлена на `0.0`, чтобы система использовала частоту по умолчанию.
`amplitude` — амплитуда импульса между `0.0` и `1.0`.
`duration_sec` — длительность импульса в секундах.
`delay_sec` — задержка в секундах перед подачей импульса.

<a id="entry-651c7c8c6fc67b"></a>

### `uninitialize() → void`

Отключает интерфейс.

## Свойства

<a id="entry-97c84681d48453"></a>

### `ar_is_anchor_detection_enabled`

Тип `bool` · Запись `set_anchor_detection_is_enabled` · Чтение `get_anchor_detection_is_enabled` · По умолчанию `false`

В интерфейсе дополненной реальности, если `true` включено обнаружение привязки.

<a id="entry-5cfc5dbb9df66b"></a>

### `environment_blend_mode`

Тип `int` · Запись `set_environment_blend_mode` · Чтение `get_environment_blend_mode` · Перечисление `XRInterface.EnvironmentBlendMode` · По умолчанию `0`

Укажите, как XR должен вписываться в окружающую среду. Это относится к определенным устройствам дополненной реальности и сквозным устройствам, где изображения с камер вводятся компоновщиком XR.

<a id="entry-b9c7791e27acd7"></a>

### `interface_is_primary`

Тип `bool` · Запись `set_primary` · Чтение `is_primary` · По умолчанию `false`

`true` , если это основной интерфейс.

<a id="entry-85c49ab4418a6f"></a>

### `xr_play_area_mode`

Тип `int` · Запись `set_play_area_mode` · Чтение `get_play_area_mode` · Перечисление `XRInterface.PlayAreaMode` · По умолчанию `0`

Режим игровой зоны для этого интерфейса.

## Сигналы

<a id="entry-3ac0fac7b8471b"></a>

### `play_area_changed(mode: int)`

Выдается при изменении игровой зоны. Это может быть результатом сброса игроком границы или входа в новую игровую зону, смены игроком режима игровой зоны, изменения масштаба мира или сброса игроком ориентации гарнитуры.

## Константы и перечисления

<a id="entry-327ab65a26b117"></a>

### `XR_NONE`

Значение `0` · Перечисление `Capabilities`

Отсутствуют возможности XR.

<a id="entry-8d6e80d9af6a52"></a>

### `XR_MONO`

Значение `1` · Перечисление `Capabilities`

Этот интерфейс может работать с обычным выводом рендеринга (дополненная реальность, не основанная на HMD).

<a id="entry-fe8bbfb4c6bd25"></a>

### `XR_STEREO`

Значение `2` · Перечисление `Capabilities`

Этот интерфейс поддерживает стереоскопическую визуализацию.

<a id="entry-49dccc23af4bd1"></a>

### `XR_QUAD`

Значение `4` · Перечисление `Capabilities`

Этот интерфейс поддерживает квадро-рендеринг (пока не поддерживается Godot).

<a id="entry-2ab0295b5b237d"></a>

### `XR_VR`

Значение `8` · Перечисление `Capabilities`

Этот интерфейс поддерживает VR.

<a id="entry-8af2def4505201"></a>

### `XR_AR`

Значение `16` · Перечисление `Capabilities`

Этот интерфейс поддерживает дополненную реальность (AR) (видеофон и отслеживание в реальном мире).

<a id="entry-3e0fcdf355910a"></a>

### `XR_EXTERNAL`

Значение `32` · Перечисление `Capabilities`

Этот интерфейс выводит данные на внешнее устройство. Если используется основная область просмотра, вывод на экране представляет собой неизмененный буфер левого или правого глаза (растянутый, если размер области просмотра не изменен до того же соотношения сторон, что и `get_render_target_size`). Использование отдельного узла области просмотра освобождает основную область просмотра для других целей.

<a id="entry-aae02c96890812"></a>

### `XR_NORMAL_TRACKING`

Значение `0` · Перечисление `TrackingStatus`

Отслеживание работает так, как и ожидалось.

<a id="entry-686659d6890ea2"></a>

### `XR_EXCESSIVE_MOTION`

Значение `1` · Перечисление `TrackingStatus`

Отслеживание затруднено из-за чрезмерного движения (игрок движется быстрее, чем отслеживание может за ним уследить).

<a id="entry-154f1f6ad66639"></a>

### `XR_INSUFFICIENT_FEATURES`

Значение `2` · Перечисление `TrackingStatus`

Отслеживание затруднено из-за недостатка функций, слишком темно (для отслеживания с помощью камеры), игрок заблокирован и т. д.

<a id="entry-3de70271b175b2"></a>

### `XR_UNKNOWN_TRACKING`

Значение `3` · Перечисление `TrackingStatus`

Мы не знаем статус отслеживания, или этот интерфейс не обеспечивает обратную связь.

<a id="entry-a284b31baf7af7"></a>

### `XR_NOT_TRACKING`

Значение `4` · Перечисление `TrackingStatus`

Отслеживание не работает (камера не подключена или закрыта, маяки выключены, петушок улетел и т. д.).

<a id="entry-ea913d1fb35e63"></a>

### `XR_PLAY_AREA_UNKNOWN`

Значение `0` · Перечисление `PlayAreaMode`

Режим игровой зоны не установлен или недоступен.

<a id="entry-73dfbb32aad0d1"></a>

### `XR_PLAY_AREA_3DOF`

Значение `1` · Перечисление `PlayAreaMode`

Игровая зона поддерживает только отслеживание ориентации, отслеживание положения не поддерживается, зона будет центрирована вокруг игрока.

<a id="entry-291cd096961305"></a>

### `XR_PLAY_AREA_SITTING`

Значение `2` · Перечисление `PlayAreaMode`

Игрок находится в сидячем положении, отслеживание положения ограничено, вокруг игрока зафиксирован охранник.

<a id="entry-88c760c165bc56"></a>

### `XR_PLAY_AREA_ROOMSCALE`

Значение `3` · Перечисление `PlayAreaMode`

Игрок может свободно перемещаться, полное отслеживание положения.

<a id="entry-73a6f2021e4127"></a>

### `XR_PLAY_AREA_STAGE`

Значение `4` · Перечисление `PlayAreaMode`

То же, что и `XR_PLAY_AREA_ROOMSCALE`, но исходная точка фиксируется в центре физического пространства. В этом режиме может быть отключена центрация на системном уровне, требующая использования `XRServer.center_on_hmd`.

<a id="entry-239806bb7169c7"></a>

### `XR_PLAY_AREA_CUSTOM`

Значение `2147483647` · Перечисление `PlayAreaMode`

Пользовательская игровая зона, заданная с помощью GDExtension.

<a id="entry-ffc54a40c33368"></a>

### `XR_ENV_BLEND_MODE_OPAQUE`

Значение `0` · Перечисление `EnvironmentBlendMode`

Режим наложения Opaque. Обычно используется для устройств виртуальной реальности.

<a id="entry-907c1993a2b376"></a>

### `XR_ENV_BLEND_MODE_ADDITIVE`

Значение `1` · Перечисление `EnvironmentBlendMode`

Режим аддитивного смешивания. Обычно используется для устройств дополненной реальности или устройств виртуальной реальности с возможностью сквозного пропускания.

<a id="entry-7b6c60ceb1d112"></a>

### `XR_ENV_BLEND_MODE_ALPHA_BLEND`

Значение `2` · Перечисление `EnvironmentBlendMode`

Режим альфа-смешивания. Обычно используется для устройств дополненной или виртуальной реальности с возможностями сквозного пропускания. Альфа-канал управляет видимостью сквозного пропускания. Альфа 0,0 означает, что сквозное пропускание видимо, и этот пиксель работает в режиме АДДИТИВНОГО ПРОСТРАНСТВА. Альфа 1,0 означает, что сквозное пропускание невидимо, и этот пиксель работает в режиме НЕПРОЗРАЧНОГО ПРОСТРАНСТВА.

<a id="entry-d773e461e60db0"></a>

### `XR_VRS_TEXTURE_FORMAT_UNIFIED`

Значение `0` · Перечисление `VRSTextureFormat`

Формат текстуры такой же, как и возвращаемый `XRVRS.make_vrs_texture`.

<a id="entry-d52b791ad8e501"></a>

### `XR_VRS_TEXTURE_FORMAT_FRAGMENT_SHADING_RATE`

Значение `1` · Перечисление `VRSTextureFormat`

Формат текстуры такой же, как и ожидается от расширения Vulkan `VK_KHR_fragment_shading_rate`.

<a id="entry-d8ea614f75f6a9"></a>

### `XR_VRS_TEXTURE_FORMAT_FRAGMENT_DENSITY_MAP`

Значение `2` · Перечисление `VRSTextureFormat`

Формат текстуры такой же, как и ожидается от расширения Vulkan `VK_EXT_fragment_density_map`.

## Дополнительные методы в дампе Windows

<a id="entry-b60884c730d41b"></a>

### `is_primary() → bool`

[xr_interface.cpp, строка 120](../source/servers/dcfe086e5cabce.html#f1)

Возвращает значение свойства `interface_is_primary`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fbc285bb7cf65f"></a>

### `set_primary(primary: bool) → void`

[xr_interface.cpp, строка 127](../source/servers/dcfe086e5cabce.html#f2)

Записывает значение свойства `interface_is_primary`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3fbcc9ca75879"></a>

### `get_play_area_mode() → enum::XRInterface.PlayAreaMode`

[xr_interface.cpp, строка 150](../source/servers/dcfe086e5cabce.html#f6)

Возвращает значение свойства `xr_play_area_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cd44309d534182"></a>

### `get_anchor_detection_is_enabled() → bool`

[xr_interface.cpp, строка 168](../source/servers/dcfe086e5cabce.html#f9)

Возвращает значение свойства `ar_is_anchor_detection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d4249bbf1492f6"></a>

### `set_anchor_detection_is_enabled(enable: bool) → void`

[xr_interface.cpp, строка 172](../source/servers/dcfe086e5cabce.html#f10)

Записывает значение свойства `ar_is_anchor_detection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57f0dc4ec7464a"></a>

### `get_environment_blend_mode() → enum::XRInterface.EnvironmentBlendMode`

[xr_interface.h, строка 165](../source/servers/48687ba8b2855e.html#f7)

Возвращает значение свойства `environment_blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/xr/xr_interface.cpp](../source/servers/dcfe086e5cabce.html)
- [servers/xr/xr_interface.h](../source/servers/48687ba8b2855e.html)

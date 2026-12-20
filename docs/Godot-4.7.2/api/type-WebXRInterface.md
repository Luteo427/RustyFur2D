# WebXRInterface

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRInterface](type-XRInterface.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webxr/doc_classes/WebXRInterface.xml)

Интерфейс XR с использованием WebXR.

WebXR — это открытый стандарт, позволяющий создавать приложения VR и AR, работающие в веб-браузере.
Таким образом, этот интерфейс доступен только при работе в веб-экспорте.
WebXR поддерживает широкий спектр устройств, от очень мощных (например, Valve Index, HTC Vive, Oculus Rift и Quest) до гораздо менее мощных (например, Google Cardboard, Oculus Go, GearVR или простые смартфоны).
Поскольку WebXR основан на JavaScript, он широко использует обратные вызовы, что означает, что [WebXRInterface](type-WebXRInterface.md) вынужден использовать сигналы, тогда как другие интерфейсы XR вместо этого использовали бы функции, которые возвращают результат немедленно. Это делает [WebXRInterface](type-WebXRInterface.md) намного более сложным для инициализации, чем другие интерфейсы XR.
Вот минимальный код, необходимый для запуска сеанса погружения в VR:


```
extends Node3D

var webxr_interface
var vr_supported = false

func _ready():
	# Мы предполагаем, что этот узел имеет кнопку в качестве дочернего элемента.
	# Эта кнопка позволяет пользователю дать согласие на вход в режим погружения в виртуальную реальность.
	$Button.pressed.connect(self._on_button_pressed)

	webxr_interface = XRServer.find_interface("WebXR")
	if webxr_interface:
		# WebXR использует много асинхронных обратных вызовов, поэтому мы подключаемся к различным
		# сигналам для их приема.
		webxr_interface.session_supported.connect(self._webxr_session_supported)
		webxr_interface.session_started.connect(self._webxr_session_started)
		webxr_interface.session_ended.connect(self._webxr_session_ended)
		webxr_interface.session_failed.connect(self._webxr_session_failed)

		# Это возвращает немедленно - наш метод _webxr_session_supported()
		# (который мы подключили к сигналу "session_supported" выше) будет
		# вызван позже, чтобы сообщить нам, поддерживается он или нет.
		webxr_interface.is_session_supported("immersive-vr")

func _webxr_session_supported(session_mode, supported):
	if session_mode == 'immersive-vr':
		vr_supported = supported

func _on_button_pressed():
	if not vr_supported:
		OS.alert("Ваш браузер не поддерживает VR")
		return

	# Мы хотим сеанс погружения в виртуальную реальность, а не в дополненную реальность ('immersive-ar') или
	# простое средство просмотра 3DoF ('viewer').
	webxr_interface.session_mode = 'immersive-vr'
	# «bounded-floor» — масштаб комнаты, «local-floor» — опыт стоя
	# или сидя (при наличии гарнитуры 3DoF вы оказываетесь на высоте 1,6 м над землей),
	# в то время как «local» помещает вас в XROrigin.
	# Этот список означает, что сначала будет предпринята попытка запросить «bounded-floor»,
	# затем будет выполнен возврат к «local-floor» и, в конечном итоге, «local», если ничего другого
	# не поддерживается.
	webxr_interface.requested_reference_space_types = 'bounded-floor, local-floor, local'
	# Чтобы использовать 'local-floor' или 'bounded-floor', мы также должны
	# пометить функции как обязательные или необязательные. Включив 'hand-tracking'
	# как необязательную функцию, она будет включена, если поддерживается.
	webxr_interface.required_features = 'local-floor'
	webxr_interface.optional_features = 'bounded-floor, hand-tracking'

	# Это вернет false, если мы даже не сможем запросить сеанс,
	# однако, он все еще может асинхронно завершиться неудачей позже в процессе, поэтому мы
	# узнаем, действительно ли он был успешным или неудачным, только когда вызываются наши
	# методы _webxr_session_started() или _webxr_session_failed().
	if not webxr_interface.initialize():
		OS.alert("Не удалось инициализировать")
		return

func _webxr_session_started():
	$Button.visible = false
	# Это дает команду Godot начать рендеринг на гарнитуре.
	get_viewport().use_xr = true
	# Это будет тип опорного пространства, который вы в конечном итоге получили из
	# типов, которые вы запросили выше. Это полезно, если вы хотите, чтобы игра
	# работала немного по-разному в 'bounded-floor' и 'local-floor'.
	print("Тип референса пространства: ", webxr_interface.reference_space_type)
	# Это будет список функций, которые были успешно включены
	# (за исключением браузеров, которые не поддерживают это свойство).
	print("Включенные функции: ", webxr_interface.enabled_features)

func _webxr_session_ended():
	$Button.visible = true
	# Если пользователь выходит из режима погружения, мы говорим Godot снова
	# отобразить веб-страницу.
	get_viewport().use_xr = false

func _webxr_session_failed(message):
	OS.alert("Не удалось инициализировать: " + message)
```


Есть несколько способов обработки ввода «контроллера»:
- Использование узлов [XRController3D](type-XRController3D.md) и их сигналов `XRController3D.button_pressed` и `XRController3D.button_released`. Так обычно обрабатываются контроллеры в приложениях XR в Godot, однако это будет работать только с продвинутыми контроллерами VR, такими как контроллеры Oculus Touch или Index, например.
- Использование сигналов `select`, `squeeze` и связанных с ними сигналов. Этот метод будет работать как для продвинутых контроллеров VR, так и для нетрадиционных источников ввода, таких как нажатие на экран, голосовая команда или нажатие кнопки на самом устройстве.
Вы можете использовать оба метода, чтобы разрешить вашей игре или приложению поддерживать более широкий или узкий набор устройств и методов ввода или разрешить более продвинутое взаимодействие с более продвинутыми устройствами.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [How to make a VR game for WebXR with Godot 4](https://www.snopekgames.com/tutorial/2023/how-make-vr-game-webxr-godot-4)

## Методы

<a id="entry-7cc3eb16341616"></a>

### `get_available_display_refresh_rates() → Array`

Модификаторы `const`

Возвращает частоту обновления дисплея, поддерживаемую текущим HMD. Возвращается только в том случае, если эта функция поддерживается веб-браузером и после инициализации интерфейса.

<a id="entry-66d807cc7a6d22"></a>

### `get_display_refresh_rate() → float`

Модификаторы `const`

Возвращает частоту обновления дисплея для текущего HMD. Поддерживается не всеми HMD и браузерами. Может не сообщать точное значение до использования `set_display_refresh_rate`.

<a id="entry-b11ec2ea4c0b1c"></a>

### `get_input_source_target_ray_mode(input_source_id: int) → int`

Модификаторы `const`

Перечисление результата `WebXRInterface.TargetRayMode`

Возвращает режим целевого луча для заданного `input_source_id`.
Это может помочь интерпретировать ввод, поступающий из этого источника ввода. Для получения дополнительной информации см. [XRInputSource.targetRayMode](https://developer.mozilla.org/en-US/docs/Web/API/XRInputSource/targetRayMode).

<a id="entry-563fcb456597e1"></a>

### `get_input_source_tracker(input_source_id: int) → XRControllerTracker`

Модификаторы `const`

Получает [XRControllerTracker](type-XRControllerTracker.md) для заданного `input_source_id`.
В контексте WebXR источником ввода может быть усовершенствованный контроллер VR, такой как контроллеры Oculus Touch или Index, или даже нажатие на экран, произнесенная голосовая команда или нажатие кнопки на самом устройстве. При использовании нетрадиционного источника ввода интерпретируйте положение и ориентацию [XRPositionalTracker](type-XRPositionalTracker.md) как луч, указывающий на объект, с которым пользователь хочет взаимодействовать.
Используйте этот метод, чтобы получить информацию об источнике ввода, который вызвал один из этих сигналов:
- `selectstart`
- `select`
- `selectend`
- `squeezestart`
- `squeeze`
- `squeezestart`

<a id="entry-3e84a915d66999"></a>

### `is_input_source_active(input_source_id: int) → bool`

Модификаторы `const`

Возвращает `true`, если есть активный источник ввода с указанным `input_source_id`.

<a id="entry-bc9e12d25ad970"></a>

### `is_session_supported(session_mode: String) → void`

Проверяет, поддерживается ли заданный `session_mode` браузером пользователя.
Возможные значения берутся из [WebXR's XRSessionMode](https://developer.mozilla.org/en-US/docs/Web/API/XRSessionMode), включая: `"immersive-vr"`, `"immersive-ar"` и `"inline"`.
Этот метод ничего не возвращает, вместо этого он выдает сигнал `session_supported` с результатом.

<a id="entry-858792d686778f"></a>

### `set_display_refresh_rate(refresh_rate: float) → void`

Устанавливает частоту обновления дисплея для текущего HMD. Поддерживается не всеми HMD и браузерами. Вступит в силу не сразу, пока не будет выдан `display_refresh_rate_changed`.

## Свойства

<a id="entry-5774986381db68"></a>

### `enabled_features`

Тип `String` · Чтение `get_enabled_features`

Разделенный запятыми список функций, которые были успешно включены `XRInterface.initialize` при настройке сеанса WebXR.
Сюда могут входить функции, запрошенные путем установки `required_features` и `optional_features`, и будут доступны только после отправки `session_started`.
**Примечание:** Это может не поддерживаться всеми веб-браузерами, в этом случае это будет пустая строка.

<a id="entry-efb898bc2c96f8"></a>

### `optional_features`

Тип `String` · Запись `set_optional_features` · Чтение `get_optional_features`

Список дополнительных функций, разделённых запятыми, используемых `XRInterface.initialize` при настройке сеанса WebXR.
Если браузер или устройство пользователя не поддерживает одну из указанных функций, инициализация будет продолжена, но запрошенная функция будет недоступна.
Это никак не повлияет на интерфейс, если он уже инициализирован.
Список возможных значений см. в документации MDN о [функциях сеанса WebXR](https://developer.mozilla.org/en-US/docs/Web/API/XRSystem/requestSession#session_features).

<a id="entry-f76a229f7be078"></a>

### `reference_space_type`

Тип `String` · Чтение `get_reference_space_type`

Тип пространства ссылок (из списка запрошенных типов, установленных в свойстве `asked_reference_space_types`), который в конечном итоге использовался `XRInterface.initialize` при настройке сеанса WebXR. 
Возможные значения берутся из [WebXR's XRReferenceSpaceType](https://developer.mozilla.org/en-US/docs/Web/API/XRReferenceSpaceType). Если вы хотите использовать определенный тип пространства ссылок, он должен быть указан либо в `required_features`, либо в `Optional_features`.

<a id="entry-3e684b47a73e14"></a>

### `requested_reference_space_types`

Тип `String` · Запись `set_requested_reference_space_types` · Чтение `get_requested_reference_space_types`

Список типов ссылочных пространств, разделённых запятыми, используемых методом `XRInterface.initialize` при настройке сеанса WebXR.
Типы ссылочных пространств запрашиваются по порядку, и будет использоваться первый тип, поддерживаемый устройством или браузером пользователя. Свойство `reference_space_type` содержит выбранный тип ссылочного пространства.
Это не влияет на интерфейс, если он уже инициализирован.
Возможные значения берутся из [WebXR's XRReferenceSpaceType](https://developer.mozilla.org/en-US/docs/Web/API/XRReferenceSpaceType). Если вы хотите использовать определённый тип ссылочного пространства, он должен быть указан либо в `required_features`, либо в `optional_features`.

<a id="entry-c5be7e2211acc1"></a>

### `required_features`

Тип `String` · Запись `set_required_features` · Чтение `get_required_features`

Разделённый запятыми список обязательных функций, используемых `XRInterface.initialize` при настройке сеанса WebXR.
Если браузер или устройство пользователя не поддерживает одну из указанных функций, инициализация завершится ошибкой и будет выдан сигнал `session_failed`.
Это никак не повлияет на интерфейс, если он уже инициализирован.
Список возможных значений см. в документации MDN о [функциях сеанса WebXR](https://developer.mozilla.org/en-US/docs/Web/API/XRSystem/requestSession#session_features).

<a id="entry-6486455f37b00a"></a>

### `session_mode`

Тип `String` · Запись `set_session_mode` · Чтение `get_session_mode`

Режим сеанса, используемый `XRInterface.initialize` при настройке сеанса WebXR.
Это не оказывает никакого влияния на интерфейс, если он уже инициализирован.
Возможные значения берутся из [WebXR's XRSessionMode](https://developer.mozilla.org/en-US/docs/Web/API/XRSessionMode), включая: `"immersive-vr"`, `"immersive-ar"` и `"inline"`.

<a id="entry-b184f1a6b80333"></a>

### `visibility_state`

Тип `String` · Чтение `get_visibility_state`

Указывает, видны ли пользователю изображения сеанса WebXR.
Возможные значения берутся из [WebXR XRVisibilityState](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityState), включая `"hidden"`, `"visible"` и `"visible-blurred"`.

## Сигналы

<a id="entry-edc6a8a20a7dec"></a>

### `display_refresh_rate_changed()`

Возникает после изменения частоты обновления дисплея.

<a id="entry-571cdd0e69f974"></a>

### `reference_space_reset()`

Вызывается для указания на то, что ссылочное пространство было сброшено или перенастроено.
Когда (и будет ли) это срабатывать, зависит от браузера или устройства пользователя, но может включать в себя, когда пользователь изменил размеры своего игрового пространства (к которому вы можете получить доступ через `XRInterface.get_play_area`) или нажал/удержал кнопку для рецентрирования своего положения.
См. [WebXR's XRReferenceSpace событие сброса](https://developer.mozilla.org/en-US/docs/Web/API/XRReferenceSpace/reset_event) для получения дополнительной информации.

<a id="entry-07e4f6d6a338d4"></a>

### `select(input_source_id: int)`

Выдается после того, как один из источников ввода завершил свое «основное действие».
Используйте `get_input_source_tracker` и `get_input_source_target_ray_mode`, чтобы получить больше информации об источнике ввода.

<a id="entry-1783b121af71ba"></a>

### `selectend(input_source_id: int)`

Выдается, когда один из источников ввода завершил свое «основное действие».
Используйте `get_input_source_tracker` и `get_input_source_target_ray_mode`, чтобы получить больше информации об источнике ввода.

<a id="entry-c4edf70c4fb6a3"></a>

### `selectstart(input_source_id: int)`

Выдается, когда один из источников ввода начал свое «основное действие». 
Используйте `get_input_source_tracker` и `get_input_source_target_ray_mode`, чтобы получить больше информации об источнике ввода.

<a id="entry-f9fcfc1d949d13"></a>

### `session_ended()`

Вызывается, когда пользователь завершает сеанс WebXR (что можно сделать с помощью пользовательского интерфейса из браузера или устройства).
В этот момент вам следует выполнить `get_viewport().use_xr = false`, чтобы указать Godot возобновить рендеринг на экране.

<a id="entry-39d7977ec21116"></a>

### `session_failed(message: String)`

Выдается `XRInterface.initialize`, если сеанс не запускается.
`message` может содержать сообщение об ошибке от WebXR или пустую строку, если сообщение отсутствует.

<a id="entry-1cd515c0314a41"></a>

### `session_started()`

Выдается `XRInterface.initialize`, если сеанс успешно запущен.
На этом этапе можно безопасно выполнить `get_viewport().use_xr = true`, чтобы указать Godot начать рендеринг на устройстве XR.

<a id="entry-47ab81bffd373d"></a>

### `session_supported(session_mode: String, supported: bool)`

Создается `is_session_supported` для указания того, поддерживается ли заданный `session_mode` или нет.

<a id="entry-ea09102456c995"></a>

### `squeeze(input_source_id: int)`

Выдается после того, как один из источников ввода завершил свое «основное действие сжатия». 
Используйте `get_input_source_tracker` и `get_input_source_target_ray_mode`, чтобы получить больше информации об источнике ввода.

<a id="entry-6ff15592bdd163"></a>

### `squeezeend(input_source_id: int)`

Выдается, когда один из источников ввода завершил свое «основное действие сжатия».
Используйте `get_input_source_tracker` и `get_input_source_target_ray_mode`, чтобы получить больше информации об источнике ввода.

<a id="entry-8c118e4cb83cfa"></a>

### `squeezestart(input_source_id: int)`

Выдается, когда один из источников ввода начал свое «основное действие сжатия».
Используйте `get_input_source_tracker` и `get_input_source_target_ray_mode`, чтобы получить больше информации об источнике ввода.

<a id="entry-fa25772904f5d0"></a>

### `visibility_state_changed()`

Вызывается при изменении `visibility_state`.

## Константы и перечисления

<a id="entry-3c2e612429b5bd"></a>

### `TARGET_RAY_MODE_UNKNOWN`

Значение `0` · Перечисление `TargetRayMode`

Мы не знаем целевой режим луча.

<a id="entry-7302740b2fe1c6"></a>

### `TARGET_RAY_MODE_GAZE`

Значение `1` · Перечисление `TargetRayMode`

Луч цели исходит из глаз наблюдателя и указывает в направлении его взгляда.

<a id="entry-f955c7c441dd35"></a>

### `TARGET_RAY_MODE_TRACKED_POINTER`

Значение `2` · Перечисление `TargetRayMode`

Направляет луч от портативной указки, скорее всего, сенсорного контроллера виртуальной реальности.

<a id="entry-0b94c79c5c37bb"></a>

### `TARGET_RAY_MODE_SCREEN`

Значение `3` · Перечисление `TargetRayMode`

Направляет луч с сенсорного экрана, мыши или другого тактильного устройства ввода.

## Дополнительные методы в дампе Windows

<a id="entry-470b3009cab1a6"></a>

### `set_session_mode(session_mode: String) → void`

Записывает значение свойства `session_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-23d9581bf8c430"></a>

### `get_session_mode() → String`

Возвращает значение свойства `session_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7c66932878d0bd"></a>

### `set_required_features(required_features: String) → void`

Записывает значение свойства `required_features`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2a8ab9d622e5c"></a>

### `get_required_features() → String`

Возвращает значение свойства `required_features`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9628c1370026e8"></a>

### `set_optional_features(optional_features: String) → void`

Записывает значение свойства `optional_features`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ebc88009138d09"></a>

### `get_optional_features() → String`

Возвращает значение свойства `optional_features`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5604265a086719"></a>

### `get_reference_space_type() → String`

Возвращает значение свойства `reference_space_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e8eb1562bae75"></a>

### `get_enabled_features() → String`

Возвращает значение свойства `enabled_features`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d91aa99b5f53cf"></a>

### `set_requested_reference_space_types(requested_reference_space_types: String) → void`

Записывает значение свойства `requested_reference_space_types`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce817b407c774e"></a>

### `get_requested_reference_space_types() → String`

Возвращает значение свойства `requested_reference_space_types`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-07c275e42c2ca7"></a>

### `get_visibility_state() → String`

Возвращает значение свойства `visibility_state`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/webxr/webxr_interface.compat.inc](../source/modules/0c1abcbc7e6d15.html)
- [modules/webxr/webxr_interface.cpp](../source/modules/afdc8d466d7758.html)

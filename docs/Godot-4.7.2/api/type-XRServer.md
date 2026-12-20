# XRServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRServer.xml)

Сервер для функций дополненной и виртуальной реальности.

Сервер дополненной (AR) и виртуальной (VR) реальности является сердцем нашего решения для Расширенной и Виртуальной Реальности и выполняет всю обработку.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-0f1e479a186bb7"></a>

### `add_interface(interface: XRInterface) → void`

[xr_server.cpp, строка 279](../source/servers/1f3fb2db6e4aad.html#f19)

Регистрирует объект [XRInterface](type-XRInterface.md).

<a id="entry-84f0dc295f1ec3"></a>

### `add_tracker(tracker: XRTracker) → void`

[xr_server.cpp, строка 350](../source/servers/1f3fb2db6e4aad.html#f27)

Регистрирует новый [XRTracker](type-XRTracker.md), отслеживающий физический объект.

<a id="entry-a25d8bb18acbf2"></a>

### `center_on_hmd(rotation_mode: int, keep_height: bool) → void`

[xr_server.cpp, строка 192](../source/servers/1f3fb2db6e4aad.html#f11)

Аргумент `rotation_mode` · Перечисление `XRServer.RotationMode`

Важно правильно понимать эту функцию. Платформы дополненной и виртуальной реальности (AR) и виртуальной реальности (VR) обрабатывают позиционирование немного по-разному.
На платформах, не поддерживающих пространственное отслеживание, наша исходная точка `(0, 0, 0)` — это местоположение нашего шлема виртуальной реальности (HMD), но вы практически не можете контролировать направление взгляда игрока в реальном мире.
На платформах, поддерживающих пространственное отслеживание, наша исходная точка сильно зависит от системы. В OpenVR наша исходная точка обычно находится в центре пространства отслеживания на земле. На других платформах это часто местоположение камеры отслеживания.
Этот метод позволяет центрировать трекер относительно местоположения шлема виртуальной реальности (HMD). Он берёт текущее местоположение шлема виртуальной реальности и использует его для корректировки всех данных отслеживания; по сути, он адаптирует реальный мир к текущему положению игрока в игровом мире.
Для получения приемлемых результатов этот метод должен быть доступен для отслеживания. Это часто происходит через несколько кадров после запуска игры.
Вызвать этот метод следует через несколько секунд. Например, когда пользователь запрашивает перенастройку дисплея, удерживая назначенную кнопку на контроллере в течение короткого периода времени, или при реализации механизма телепортации.

<a id="entry-ddb42984fa9ef1"></a>

### `clear_reference_frame() → void`

[xr_server.cpp, строка 228](../source/servers/1f3fb2db6e4aad.html#f12)

Очищает опорную рамку, установленную предыдущими вызовами `center_on_hmd`.

<a id="entry-da23f7f0340752"></a>

### `find_interface(name: String) → XRInterface`

[xr_server.cpp, строка 311](../source/servers/1f3fb2db6e4aad.html#f23)

Модификаторы `const`

Находит интерфейс по его `name`. Например, если ваш проект использует возможности платформы AR/VR, вы можете найти интерфейс для этой платформы по имени и инициализировать его.

<a id="entry-ee628dea796e5d"></a>

### `get_hmd_transform() → Transform3D`

[xr_server.cpp, строка 267](../source/servers/1f3fb2db6e4aad.html#f17)

Возвращает преобразование основного интерфейса.

<a id="entry-b331f106c0b117"></a>

### `get_interface(idx: int) → XRInterface`

[xr_server.cpp, строка 305](../source/servers/1f3fb2db6e4aad.html#f22)

Модификаторы `const`

Возвращает интерфейс, зарегистрированный по заданному `idx` индексу в списке интерфейсов.

<a id="entry-f6da0020bc9b4b"></a>

### `get_interface_count() → int`

[xr_server.cpp, строка 301](../source/servers/1f3fb2db6e4aad.html#f21)

Модификаторы `const`

Возвращает количество интерфейсов, зарегистрированных в настоящее время на AR/VR-сервере. Если ваш проект поддерживает несколько AR/VR-платформ, вы можете просмотреть все доступные интерфейсы и либо предложить пользователю выбор, либо просто попытаться инициализировать каждый интерфейс и использовать первый, который вернет `true`.

<a id="entry-9fa9aa4c61c6ba"></a>

### `get_interfaces() → Dictionary[]`

[xr_server.cpp, строка 320](../source/servers/1f3fb2db6e4aad.html#f24)

Модификаторы `const`

Возвращает список доступных интерфейсов с указанием идентификатора и названия каждого интерфейса.

<a id="entry-925a3061d34672"></a>

### `get_reference_frame() → Transform3D`

[xr_server.cpp, строка 178](../source/servers/1f3fb2db6e4aad.html#f10)

Модификаторы `const`

Возвращает преобразование системы отсчета. В основном используется для внутренних целей и используется для интерфейсов сборки GDExtension.

<a id="entry-453c65282209b1"></a>

### `get_tracker(tracker_name: StringName) → XRTracker`

[xr_server.cpp, строка 392](../source/servers/1f3fb2db6e4aad.html#f30)

Модификаторы `const`

Возвращает позиционный трекер с заданным `tracker_name`.

<a id="entry-44f4405f67ba65"></a>

### `get_trackers(tracker_types: int) → Dictionary`

[xr_server.cpp, строка 379](../source/servers/1f3fb2db6e4aad.html#f29)

Возвращает словарь трекеров для `tracker_types`.

<a id="entry-bbf6b2415f4abe"></a>

### `remove_interface(interface: XRInterface) → void`

[xr_server.cpp, строка 291](../source/servers/1f3fb2db6e4aad.html#f20)

Удаляет этот `interface`.

<a id="entry-9e7f309bd54dfe"></a>

### `remove_tracker(tracker: XRTracker) → void`

[xr_server.cpp, строка 366](../source/servers/1f3fb2db6e4aad.html#f28)

Удаляет этот `tracker`.

## Свойства

<a id="entry-79bf568f0f0605"></a>

### `camera_locked_to_origin`

Тип `bool` · Запись `set_camera_locked_to_origin` · Чтение `is_camera_locked_to_origin` · По умолчанию `false`

Если установлено значение `true`, сцена будет визуализироваться так, как будто камера заблокирована на [XROrigin3D](type-XROrigin3D.md).
**Примечание:** Это не очень удобно для пользователей. Эта настройка существует для проведения бенчмаркинга или автоматизированного тестирования, когда вы хотите контролировать то, что визуализируется через код.

<a id="entry-e4b4a5fd785991"></a>

### `primary_interface`

Тип `XRInterface` · Запись `set_primary_interface` · Чтение `get_primary_interface`

Основной [XRInterface](type-XRInterface.md), связанный в данный момент с [XRServer](type-XRServer.md).

<a id="entry-220f8681d48d16"></a>

### `world_origin`

Тип `Transform3D` · Запись `set_world_origin` · Чтение `get_world_origin` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Текущее начало пространства отслеживания в виртуальном мире. Оно используется рендерером для правильного позиционирования камеры с новыми данными отслеживания.
**Примечание:** Это свойство управляется текущим узлом [XROrigin3D](type-XROrigin3D.md). Оно открыто для доступа из GDExtensions.

<a id="entry-8a7e5d90f35763"></a>

### `world_scale`

Тип `float` · Запись `set_world_scale` · Чтение `get_world_scale` · По умолчанию `1.0`

Масштаб игрового мира по сравнению с реальным. По умолчанию, большинство AR/VR-платформ считают, что 1 игровая единица соответствует 1 метру реального мира.

## Сигналы

<a id="entry-58c8a8fccc733d"></a>

### `interface_added(interface_name: StringName)`

Выдается при добавлении нового интерфейса.

<a id="entry-440e09bb143d4f"></a>

### `interface_removed(interface_name: StringName)`

Выдается при удалении интерфейса.

<a id="entry-74f09b74c30ee0"></a>

### `reference_frame_changed()`

Испускается при изменении преобразования системы отсчета.

<a id="entry-c9e882955326bd"></a>

### `tracker_added(tracker_name: StringName, type: int)`

Генерируется при добавлении нового трекера. Если вы не используете фиксированное количество контроллеров или используете якоря [XRAnchor3D](type-XRAnchor3D.md) для AR-решения, важно отреагировать на этот сигнал, чтобы добавить соответствующие узлы [XRController3D](type-XRController3D.md) или [XRAnchor3D](type-XRAnchor3D.md), относящиеся к этому новому трекеру.

<a id="entry-884e5241be14d9"></a>

### `tracker_removed(tracker_name: StringName, type: int)`

Генерируется при удалении трекера. Вам следует удалить все точки [XRController3D](type-XRController3D.md) или [XRAnchor3D](type-XRAnchor3D.md), если это применимо. Это не обязательно, узлы просто становятся неактивными и будут снова активны, когда появится новый трекер (т. е. включится новый контроллер, который заменит предыдущий).

<a id="entry-5fed6970c704ff"></a>

### `tracker_updated(tracker_name: StringName, type: int)`

Генерируется при обновлении существующего трекера. Это может произойти, если пользователь переключит контроллеры.

<a id="entry-fbe6a9a0050f60"></a>

### `world_origin_changed()`

Испускается при изменении преобразования начала координат мира.

## Константы и перечисления

<a id="entry-a7a767b0cf5243"></a>

### `TRACKER_HEAD`

Значение `1` · Перечисление `TrackerType`

Трекер отслеживает положение головы игрока. Обычно это точка по центру между его глазами. Обратите внимание, что для портативных устройств дополненной реальности это может быть текущее местоположение устройства.

<a id="entry-28559eae2ed025"></a>

### `TRACKER_CONTROLLER`

Значение `2` · Перечисление `TrackerType`

Трекер отслеживает местоположение контроллера.

<a id="entry-da0c4e3fcb70be"></a>

### `TRACKER_BASESTATION`

Значение `4` · Перечисление `TrackerType`

Трекер отслеживает местоположение базовой станции.

<a id="entry-6ea2657f87e773"></a>

### `TRACKER_ANCHOR`

Значение `8` · Перечисление `TrackerType`

Трекер отслеживает местоположение и размер AR-якоря.

<a id="entry-77096375218f5e"></a>

### `TRACKER_HAND`

Значение `16` · Перечисление `TrackerType`

Трекер отслеживает местоположение и суставы руки.

<a id="entry-43e0648cb44a23"></a>

### `TRACKER_BODY`

Значение `32` · Перечисление `TrackerType`

Трекер отслеживает местоположение и суставы тела.

<a id="entry-0aad3a68371562"></a>

### `TRACKER_FACE`

Значение `64` · Перечисление `TrackerType`

Трекер отслеживает выражение лица.

<a id="entry-e1835150851e46"></a>

### `TRACKER_ANY_KNOWN`

Значение `127` · Перечисление `TrackerType`

Используется для внутренней фильтрации трекеров любого известного типа.

<a id="entry-4dd90b8de57621"></a>

### `TRACKER_UNKNOWN`

Значение `128` · Перечисление `TrackerType`

Используется, если мы еще не установили тип трекера.

<a id="entry-056ff3dd30a0c2"></a>

### `TRACKER_ANY`

Значение `255` · Перечисление `TrackerType`

Используется для выбора всех трекеров.

<a id="entry-ee61fd04ba55a2"></a>

### `RESET_FULL_ROTATION`

Значение `0` · Перечисление `RotationMode`

Полностью сбрасывает ориентацию HMD. Независимо от того, в какую сторону смотрит пользователь в реальном мире. В виртуальном мире пользователь будет смотреть вперед.

<a id="entry-6fbd99033e7129"></a>

### `RESET_BUT_KEEP_TILT`

Значение `1` · Перечисление `RotationMode`

Сбрасывает ориентацию, но сохраняет наклон устройства. Поэтому, если мы смотрим вниз, мы продолжаем смотреть вниз, но направление будет сброшено.

<a id="entry-3c91015baa2be9"></a>

### `DONT_RESET_ROTATION`

Значение `2` · Перечисление `RotationMode`

Не сбрасывает ориентацию HMD, центрируется только положение игрока.

## Дополнительные методы в дампе Windows

<a id="entry-c1a5b36deae5bf"></a>

### `get_world_scale() → float`

[xr_server.cpp, строка 117](../source/servers/1f3fb2db6e4aad.html#f4)

Возвращает значение свойства `world_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3fb3ea8a5e91ae"></a>

### `set_world_scale(scale: float) → void`

[xr_server.cpp, строка 130](../source/servers/1f3fb2db6e4aad.html#f5)

Записывает значение свойства `world_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92c922fa40bb47"></a>

### `get_world_origin() → Transform3D`

[xr_server.cpp, строка 150](../source/servers/1f3fb2db6e4aad.html#f7)

Возвращает значение свойства `world_origin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e24589468f45b"></a>

### `set_world_origin(world_origin: Transform3D) → void`

[xr_server.cpp, строка 163](../source/servers/1f3fb2db6e4aad.html#f8)

Записывает значение свойства `world_origin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-66f4e15f4129a5"></a>

### `set_camera_locked_to_origin(enabled: bool) → void`

[xr_server.cpp, строка 275](../source/servers/1f3fb2db6e4aad.html#f18)

Записывает значение свойства `camera_locked_to_origin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bd142e605d6ad"></a>

### `is_camera_locked_to_origin() → bool`

[xr_server.h, строка 180](../source/servers/2e3cff1bdec1e3.html#f0)

Возвращает значение свойства `camera_locked_to_origin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89151089ae388a"></a>

### `get_primary_interface() → XRInterface`

[xr_server.cpp, строка 335](../source/servers/1f3fb2db6e4aad.html#f25)

Возвращает значение свойства `primary_interface`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2427737e83071b"></a>

### `set_primary_interface(interface: XRInterface) → void`

[xr_server.cpp, строка 339](../source/servers/1f3fb2db6e4aad.html#f26)

Записывает значение свойства `primary_interface`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/xr/xr_server.compat.inc](../source/servers/91b50f91537595.html)
- [servers/xr/xr_server.cpp](../source/servers/1f3fb2db6e4aad.html)
- [servers/xr/xr_server.h](../source/servers/2e3cff1bdec1e3.html)

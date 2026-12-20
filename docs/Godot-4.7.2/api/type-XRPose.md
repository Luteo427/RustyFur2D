# XRPose

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRPose.xml)

Этот объект содержит все данные, связанные с позой отслеживаемого объекта.

Среды выполнения XR часто идентифицируют несколько местоположений на устройствах, таких как контроллеры, которые отслеживаются в пространстве.
Ориентация, местоположение, линейная скорость и угловая скорость предоставляются для каждой позы средой выполнения XR. Этот объект содержит это состояние позы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-465f6824abf526"></a>

### `get_adjusted_transform() → Transform3D`

[xr_pose.cpp, строка 90](../source/servers/069891109b702d.html#f7)

Модификаторы `const`

Возвращает `transform` с мировым масштабом и примененной нашей системой отсчета. Это преобразование используется для позиционирования объектов [XRNode3D](type-XRNode3D.md).

## Свойства

<a id="entry-a58fb83ed86ab1"></a>

### `angular_velocity`

Тип `Vector3` · Запись `set_angular_velocity` · Чтение `get_angular_velocity` · По умолчанию `Vector3(0, 0, 0)`

Угловая скорость для этой позы.

<a id="entry-43a906fffe1322"></a>

### `has_tracking_data`

Тип `bool` · Запись `set_has_tracking_data` · Чтение `get_has_tracking_data` · По умолчанию `false`

Если `true`, наши данные отслеживания актуальны. Если `false`, мы больше не получаем новые данные отслеживания, и наше состояние такое же, как и последнее действительное состояние.

<a id="entry-1d4e7a1ad895af"></a>

### `linear_velocity`

Тип `Vector3` · Запись `set_linear_velocity` · Чтение `get_linear_velocity` · По умолчанию `Vector3(0, 0, 0)`

Линейная скорость этой позы.

<a id="entry-461a8982f77be0"></a>

### `name`

Тип `StringName` · Запись `set_name` · Чтение `get_name` · По умолчанию `&""`

Название этой позы. Обычно это название получается из карты действий, настроенной пользователем. Godot также предлагает некоторые названия поз, которые, как ожидается, будут реализовывать объекты [XRInterface](type-XRInterface.md):
- `root` — это корневое местоположение, часто используемое для отслеживаемых объектов, у которых нет дополнительных узлов.
- `aim` — это кончик контроллера с ориентацией, направленной наружу, часто используемой для raycasts.
- `grip` — это место, где пользователь держит контроллер.
- `skeleton` — это корневое местоположение для сетки руки, когда используется отслеживание руки, а анимированный скелет предоставляется средой выполнения XR.

<a id="entry-317f0b54bfd93e"></a>

### `tracking_confidence`

Тип `int` · Запись `set_tracking_confidence` · Чтение `get_tracking_confidence` · Перечисление `XRPose.TrackingConfidence` · По умолчанию `0`

Уверенность отслеживания этой позы дает представление о том, насколько точным является пространственное позиционирование этой записи.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform3D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Преобразование, содержащее оригинал и преобразование, сообщенное средой выполнения XR.

## Константы и перечисления

<a id="entry-ca94bedf92351b"></a>

### `XR_TRACKING_CONFIDENCE_NONE`

Значение `0` · Перечисление `TrackingConfidence`

Для этой позы информация об отслеживании отсутствует.

<a id="entry-f1c68055a93c42"></a>

### `XR_TRACKING_CONFIDENCE_LOW`

Значение `1` · Перечисление `TrackingConfidence`

Информация об отслеживании может быть неточной или оценочной. Например, при отслеживании изнутри наружу это будет означать, что контроллер может быть (частично) скрыт.

<a id="entry-a646ca6ae3bb03"></a>

### `XR_TRACKING_CONFIDENCE_HIGH`

Значение `2` · Перечисление `TrackingConfidence`

Информация об отслеживании считается точной и актуальной.

## Дополнительные методы в дампе Windows

<a id="entry-118f29d332d16a"></a>

### `set_has_tracking_data(has_tracking_data: bool) → void`

[xr_pose.cpp, строка 67](../source/servers/069891109b702d.html#f1)

Записывает значение свойства `has_tracking_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3fca0078af25d2"></a>

### `get_has_tracking_data() → bool`

[xr_pose.cpp, строка 70](../source/servers/069891109b702d.html#f2)

Возвращает значение свойства `has_tracking_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-48536fc4843efa"></a>

### `set_name(name: StringName) → void`

[xr_pose.cpp, строка 74](../source/servers/069891109b702d.html#f3)

Записывает значение свойства `name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8420af8a1c898f"></a>

### `get_name() → StringName`

[xr_pose.cpp, строка 78](../source/servers/069891109b702d.html#f4)

Возвращает значение свойства `name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cee46efc120bec"></a>

### `set_transform(transform: Transform3D) → void`

[xr_pose.cpp, строка 82](../source/servers/069891109b702d.html#f5)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b1767acf69fa4"></a>

### `get_transform() → Transform3D`

[xr_pose.cpp, строка 86](../source/servers/069891109b702d.html#f6)

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba5a222c42b5a4"></a>

### `set_linear_velocity(velocity: Vector3) → void`

[xr_pose.cpp, строка 105](../source/servers/069891109b702d.html#f8)

Записывает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6476b0b18ccc2b"></a>

### `get_linear_velocity() → Vector3`

[xr_pose.cpp, строка 109](../source/servers/069891109b702d.html#f9)

Возвращает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-be0c3b338ec474"></a>

### `set_angular_velocity(velocity: Vector3) → void`

[xr_pose.cpp, строка 113](../source/servers/069891109b702d.html#f10)

Записывает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47475ac1f3a650"></a>

### `get_angular_velocity() → Vector3`

[xr_pose.cpp, строка 117](../source/servers/069891109b702d.html#f11)

Возвращает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c0c7e13ab20257"></a>

### `set_tracking_confidence(tracking_confidence: enum::XRPose.TrackingConfidence) → void`

[xr_pose.cpp, строка 121](../source/servers/069891109b702d.html#f12)

Записывает значение свойства `tracking_confidence`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-56483d4e62fe90"></a>

### `get_tracking_confidence() → enum::XRPose.TrackingConfidence`

[xr_pose.cpp, строка 125](../source/servers/069891109b702d.html#f13)

Возвращает значение свойства `tracking_confidence`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/webxr/native/webxr.externs.js](../source/modules/e2f1744933cc5d.html)
- [servers/xr/xr_pose.cpp](../source/servers/069891109b702d.html)

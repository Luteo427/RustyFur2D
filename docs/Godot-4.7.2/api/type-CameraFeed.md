# CameraFeed

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CameraFeed.xml)

Видеопоток с камеры обеспечивает вам доступ к одной физической камере, подключенной к вашему устройству.

Видеопоток с камеры предоставляет доступ к одной физической камере, подключенной к вашему устройству. При включении Godot начнет захватывать кадры с камеры, которые затем можно использовать. См. также [CameraServer](type-CameraServer.md).
**Примечание:** Многие камеры возвращают изображения YCbCr, которые разделены на две текстуры и должны быть объединены в шейдере. Godot делает это автоматически, если вы настроите среду на отображение изображения с камеры на заднем плане.
**Примечание:** Этот класс в настоящее время реализован только для Linux, Android, macOS и iOS. На других платформах [CameraFeed](type-CameraFeed.md) не будет доступен. Чтобы получить [CameraFeed](type-CameraFeed.md) на iOS, включите `EditorExportPlatformIOS.modules/camera`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c2137a08af65f3"></a>

### `_activate_feed() → bool`

Модификаторы `virtual`

Вызывается при активации камеры.

<a id="entry-9bd26e7e74cd75"></a>

### `_deactivate_feed() → void`

Модификаторы `virtual`

Вызывается при отключении камеры.

<a id="entry-e1b70a2d26b16d"></a>

### `_get_formats() → Array`

Модификаторы `virtual const`

Переопределите этот метод, чтобы определить поддерживаемые форматы видеопотока с камеры.

<a id="entry-37ba1494b74575"></a>

### `_set_format(index: int, parameters: Dictionary) → bool`

Модификаторы `virtual`

Переопределите этот метод, чтобы задать формат видеопотока с камеры.

<a id="entry-be6f59426e3df4"></a>

### `get_datatype() → int`

[camera_feed.cpp, строка 126](../source/servers/37c931add5c5d5.html#f8)

Модификаторы `const`

Перечисление результата `CameraFeed.FeedDataType`

Возвращает тип данных изображения канала.

<a id="entry-ae57ce94d6a901"></a>

### `get_id() → int`

[camera_feed.cpp, строка 87](../source/servers/37c931add5c5d5.html#f1)

Модификаторы `const`

Возвращает уникальный идентификатор для этого канала.

<a id="entry-9efaa408af96c8"></a>

### `get_name() → String`

[camera_feed.cpp, строка 110](../source/servers/37c931add5c5d5.html#f4)

Модификаторы `const`

Возвращает имя камеры.

<a id="entry-d6134bc5f1dfbe"></a>

### `get_position() → int`

[camera_feed.cpp, строка 130](../source/servers/37c931add5c5d5.html#f9)

Модификаторы `const`

Перечисление результата `CameraFeed.FeedPosition`

Возвращает положение камеры на устройстве.

<a id="entry-d811150b00d2e5"></a>

### `get_texture_tex_id(feed_image_type: int) → int`

[camera_feed.cpp, строка 150](../source/servers/37c931add5c5d5.html#f14)

Аргумент `feed_image_type` · Перечисление `CameraServer.FeedImage`

Возвращает идентификатор бэкэнда текстуры (может использоваться некоторыми внешними библиотеками, которым требуется дескриптор текстуры для записи данных).

<a id="entry-9bdff686b3c41f"></a>

### `set_external(width: int, height: int) → void`

[camera_feed.cpp, строка 284](../source/servers/37c931add5c5d5.html#f21)

Устанавливает канал как внешний канал, предоставляемый другой библиотекой.

<a id="entry-6521e0d124bc95"></a>

### `set_format(index: int, parameters: Dictionary) → bool`

[camera_feed.cpp, строка 314](../source/servers/37c931add5c5d5.html#f24)

Устанавливает параметры формата потока для указанного `index` в массиве `formats`. Возвращает `true` в случае успешного выполнения. По умолчанию поток, закодированный в формате YUYV, преобразуется в `FEED_RGB`. Формат выходного потока, закодированного в формате YUYV, можно изменить, установив для записи `output` в `parameters`` одно из следующих значений:
- `"separate"` приведёт к `FEED_YCBCR_SEP`;
- `"grayscale"` приведёт к обесцвечиванию `FEED_RGB`;
- `"copy"` приведёт к `FEED_YCBCR`.

<a id="entry-2be1c0faae02ac"></a>

### `set_name(name: String) → void`

[camera_feed.cpp, строка 114](../source/servers/37c931add5c5d5.html#f5)

Задает имя камеры.

<a id="entry-f502e341613d5d"></a>

### `set_position(position: int) → void`

[camera_feed.cpp, строка 134](../source/servers/37c931add5c5d5.html#f10)

Аргумент `position` · Перечисление `CameraFeed.FeedPosition`

Устанавливает положение этой камеры.

<a id="entry-11d0abb7d4603b"></a>

### `set_rgb_image(rgb_image: Image) → void`

[camera_feed.cpp, строка 189](../source/servers/37c931add5c5d5.html#f18)

Устанавливает RGB-изображение для этого канала.

<a id="entry-c968eb45fce8ce"></a>

### `set_ycbcr_image(ycbcr_image: Image) → void`

[camera_feed.cpp, строка 217](../source/servers/37c931add5c5d5.html#f19)

Устанавливает изображение YCbCr для этого канала.

<a id="entry-d3b6082aef3c13"></a>

### `set_ycbcr_images(y_image: Image, cbcr_image: Image) → void`

[camera_feed.cpp, строка 245](../source/servers/37c931add5c5d5.html#f20)

Задает значения Y и CbCr изображений для этого потока.

## Свойства

<a id="entry-c659df31c4afe4"></a>

### `feed_is_active`

Тип `bool` · Запись `set_active` · Чтение `is_active` · По умолчанию `false`

Если `true`, канал активен.

<a id="entry-a953507c5dc6a6"></a>

### `feed_transform`

Тип `Transform2D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform2D(1, 0, 0, -1, 0, 1)`

Преобразование, примененное к изображению с камеры.

<a id="entry-a3cf1a0b96d9ac"></a>

### `formats`

Тип `Array` · Чтение `get_formats` · По умолчанию `[]`

Форматы, поддерживаемые каналом. Каждая запись — это [Словарь (Dictionary)], описывающий параметры формата.

## Сигналы

<a id="entry-9bd8482623947c"></a>

### `format_changed()`

Выдается при изменении формата.

<a id="entry-1a5c815cb053e5"></a>

### `frame_changed()`

Выдается, когда доступен новый кадр.

## Константы и перечисления

<a id="entry-9550a32237dcf3"></a>

### `FEED_NOIMAGE`

Значение `0` · Перечисление `FeedDataType`

Изображение для ленты не установлено.

<a id="entry-cb56abce33f1ef"></a>

### `FEED_RGB`

Значение `1` · Перечисление `FeedDataType`

Канал поставляет изображения RGB.

<a id="entry-ddb4492899c65a"></a>

### `FEED_YCBCR`

Значение `2` · Перечисление `FeedDataType`

Канал поставляет изображения YCbCr, которые необходимо преобразовать в RGB.

<a id="entry-769d0da29643e0"></a>

### `FEED_YCBCR_SEP`

Значение `3` · Перечисление `FeedDataType`

Канал поставляет отдельные изображения Y и CbCr, которые необходимо объединить и преобразовать в RGB.

<a id="entry-f4ccb48f5916f1"></a>

### `FEED_EXTERNAL`

Значение `4` · Перечисление `FeedDataType`

Канал поставляет внешнее изображение.

<a id="entry-e6d5740527cf21"></a>

### `FEED_UNSPECIFIED`

Значение `0` · Перечисление `FeedPosition`

Неуказанная должность.

<a id="entry-379f6e8f1457d6"></a>

### `FEED_FRONT`

Значение `1` · Перечисление `FeedPosition`

Камера установлена на передней части устройства.

<a id="entry-97b3a729cde9b1"></a>

### `FEED_BACK`

Значение `2` · Перечисление `FeedPosition`

Камера установлена на задней панели устройства.

## Дополнительные методы в дампе Windows

<a id="entry-8972ae2c09f62a"></a>

### `is_active() → bool`

[camera_feed.cpp, строка 91](../source/servers/37c931add5c5d5.html#f2)

Возвращает значение свойства `feed_is_active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9734aa98e35242"></a>

### `set_active(active: bool) → void`

[camera_feed.cpp, строка 95](../source/servers/37c931add5c5d5.html#f3)

Записывает значение свойства `feed_is_active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1b2dd2bc00641"></a>

### `get_transform() → Transform2D`

[camera_feed.cpp, строка 138](../source/servers/37c931add5c5d5.html#f11)

Возвращает значение свойства `feed_transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e0dc5b66f7a33"></a>

### `set_transform(transform: Transform2D) → void`

[camera_feed.cpp, строка 142](../source/servers/37c931add5c5d5.html#f12)

Записывает значение свойства `feed_transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a09c0845d0e3c6"></a>

### `get_formats() → Array`

[camera_feed.cpp, строка 320](../source/servers/37c931add5c5d5.html#f25)

Возвращает значение свойства `formats`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/camera/camera_feed.cpp](../source/servers/37c931add5c5d5.html)

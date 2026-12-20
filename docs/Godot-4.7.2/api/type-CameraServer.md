# CameraServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CameraServer.xml)

Сервер отслеживает различные камеры, доступные в Godot.

Класс [CameraServer](type-CameraServer.md) отслеживает различные камеры, доступные в Godot. Это внешние камеры, такие как веб-камеры или камеры вашего телефона.
Он используется, в частности, для предоставления модулям дополненной реальности видеопотока с камеры.
**Примечание:** В настоящее время этот класс реализован только для Linux, Android, macOS и iOS. На других платформах [CameraFeed](type-CameraFeed.md) будут недоступны. Чтобы получить [CameraFeed](type-CameraFeed.md) на iOS, включите `EditorExportPlatformIOS.modules/camera`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-966656806aad8c"></a>

### `add_feed(feed: CameraFeed) → void`

[camera_server.cpp, строка 117](../source/servers/4403301098471a.html#f6)

Добавляет камеру `feed` на сервер камер.

<a id="entry-d22dd81e4bff33"></a>

### `feeds() → CameraFeed[]`

Возвращает массив [CameraFeed](type-CameraFeed.md)-ов.

<a id="entry-e5d757f139f9b5"></a>

### `get_feed(index: int) → CameraFeed`

[camera_server.cpp, строка 146](../source/servers/4403301098471a.html#f8)

Возвращает [CameraFeed](type-CameraFeed.md), соответствующий камере с указанным `index`.

<a id="entry-0a55502f78856e"></a>

### `get_feed_count() → int`

[camera_server.cpp, строка 153](../source/servers/4403301098471a.html#f9)

Возвращает количество зарегистрированных [CameraFeed](type-CameraFeed.md)-ов.

<a id="entry-3bbb1f23d5d41b"></a>

### `remove_feed(feed: CameraFeed) → void`

[camera_server.cpp, строка 129](../source/servers/4403301098471a.html#f7)

Удаляет указанную камеру `feed`.

## Свойства

<a id="entry-c7d82b5877bdad"></a>

### `monitoring_feeds`

Тип `bool` · Запись `set_monitoring_feeds` · Чтение `is_monitoring_feeds` · По умолчанию `false`

Если `true`, сервер активно отслеживает доступные видео с камер.
Это влияет на производительность, поэтому устанавливайте значение `true` только при активном доступе к камере.
**Примечание:** После установки значения `true` вы сможете получать обновлённые видео с камер через сигнал `camera_feeds_updated`.



```gdscript
func _ready():
	CameraServer.camera_feeds_updated.connect(_on_camera_feeds_updated)
	CameraServer.monitoring_feeds = true

func _on_camera_feeds_updated():
	var feeds = CameraServer.feeds()
```




```csharp
public override void _Ready()
{
	CameraServer.CameraFeedsUpdated += OnCameraFeedsUpdated;
	CameraServer.MonitoringFeeds = true;
}

void OnCameraFeedsUpdated()
{
	var feeds = CameraServer.Feeds();
}
```

## Сигналы

<a id="entry-4ef70071dade0b"></a>

### `camera_feed_added(id: int)`

Выдается при добавлении [CameraFeed](type-CameraFeed.md) (например, при подключении веб-камеры).

<a id="entry-c1fdb2c6f7361b"></a>

### `camera_feed_removed(id: int)`

Выдается при отключении [CameraFeed](type-CameraFeed.md) (например, при отключении веб-камеры).

<a id="entry-5dfbd711fd898a"></a>

### `camera_feeds_updated()`

Выдается при обновлении данных с камер.

## Константы и перечисления

<a id="entry-2dcf3c5d73342b"></a>

### `FEED_RGBA_IMAGE`

Значение `0` · Перечисление `FeedImage`

Изображение с камеры RGBA.

<a id="entry-2cdb06dd8f535e"></a>

### `FEED_YCBCR_IMAGE`

Значение `0` · Перечисление `FeedImage`

Изображение с камеры [YCbCr](https://en.wikipedia.org/wiki/YCbCr).

<a id="entry-9b342bcba19af3"></a>

### `FEED_Y_IMAGE`

Значение `0` · Перечисление `FeedImage`

Изображение камеры Y-компоненты.

<a id="entry-de4fd246021a6d"></a>

### `FEED_CBCR_IMAGE`

Значение `1` · Перечисление `FeedImage`

Изображение с камеры компонента CbCr.

## Дополнительные методы в дампе Windows

<a id="entry-f9a29d869db625"></a>

### `set_monitoring_feeds(is_monitoring_feeds: bool) → void`

[camera_server.cpp, строка 71](../source/servers/4403301098471a.html#f2)

Записывает значение свойства `monitoring_feeds`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a3a5d389e0323"></a>

### `is_monitoring_feeds() → bool`

[camera_server.h, строка 94](../source/servers/0fb9321afca293.html#f3)

Возвращает значение свойства `monitoring_feeds`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/camera/camera_server.cpp](../source/servers/4403301098471a.html)
- [servers/camera/camera_server.h](../source/servers/0fb9321afca293.html)

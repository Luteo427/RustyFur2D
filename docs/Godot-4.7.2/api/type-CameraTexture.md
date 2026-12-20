# CameraTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CameraTexture.xml)

Текстура предоставлена [CameraFeed](type-CameraFeed.md).

Эта текстура дает доступ к текстуре камеры, предоставленной [CameraFeed](type-CameraFeed.md).
**Примечание:** Многие камеры предоставляют изображения YCbCr, которые необходимо преобразовать в шейдере.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-93f9f86825d23b"></a>

### `camera_feed_id`

Тип `int` · Запись `set_camera_feed_id` · Чтение `get_camera_feed_id` · По умолчанию `0`

Идентификатор [CameraFeed](type-CameraFeed.md), для которого мы хотим отобразить изображение.

<a id="entry-d49cc448416ad6"></a>

### `camera_is_active`

Тип `bool` · Запись `set_camera_active` · Чтение `get_camera_active` · По умолчанию `false`

Удобное свойство, которое предоставляет доступ к активному свойству [CameraFeed](type-CameraFeed.md).

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для CameraTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-ae7f6d91bca706"></a>

### `which_feed`

Тип `int` · Запись `set_which_feed` · Чтение `get_which_feed` · Перечисление `CameraServer.FeedImage` · По умолчанию `0`

К какому изображению в [CameraFeed](type-CameraFeed.md) мы хотим получить доступ, важно, если изображение с камеры разделено на компоненты Y и CbCr.

## Дополнительные методы в дампе Windows

<a id="entry-f42ba2e091208c"></a>

### `set_camera_feed_id(feed_id: int) → void`

[camera_texture.cpp, строка 97](../source/scene/38f379fae501f8.html#f7)

Записывает значение свойства `camera_feed_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d80c1c5368387"></a>

### `get_camera_feed_id() → int`

[camera_texture.cpp, строка 116](../source/scene/38f379fae501f8.html#f8)

Возвращает значение свойства `camera_feed_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5268d1b59caa2e"></a>

### `set_which_feed(which_feed: enum::CameraServer.FeedImage) → void`

[camera_texture.cpp, строка 120](../source/scene/38f379fae501f8.html#f9)

Записывает значение свойства `which_feed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-de99594d42cdd5"></a>

### `get_which_feed() → enum::CameraServer.FeedImage`

[camera_texture.cpp, строка 126](../source/scene/38f379fae501f8.html#f10)

Возвращает значение свойства `which_feed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad511bf901c4b9"></a>

### `set_camera_active(active: bool) → void`

[camera_texture.cpp, строка 130](../source/scene/38f379fae501f8.html#f11)

Записывает значение свойства `camera_is_active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-08d9d25aa7d1f4"></a>

### `get_camera_active() → bool`

[camera_texture.cpp, строка 139](../source/scene/38f379fae501f8.html#f12)

Возвращает значение свойства `camera_is_active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/camera_texture.cpp](../source/scene/38f379fae501f8.html)

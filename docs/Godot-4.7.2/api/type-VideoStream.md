# VideoStream

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VideoStream.xml)

Базовый ресурс для видеопотоков.

Базовый тип ресурса для всех видеопотоков. Классы, производные от [VideoStream](type-VideoStream.md), могут использоваться как типы ресурсов для воспроизведения видео в [VideoStreamPlayer](type-VideoStreamPlayer.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Playing videos](../manual/tutorials/animation/playing_videos.html)
- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-ac601c60742eb1"></a>

### `_instantiate_playback() → VideoStreamPlayback`

Модификаторы `virtual required`

Вызывается при начале воспроизведения видео для инициализации и возврата подкласса [VideoStreamPlayback](type-VideoStreamPlayback.md).

## Свойства

<a id="entry-47efd167be107a"></a>

### `file`

Тип `String` · Запись `set_file` · Чтение `get_file` · По умолчанию `""`

Путь к видеофайлу или URI, который обрабатывает этот ресурс [VideoStream](type-VideoStream.md).
Для [VideoStreamTheora](type-VideoStreamTheora.md) это имя файла должно быть видеофайлом Ogg Theora с расширением `.ogv`.

## Дополнительные методы в дампе Windows

<a id="entry-42bd8dae41b0ec"></a>

### `set_file(file: String) → void`

[video_stream.cpp, строка 170](../source/scene/c3954f69677c51.html#f19)

Записывает значение свойства `file`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-96917e8c9855ee"></a>

### `get_file() → String`

[video_stream.cpp, строка 175](../source/scene/c3954f69677c51.html#f20)

Возвращает значение свойства `file`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/video_stream.cpp](../source/scene/c3954f69677c51.html)

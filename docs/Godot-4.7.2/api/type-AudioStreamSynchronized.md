# AudioStreamSynchronized

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/doc_classes/AudioStreamSynchronized.xml)

Поток, который может быть дополнен подпотоками, которые будут воспроизводиться синхронно.

Это поток, который может быть оснащен подпотоками, которые будут воспроизводиться синхронно. Потоки начинаются в одно и то же время при нажатии кнопки воспроизведения и заканчиваются, когда заканчивается последний из них. Если один из подпотоков зацикливается, воспроизведение продолжается.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Методы

<a id="entry-28c1fb8f3a1c1c"></a>

### `get_sync_stream(stream_index: int) → AudioStream`

[audio_stream_synchronized.cpp, строка 64](../source/modules/55a1dc654c1234.html#f4)

Модификаторы `const`

Получить один из синхронизированных потоков по индексу.

<a id="entry-6b94eb5ecbdf3b"></a>

### `get_sync_stream_volume(stream_index: int) → float`

[audio_stream_synchronized.cpp, строка 75](../source/modules/55a1dc654c1234.html#f6)

Модификаторы `const`

Получить громкость одного из синхронизированных потоков по индексу.

<a id="entry-4c8f36b0fa24f6"></a>

### `set_sync_stream(stream_index: int, audio_stream: AudioStream) → void`

[audio_stream_synchronized.cpp, строка 52](../source/modules/55a1dc654c1234.html#f3)

Установите один из синхронизированных потоков по индексу.

<a id="entry-96c97ac7d8dcd9"></a>

### `set_sync_stream_volume(stream_index: int, volume_db: float) → void`

[audio_stream_synchronized.cpp, строка 70](../source/modules/55a1dc654c1234.html#f5)

Установите громкость одного из синхронизированных потоков по индексу.

## Свойства

<a id="entry-24c62d9670129c"></a>

### `stream_count`

Тип `int` · Запись `set_stream_count` · Чтение `get_stream_count` · По умолчанию `0`

Установите общее количество потоков, которые будут воспроизводиться синхронно.

## Константы и перечисления

<a id="entry-5af3e9dbac70f3"></a>

### `MAX_STREAMS`

Значение `32`

Максимальное количество потоков, которые можно синхронизировать.

## Дополнительные методы в дампе Windows

<a id="entry-9922990503811c"></a>

### `set_stream_count(stream_count: int) → void`

[audio_stream_synchronized.cpp, строка 135](../source/modules/55a1dc654c1234.html#f12)

Записывает значение свойства `stream_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-65f6f04ca6f888"></a>

### `get_stream_count() → int`

[audio_stream_synchronized.cpp, строка 143](../source/modules/55a1dc654c1234.html#f13)

Возвращает значение свойства `stream_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/interactive_music/audio_stream_synchronized.cpp](../source/modules/55a1dc654c1234.html)
- [modules/interactive_music/audio_stream_synchronized.h](../source/modules/c10ad70ae68b24.html)

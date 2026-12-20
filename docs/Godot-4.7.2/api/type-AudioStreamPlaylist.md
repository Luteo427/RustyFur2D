# AudioStreamPlaylist

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/doc_classes/AudioStreamPlaylist.xml)

[AudioStream](type-AudioStream.md), который включает в себя подпотоки и воспроизводит их как плейлист.

Аудиопоток, позволяющий воспроизводить подпотоки последовательно. Потоки можно добавлять в плейлист с помощью `set_list_stream` и перемешивать с помощью `shuffle`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Методы

<a id="entry-bd90f2b1d05218"></a>

### `get_bpm() → float`

[audio_stream_playlist.cpp, строка 67](../source/modules/238813f618e5ce.html#f4)

Модификаторы `const`

Возвращает BPM плейлиста, который может меняться в зависимости от воспроизводимого клипа.

<a id="entry-7e0abca300aa78"></a>

### `get_list_stream(stream_index: int) → AudioStream`

[audio_stream_playlist.cpp, строка 61](../source/modules/238813f618e5ce.html#f3)

Модификаторы `const`

Возвращает поток в позиции воспроизведения index.

<a id="entry-2d3c7cdd367b40"></a>

### `set_list_stream(stream_index: int, audio_stream: AudioStream) → void`

[audio_stream_playlist.cpp, строка 49](../source/modules/238813f618e5ce.html#f2)

Устанавливает поток в индексе позиции воспроизведения.

## Свойства

<a id="entry-11fd43da277e34"></a>

### `fade_time`

Тип `float` · Запись `set_fade_time` · Чтение `get_fade_time` · По умолчанию `0.3`

Время затухания, используемое при завершении потока, при переходе к следующему. Ожидается, что потоки будут иметь дополнительный бит аудио после окончания, чтобы помочь с затуханием.

<a id="entry-ace6e5dff057be"></a>

### `loop`

Тип `bool` · Запись `set_loop` · Чтение `has_loop` · По умолчанию `true`

Если `true`, плейлист будет зациклен, в противном случае плейлист закончится по завершении последнего потока.

<a id="entry-6d851d3aa08818"></a>

### `shuffle`

Тип `bool` · Запись `set_shuffle` · Чтение `get_shuffle` · По умолчанию `false`

Если `true`, плейлист будет перемешиваться каждый раз при начале воспроизведения и при каждом его зацикливании.

<a id="entry-24c62d9670129c"></a>

### `stream_count`

Тип `int` · Запись `set_stream_count` · Чтение `get_stream_count` · По умолчанию `0`

Количество потоков в плейлисте.

## Константы и перечисления

<a id="entry-5af3e9dbac70f3"></a>

### `MAX_STREAMS`

Значение `64`

Максимальное количество потоков, поддерживаемых в плейлисте.

## Дополнительные методы в дампе Windows

<a id="entry-9922990503811c"></a>

### `set_stream_count(stream_count: int) → void`

[audio_stream_playlist.cpp, строка 95](../source/modules/238813f618e5ce.html#f6)

Записывает значение свойства `stream_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-65f6f04ca6f888"></a>

### `get_stream_count() → int`

[audio_stream_playlist.cpp, строка 103](../source/modules/238813f618e5ce.html#f7)

Возвращает значение свойства `stream_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eada4ec3674f4f"></a>

### `set_shuffle(shuffle: bool) → void`

[audio_stream_playlist.cpp, строка 115](../source/modules/238813f618e5ce.html#f10)

Записывает значение свойства `shuffle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cbbdab5d79fe87"></a>

### `get_shuffle() → bool`

[audio_stream_playlist.cpp, строка 119](../source/modules/238813f618e5ce.html#f11)

Возвращает значение свойства `shuffle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-62dc66c478784e"></a>

### `set_fade_time(dec: float) → void`

[audio_stream_playlist.cpp, строка 107](../source/modules/238813f618e5ce.html#f8)

Записывает значение свойства `fade_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62d22fbfb88b77"></a>

### `get_fade_time() → float`

[audio_stream_playlist.cpp, строка 111](../source/modules/238813f618e5ce.html#f9)

Возвращает значение свойства `fade_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf3621be6ea138"></a>

### `set_loop(loop: bool) → void`

[audio_stream_playlist.cpp, строка 123](../source/modules/238813f618e5ce.html#f12)

Записывает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e30f3d5a154846"></a>

### `has_loop() → bool`

[audio_stream_playlist.cpp, строка 127](../source/modules/238813f618e5ce.html#f13)

Возвращает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/interactive_music/audio_stream_playlist.cpp](../source/modules/238813f618e5ce.html)
- [modules/interactive_music/audio_stream_playlist.h](../source/modules/17aba1514eb66d.html)
